//! Publishes the island state to the shared mapping: derived after every shell event, written
//! only when it changed, and the exit state written on `Closing`.

use super::state::App;
use plith_core::display::Display;
use plith_core::island_state::{self, Facts, IslandState, derive, exit_state};
use plith_ipc::security::current_user_sid;
use plith_shell::{IslandPublisher, PublishError, Shell};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::Ordering;

/// Somewhere the island state is written. A trait so tests can use a fake.
pub trait IslandSink {
    /// Publishes `state`.
    fn write(&self, state: &IslandState);
}

impl IslandSink for IslandPublisher {
    fn write(&self, state: &IslandState) {
        IslandPublisher::write(self, state);
    }
}

/// What the app keeps to publish the island state.
#[derive(Default)]
pub(super) struct IslandPublish {
    sink: Option<Box<dyn IslandSink>>,
    last: Option<IslandState>,
    pid: u32,
    create_time: u64,
    hwnd: u64,
    display: Option<Display>,
}

impl IslandPublish {
    /// Records the display the island is laid out for.
    pub(super) fn set_display(&mut self, display: Display) {
        self.display = Some(display);
    }
}

/// The mapping and event names for a run: the live names only for the process that holds the
/// single-instance guard (`main`), the probe names for every other run (demo, idle check,
/// fixture, failed guard check), which would otherwise overwrite the live instance's mapping.
pub(super) fn names(sid: &str, main: bool) -> (String, String) {
    if main {
        (
            island_state::mapping_name(sid),
            island_state::event_name(sid),
        )
    } else {
        (
            island_state::probe_mapping_name(sid),
            island_state::probe_event_name(sid),
        )
    }
}

/// Creates the publisher for the window of `shell` and attaches it to `app`. A failure is logged
/// as one line and the run goes on without a publisher. A run that does not hold the guard
/// publishes under the probe names, so derive and write-and-signal still run in motion runs.
pub(super) fn attach(shell: &Shell, app: &Rc<RefCell<App>>, display: Display, main: bool) {
    let mut app = app.borrow_mut();
    let kind = if main { "live" } else { "probe" };
    let created = current_user_sid()
        .map_err(PublishError::Os)
        .and_then(|sid| {
            let (mapping, event) = names(&sid, main);
            IslandPublisher::create_named(&mapping, &event)
        });
    match created {
        Ok(publisher) => {
            let hwnd = u64::try_from(shell.hwnd()).unwrap_or(0);
            app.attach_island(publisher, hwnd, display);
            app.log.line(&format!("island publisher: {kind}"));
        }
        Err(error) => app.log.line(&format!("island publisher: off ({error})")),
    }
}

impl App {
    /// Attaches the sink and publishes the first state. `display` is the one the window starts
    /// on; later changes arrive as events.
    pub fn attach_island(&mut self, sink: impl IslandSink + 'static, hwnd: u64, display: Display) {
        self.island = IslandPublish {
            sink: Some(Box::new(sink)),
            last: None,
            pid: std::process::id(),
            create_time: plith_shell::process::creation_time(),
            hwnd,
            display: self.island.display.or(Some(display)),
        };
        self.publish_island();
    }

    /// Derives the state from the app's facts and writes it when it differs from the last one.
    pub fn publish_island(&mut self) {
        if self.island.sink.is_none() || self.closing.load(Ordering::Acquire) {
            return;
        }
        let Some(display) = self.island.display else {
            return;
        };
        let state = {
            let latest = self.mailbox.latest();
            let situation = self.situation.current(&self.settings.games);
            let theme = self.resolved();
            derive(&Facts {
                pid: self.island.pid,
                create_time: self.island.create_time,
                hwnd: self.island.hwnd,
                display: &display,
                look: self.settings.look,
                scene: &latest.scene,
                situation: &situation,
                theme: &theme,
            })
        };
        if self.island.last.as_ref() == Some(&state) {
            return;
        }
        if let Some(sink) = &self.island.sink {
            sink.write(&state);
        }
        self.island.last = Some(state);
    }

    /// Writes the exit state (hidden, away, no window); `Closing` calls it before the render
    /// thread stops, and the closing flag keeps later events from publishing over it.
    pub fn publish_exit(&mut self) {
        if let (Some(sink), Some(last)) = (&self.island.sink, &self.island.last) {
            sink.write(&exit_state(last));
        }
    }
}

#[cfg(test)]
mod tests;
