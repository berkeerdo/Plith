//! The Windows side of the watch: event registrations on the manager and on every session.
//! Handlers only post a [`Note`]; the service's worker does the reading.

use std::sync::Arc;
use std::time::SystemTime;

use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
};

use super::{Reading, SourceState, settle};
use crate::session;

/// What an event says changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Note {
    /// A session opened or closed.
    List,
    /// A session's playback or timeline changed.
    State,
}

type Post = Arc<dyn Fn(Note) + Send + Sync>;

/// One session with its registrations and its last reading.
struct Watched {
    session: Session,
    source_id: String,
    playback: Option<i64>,
    timeline: Option<i64>,
    reading: Option<Reading>,
}

impl Watched {
    fn detach(&self) {
        if let Some(token) = self.playback {
            let _ = self.session.RemovePlaybackInfoChanged(token);
        }
        if let Some(token) = self.timeline {
            let _ = self.session.RemoveTimelinePropertiesChanged(token);
        }
    }
}

/// Watches every session of the manager; lives on the worker thread.
pub(crate) struct SessionWatch {
    post: Post,
    list: Option<i64>,
    sessions: Vec<Watched>,
}

fn handler<S, A>(post: &Post, note: Note) -> TypedEventHandler<S, A>
where
    S: windows::core::RuntimeType + 'static,
    A: windows::core::RuntimeType + 'static,
{
    let post = Arc::clone(post);
    TypedEventHandler::new(move |_, _| {
        post(note);
        Ok(())
    })
}

impl SessionWatch {
    /// Subscribes to the session list; call [`relist`](Self::relist) for the sessions.
    pub(crate) fn start(manager: &Manager, post: Post) -> Self {
        let list = manager.SessionsChanged(&handler(&post, Note::List)).ok();
        Self {
            post,
            list,
            sessions: Vec::new(),
        }
    }

    /// Registers on the sessions that exist now. A source that stays keeps its last reading.
    pub(crate) fn relist(&mut self, manager: &Manager) {
        let mut old = std::mem::take(&mut self.sessions);
        for watched in &old {
            watched.detach();
        }
        let Ok(sessions) = manager.GetSessions() else {
            return;
        };
        for session in sessions {
            let source_id = session::source_id(&session);
            let reading = old
                .iter_mut()
                .find(|w| w.source_id == source_id && w.reading.is_some())
                .and_then(|w| w.reading.take());
            let state = || handler(&self.post, Note::State);
            let playback = session.PlaybackInfoChanged(&state()).ok();
            let timeline = session
                .TimelinePropertiesChanged(&handler(&self.post, Note::State))
                .ok();
            self.sessions.push(Watched {
                session,
                source_id,
                playback,
                timeline,
                reading,
            });
        }
    }

    /// Reads every session. One whose playback cannot be read keeps its last state.
    pub(crate) fn read(&mut self, now: SystemTime) -> Vec<SourceState> {
        for watched in &mut self.sessions {
            if let Some(playback) = session::read_playback(&watched.session) {
                watched.reading = Some(settle(
                    watched.reading.as_ref(),
                    &watched.source_id,
                    playback.playing,
                    session::read_timeline(&watched.session),
                    now,
                ));
            }
        }
        self.sessions
            .iter()
            .filter_map(|w| w.reading.as_ref().map(|r| r.state.clone()))
            .collect()
    }

    /// Removes every registration.
    pub(crate) fn stop(&mut self, manager: &Manager) {
        if let Some(token) = self.list.take() {
            let _ = manager.RemoveSessionsChanged(token);
        }
        for watched in self.sessions.drain(..) {
            watched.detach();
        }
    }
}
