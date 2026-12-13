//! Publishes the island state to the shared mapping: derived after every shell event, written
//! only when it changed, and the exit state written on `Closing`.

use super::state::App;
use plith_core::display::Display;
use plith_core::island_state::{Facts, IslandState, derive, exit_state};
use plith_shell::{IslandPublisher, Shell};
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

/// Creates the publisher for the window of `shell` and attaches it to `app`. A failure is logged
/// as one line and the run goes on without a publisher.
/// Only the process that holds the single-instance guard (`main`) publishes: demo, idle-check,
/// fixture and unguarded runs would overwrite the live instance's mapping.
pub(super) fn attach(shell: &Shell, app: &Rc<RefCell<App>>, display: Display, main: bool) {
    let mut app = app.borrow_mut();
    if !main {
        app.log
            .line("island publisher: off (not the main instance)");
        return;
    }
    match IslandPublisher::create() {
        Ok(publisher) => {
            let hwnd = u64::try_from(shell.hwnd()).unwrap_or(0);
            app.attach_island(publisher, hwnd, display);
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
