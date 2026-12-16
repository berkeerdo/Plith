//! The slot that holds a service's worker thread.

use std::thread::JoinHandle;

/// Reaps a worker that ended without `stop`: joins it and empties the slot. Returns true only
/// while a live worker occupies the slot, so a dead one never looks `Running` and `start` can
/// begin a fresh worker.
pub(crate) fn slot_alive(slot: &mut Option<JoinHandle<()>>) -> bool {
    if slot.as_ref().is_some_and(|handle| !handle.is_finished()) {
        return true;
    }
    if let Some(handle) = slot.take() {
        let _ = handle.join();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn slot_alive_reaps_a_finished_worker() {
        let mut empty: Option<JoinHandle<()>> = None;
        assert!(!slot_alive(&mut empty));
        let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
        let mut live = Some(thread::spawn(move || {
            let _ = release_rx.recv();
        }));
        assert!(slot_alive(&mut live));
        assert!(live.is_some());
        let _ = release_tx.send(());
        let mut dead = live.take();
        while dead.as_ref().is_some_and(|h| !h.is_finished()) {
            thread::yield_now();
        }
        assert!(!slot_alive(&mut dead));
        assert!(dead.is_none());
    }
}
