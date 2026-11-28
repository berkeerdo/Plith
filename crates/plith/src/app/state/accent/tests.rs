use super::*;
use crate::app::state::Relayouter;
use plith_core::display::Display;
use plith_core::material::art::ThemePaint;
use plith_core::scene::{Scene, SceneMailbox, ShapeCell};
use plith_core::settings::change::SettingChange;
use plith_core::theme::solve::Shift;
use plith_host::log::LogFile;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

struct Painter(Rc<RefCell<Vec<ThemePaint>>>);

impl Relayouter for Painter {
    fn relayout(&self, _display: Display) {}

    fn set_theme(&self, paint: ThemePaint) {
        self.0.borrow_mut().push(paint);
    }
}

fn rgb(text: &str) -> Rgb {
    Rgb::parse(text).unwrap()
}

/// An app that follows the Windows accent on Gece, with a painter recording the paints sent.
fn following(name: &str) -> (App, Rc<RefCell<Vec<ThemePaint>>>) {
    let dir = std::env::temp_dir().join(format!("plith-accent-{name}-{}", std::process::id()));
    let log = LogFile::open_at(&dir.join("plith.log")).unwrap();
    let mailbox = Arc::new(SceneMailbox::new(Scene::default(), Arc::default()));
    let mut app = App::new(
        mailbox,
        Arc::new(ShapeCell::default()),
        Arc::new(log),
        Arc::new(AtomicBool::new(false)),
    );
    let sent = Rc::new(RefCell::new(Vec::new()));
    app.attach_relayout(Painter(Rc::clone(&sent)));
    app.change(SettingChange::Accent(
        ThemeId::gece(),
        Some(AccentPick::Windows),
    ));
    sent.borrow_mut().clear();
    (app, sent)
}

#[test]
fn windows_accent_change_reaches_island() {
    let (mut app, sent) = following("reaches");
    let before = app.resolved().open;
    app.on_windows_accent(Some(rgb("#0078D4")));
    let sent = sent.borrow();
    assert_eq!(sent.len(), 1, "one new paint");
    let solved = app.resolved();
    assert_eq!(sent[0].open(), solved.open);
    assert_ne!(
        sent[0].open().flow.map(f32::to_bits),
        before.flow.map(f32::to_bits)
    );
}

#[test]
fn neutral_windows_accent_falls_back() {
    let (mut app, _sent) = following("neutral");
    let pack_default = app.resolved().open.flow;
    app.on_windows_accent(Some(rgb("#808080")));
    let resolved = app.resolved();
    assert_eq!(
        resolved.open.flow.map(f32::to_bits),
        pack_default.map(f32::to_bits)
    );
    assert_eq!(resolved.accent_shift, Shift::Fallback);
}

#[test]
fn same_value_no_resend() {
    let (mut app, sent) = following("same");
    let blue = rgb("#0078D4");
    app.on_windows_accent(Some(blue));
    app.on_windows_accent(Some(blue));
    assert_eq!(
        sent.borrow().len(),
        1,
        "an unrelated colour change costs nothing"
    );
    app.on_windows_accent(Some(rgb("#E81123")));
    assert_eq!(sent.borrow().len(), 2);
}
