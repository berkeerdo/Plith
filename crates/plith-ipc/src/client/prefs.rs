//! The last `Prefs`, kept apart from the latest-wins slot so a `Level` never replaces it and
//! every new connection can be given it again.

use std::sync::{Mutex, PoisonError};

use crate::Message;

/// The latest `Prefs` and its generation; generation 0 means none was set.
#[derive(Default)]
pub(super) struct PrefsCell {
    latest: Mutex<(u64, Option<Message>)>,
}

impl PrefsCell {
    /// Stores `prefs` as the newest generation.
    pub(super) fn set(&self, prefs: Message) {
        let mut latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        latest.0 += 1;
        latest.1 = Some(prefs);
    }

    /// The stored `Prefs` with its generation when it is newer than `sent`.
    pub(super) fn newer_than(&self, sent: u64) -> Option<(u64, Message)> {
        let latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        match &latest.1 {
            Some(prefs) if latest.0 > sent => Some((latest.0, prefs.clone())),
            _ => None,
        }
    }
}
