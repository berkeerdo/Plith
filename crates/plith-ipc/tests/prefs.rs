//! `Prefs` on a real pipe: written after every admitted `Hello`, never lost to a `Level`.
#![cfg(windows)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use plith_ipc::{DecodeError, Flow, Message, Meter, OsdLink, OsdServer, ServerEvent, ServerTrust};
use plith_ipc::{LOOK_ROLES, Look, Stopper, encode};

const LOOK: Look = Look {
    roles: [[1, 2, 3, 255]; LOOK_ROLES],
    punch: false,
};

const WAIT: Duration = Duration::from_millis(2500);
const PATH: &str =
    r"\\?\DISPLAY#GSM5B09#5&2e3c1a0&0&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";

fn unique_name() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    format!(r"\\.\pipe\plith-prefs-test-{}-{n}", std::process::id())
}

struct Running {
    stopper: Stopper,
    events: Receiver<ServerEvent>,
    thread: Option<JoinHandle<()>>,
}

impl Running {
    fn start(name: &str) -> Self {
        let server = OsdServer::bind(name).expect("bind");
        let stopper = server.stopper();
        let (tx, events) = mpsc::channel();
        let thread = thread::spawn(move || {
            let _ = server.serve(|event| {
                let _ = tx.send(event);
                Flow::Continue
            });
        });
        Self {
            stopper,
            events,
            thread: Some(thread),
        }
    }

    fn next(&self) -> Result<Message, DecodeError> {
        loop {
            if let ServerEvent::Message(event) =
                self.events.recv_timeout(WAIT).expect("a message in time")
            {
                return event;
            }
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stopper.stop();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn prefs(hold_ms: u16) -> Message {
    Message::Prefs {
        display: PATH.to_owned(),
        hold_ms,
        look: LOOK,
    }
}

fn level(percent: u8) -> Message {
    Message::Level {
        meter: Meter::Volume,
        percent,
        muted: false,
        label: String::new(),
        muted_word: String::new(),
    }
}

#[test]
fn a_full_prefs_fits_the_server_buffer() {
    let long = Message::Prefs {
        display: "p".repeat(plith_ipc::MAX_PREFS_PATH),
        hold_ms: 5000,
        look: LOOK,
    };
    assert!(encode(&long).unwrap().len() <= plith_ipc::MAX_MESSAGE);
}

#[test]
fn a_level_after_prefs_does_not_drop_it() {
    let name = unique_name();
    let server = Running::start(&name);
    let link = OsdLink::start_with(name, ServerTrust::DevSameUser);
    link.set_prefs(PATH.to_owned(), 3000, LOOK).unwrap();
    link.send(level(7)).unwrap();
    assert!(matches!(server.next(), Ok(Message::Hello { .. })));
    assert_eq!(server.next(), Ok(prefs(3000)));
    assert_eq!(server.next(), Ok(level(7)));
}

#[test]
fn prefs_survive_a_reconnect() {
    let name = unique_name();
    let first = Running::start(&name);
    let link = OsdLink::start_with(name.clone(), ServerTrust::DevSameUser);
    link.set_prefs(PATH.to_owned(), 5000, LOOK).unwrap();
    assert!(matches!(first.next(), Ok(Message::Hello { .. })));
    assert_eq!(first.next(), Ok(prefs(5000)));
    drop(first);

    let second = Running::start(&name);
    link.send(level(42)).unwrap();
    assert!(matches!(second.next(), Ok(Message::Hello { .. })));
    assert_eq!(
        second.next(),
        Ok(prefs(5000)),
        "the new helper gets them again"
    );
    assert_eq!(second.next(), Ok(level(42)));
}

#[test]
fn a_changed_prefs_is_written_once() {
    let name = unique_name();
    let server = Running::start(&name);
    let link = OsdLink::start_with(name, ServerTrust::DevSameUser);
    link.set_prefs(String::new(), 1500, LOOK).unwrap();
    assert!(matches!(server.next(), Ok(Message::Hello { .. })));
    assert_eq!(
        server.next(),
        Ok(Message::Prefs {
            display: String::new(),
            hold_ms: 1500,
            look: LOOK,
        })
    );
    link.set_prefs(PATH.to_owned(), 3000, LOOK).unwrap();
    assert_eq!(server.next(), Ok(prefs(3000)));
    link.send(level(1)).unwrap();
    assert_eq!(server.next(), Ok(level(1)), "no repeat of the prefs");
}

#[test]
fn an_overlong_path_is_refused_at_the_link() {
    let link = OsdLink::start_with(unique_name(), ServerTrust::DevSameUser);
    assert!(link.set_prefs("p".repeat(256), 1500, LOOK).is_err());
}

#[test]
fn prefs_set_on_an_idle_link_go_before_the_next_level() {
    let name = unique_name();
    let server = Running::start(&name);
    let link = OsdLink::start_with(name, ServerTrust::DevSameUser);
    link.set_prefs(String::new(), 1500, LOOK).unwrap();
    assert!(matches!(server.next(), Ok(Message::Hello { .. })));
    assert!(matches!(server.next(), Ok(Message::Prefs { .. })));
    // The worker now waits for a message: a new choice, then a level at once.
    thread::sleep(Duration::from_millis(100));
    link.set_prefs(PATH.to_owned(), 3000, LOOK).unwrap();
    link.send(level(9)).unwrap();
    assert_eq!(server.next(), Ok(prefs(3000)), "the choice goes first");
    assert_eq!(server.next(), Ok(level(9)));
}
