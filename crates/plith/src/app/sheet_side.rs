//! The settings window side of the app: the window, its render thread and view state, and the
//! routing of window events to the steps the app takes. Routing is pure ([`route`]); the app
//! owns the settings and applies every change.

use crate::app::card_art::all_card_art;
use plith_core::draw::{DisplayList, TextStyle};
use plith_core::settings::change::SettingChange;
use plith_core::sheet::{
    KeyOutcome, SheetAction, SheetFacts, SheetTarget, SheetView, arm, close_field, close_list,
    commit_field, disarm, focus_field, focus_hex, on_key, open_field, open_list, sheet_build,
    sheet_hit, sync_field,
};
use plith_core::theme::Palette;
use plith_render::TextMeasure;
use plith_render::sheet::{SheetConfig, SheetRender};
use plith_shell::sheet_window::{SheetEvent, SheetWindow};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// What the app does after a window event.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Draw again: the view changed.
    Redraw,
    /// Apply and save a setting.
    Change(SettingChange),
    /// Close the window.
    Close,
    /// Put the text on the clipboard.
    Copy(String),
    /// Open the settings folder.
    OpenFolder,
    /// Turn start with Windows on or off.
    Autostart(bool),
    /// Check for an update now.
    UpdateCheck,
    /// Download and start the installer of the ready update.
    UpdateInstall,
    /// The client area is now this many pixels at this scale.
    Resize(u32, u32, f64),
    /// A recorder row was armed: free the hotkey combinations.
    Suspend,
    /// Recording ended: register the hotkeys again.
    Resume,
}

/// An empty list, for previews before the idle model exists.
#[must_use]
pub fn blank() -> DisplayList {
    DisplayList {
        nodes: Vec::new(),
        size: (0.0, 0.0),
    }
}

/// Whether keyboard focus is on the city field.
#[must_use]
pub fn field_focused(view: &SheetView, targets: &[SheetTarget]) -> bool {
    view.focus.is_some_and(|focus| {
        targets.iter().any(|t| {
            t.id == focus && matches!(t.action, SheetAction::FocusField | SheetAction::FocusHex)
        })
    })
}

/// Turns one window event into the steps the app takes, updating `view`. `targets` are the
/// click targets of the sheet as last built from `facts` and `view`.
pub fn route(
    event: SheetEvent,
    facts: &SheetFacts,
    view: &mut SheetView,
    targets: &[SheetTarget],
) -> Vec<Step> {
    match event {
        SheetEvent::Move(x, y) => {
            let mut steps = hover(view, sheet_hit(targets, x, y).map(|t| t.id));
            steps.extend(field::moved(facts, view, targets, (x, y)));
            steps
        }
        SheetEvent::Leave => hover(view, None),
        SheetEvent::Down(x, y) => field::down(facts, view, targets, (x, y)),
        SheetEvent::Up => field::released(view),
        SheetEvent::Click(..) if field::is_drag_release(view) => Vec::new(),
        SheetEvent::Click(x, y) => click(facts, view, sheet_hit(targets, x, y)),
        SheetEvent::Key(key) => match on_key(facts, view, key) {
            KeyOutcome::Redraw => vec![Step::Redraw],
            KeyOutcome::Act(action) => {
                let mut steps = Vec::new();
                act(facts, view, action, &mut steps);
                steps
            }
            KeyOutcome::Recorded(change) => {
                // The change first, so the resume registers the new combination.
                let mut steps: Vec<Step> = change.map(Step::Change).into_iter().collect();
                steps.extend([Step::Resume, Step::Redraw]);
                steps
            }
            KeyOutcome::Copy(text) => vec![Step::Copy(text)],
            KeyOutcome::Close => close(view),
            KeyOutcome::Nothing => Vec::new(),
        },
        SheetEvent::Resized {
            width_px,
            height_px,
            scale,
        } => vec![Step::Resize(width_px, height_px, scale)],
        SheetEvent::Closed => close(view),
        SheetEvent::Deactivated => deactivate::route(facts, view),
    }
}

fn hover(view: &mut SheetView, id: Option<plith_core::sheet::FocusId>) -> Vec<Step> {
    if view.hover == id {
        return Vec::new();
    }
    view.hover = id;
    vec![Step::Redraw]
}

/// The city typed so far, as a change, when it differs from the saved one; the field loses
/// focus either way.
fn commit(view: &mut SheetView) -> Vec<Step> {
    commit_field(view)
        .map(|city| Step::Change(SettingChange::City(city)))
        .into_iter()
        .collect()
}

/// Ends an armed recorder row without a change: the hotkeys come back. Empty when none is armed.
fn release(view: &mut SheetView) -> Vec<Step> {
    if view.recording.is_none() {
        return Vec::new();
    }
    disarm(view);
    vec![Step::Resume]
}

/// A click while a row is armed ends the recording, unless it lands on the armed row itself.
fn click(facts: &SheetFacts, view: &mut SheetView, hit: Option<&SheetTarget>) -> Vec<Step> {
    let on_armed = matches!(
        (view.recording, hit.map(|t| &t.action)),
        (Some(armed), Some(SheetAction::Record(id))) if armed == *id
    );
    if on_armed {
        return Vec::new();
    }
    let mut steps = release(view);
    let released = !steps.is_empty();
    steps.extend(click_target(facts, view, hit));
    if released {
        steps.push(Step::Redraw);
    }
    steps
}

fn click_target(facts: &SheetFacts, view: &mut SheetView, hit: Option<&SheetTarget>) -> Vec<Step> {
    if let Some(field) = hit.filter(|t| t.action == SheetAction::FocusField) {
        if view.focus == Some(field.id) {
            // Already editing: keep the text and the caret.
            return Vec::new();
        }
        let mut steps = commit(view);
        view.focus = Some(field.id);
        focus_field(facts, view);
        steps.push(Step::Redraw);
        return steps;
    }
    if let Some(hex) = hit.filter(|t| t.action == SheetAction::FocusHex) {
        if view.focus == Some(hex.id) {
            return Vec::new();
        }
        let mut steps = commit(view);
        view.focus = Some(hex.id);
        focus_hex(view);
        steps.push(Step::Redraw);
        return steps;
    }
    let had_focus = view.focus.is_some();
    let mut steps = commit(view);
    match hit {
        Some(target) => act(facts, view, target.action.clone(), &mut steps),
        None if had_focus => steps.push(Step::Redraw),
        None => {}
    }
    steps
}

/// A click's or a key's action.
fn act(facts: &SheetFacts, view: &mut SheetView, action: SheetAction, steps: &mut Vec<Step>) {
    match action {
        SheetAction::Section(section) => {
            close_field(view);
            view.section = section;
            steps.push(Step::Redraw);
        }
        SheetAction::Change(change) => {
            close_list(view);
            sync_field(facts, view, &change);
            steps.push(Step::Change(change));
        }
        SheetAction::OpenList(row) => {
            open_list(facts, view, row);
            steps.push(Step::Redraw);
        }
        SheetAction::CloseList => {
            close_list(view);
            steps.push(Step::Redraw);
        }
        SheetAction::FocusField => {
            focus_field(facts, view);
            steps.push(Step::Redraw);
        }
        SheetAction::OpenFolder => steps.push(Step::OpenFolder),
        SheetAction::Autostart(on) => steps.push(Step::Autostart(on)),
        SheetAction::UpdateCheck => steps.push(Step::UpdateCheck),
        SheetAction::UpdateInstall => steps.push(Step::UpdateInstall),
        SheetAction::OpenField(kind) => {
            open_field(facts, view, kind);
            steps.push(Step::Redraw);
        }
        // The press already started the drag; the click that follows does nothing.
        SheetAction::Drag(_) => {}
        SheetAction::Record(id) => {
            arm(view, id);
            steps.extend([Step::Suspend, Step::Redraw]);
        }
        SheetAction::FocusHex => {
            focus_hex(view);
            steps.push(Step::Redraw);
        }
    }
}

/// Closing commits a city still being typed, as losing focus does.
fn close(view: &mut SheetView) -> Vec<Step> {
    close_list(view);
    let mut steps = release(view);
    steps.extend(commit(view));
    steps.push(Step::Close);
    steps
}

/// The open settings window, its render thread and what it shows.
pub struct SheetSide {
    window: SheetWindow,
    render: Option<SheetRender>,
    /// Measures the field text; `None` when DirectWrite failed (the caret then stays at 0).
    measure: Option<TextMeasure>,
    /// The view state.
    pub view: SheetView,
    /// The targets of the last build.
    targets: Vec<SheetTarget>,
    /// True when the view or the facts changed since the last build.
    stale: bool,
    /// The last list built and not yet handed to the render thread.
    pending: Option<DisplayList>,
    /// The field text and caret the caret position was measured for.
    measured: Option<(String, usize)>,
    /// The title's text.
    title: String,
    /// The palette the render thread paints in.
    palette: Palette,
    /// Set by the window's panic report.
    panicked: Rc<Cell<bool>>,
    /// Whether the About icon decoded; without it the header draws without the icon.
    has_icon: bool,
    /// Set by the render thread when it ends on an error.
    dead: Arc<AtomicBool>,
    /// Pixels per DIP of the window now.
    scale: f64,
    /// The colour field art the render thread has.
    field_art: field::Delivered,
}

/// What opening the window needs besides the facts.
pub struct Opening {
    /// The monitor to center on (`HMONITOR` value).
    pub monitor: isize,
    /// The window title.
    pub title: String,
    /// The palette the window opens in.
    pub palette: Palette,
    /// The window's events, called on the UI thread.
    pub on_event: Box<dyn FnMut(SheetEvent)>,
    /// Called with the message when the window's callback panics.
    pub on_panic: Box<dyn Fn(String)>,
    /// Called from the render thread with the message when it ends on an error.
    pub on_fatal: Box<dyn Fn(String) + Send>,
}

impl SheetSide {
    /// Opens the window on `view` and starts its render thread.
    ///
    /// # Errors
    /// Returns a log line when the window or its render thread cannot start.
    pub fn open(opening: Opening, view: SheetView) -> Result<SheetSide, String> {
        let panicked = Rc::new(Cell::new(false));
        let on_panic = {
            let panicked = Rc::clone(&panicked);
            let report = opening.on_panic;
            Box::new(move |message: String| {
                panicked.set(true);
                report(message);
            })
        };
        let window = SheetWindow::open(
            opening.monitor,
            &opening.title,
            true,
            opening.on_event,
            on_panic,
        )
        .map_err(|error| format!("settings window: cannot open: {error}"))?;
        let dead = Arc::new(AtomicBool::new(false));
        let on_fatal = {
            let dead = Arc::clone(&dead);
            let report = opening.on_fatal;
            Box::new(move |message: String| {
                dead.store(true, Ordering::Release);
                report(message);
            })
        };
        let (width_px, height_px, scale) = window.client_px();
        let icon = icon::icon_art(icon::TILE_PNG, scale);
        let has_icon = icon.is_some();
        let config = SheetConfig {
            hwnd: window.hwnd(),
            width_px,
            height_px,
            scale,
            palette: opening.palette,
            // The theme card thumbnails ride along; like the icon they are fixed for the
            // window's life, decoded at the scale it opens on.
            art: icon.into_iter().chain(all_card_art(scale)).collect(),
        };
        let render = SheetRender::spawn(config, on_fatal)
            .map_err(|error| format!("settings window: render failed to start: {error}"))?;
        Ok(SheetSide {
            window,
            render: Some(render),
            measure: TextMeasure::new().ok(),
            view,
            targets: Vec::new(),
            stale: true,
            pending: None,
            measured: None,
            title: opening.title,
            palette: opening.palette,
            panicked,
            dead,
            has_icon,
            scale,
            field_art: None,
        })
    }

    /// Whether the About icon decoded when the window opened.
    #[must_use]
    pub fn has_icon(&self) -> bool {
        self.has_icon
    }

    /// Restores and focuses the open window.
    pub fn raise(&self) {
        self.window.raise();
    }

    /// Whether the window callback panicked or the render thread died: the app closes it.
    #[must_use]
    pub fn broken(&self) -> bool {
        self.panicked.get() || self.dead.load(Ordering::Acquire)
    }

    /// Sets the caption when it differs.
    pub fn set_title(&mut self, title: &str) {
        if self.title != title {
            title.clone_into(&mut self.title);
            self.window.set_title(title);
        }
    }

    /// Switches the window's colours when the palette differs; the render thread paints the
    /// last list again in them. The caption stays dark: the window is always on Gece's floor.
    pub fn set_palette(&mut self, palette: Palette) {
        if self.palette == palette {
            return;
        }
        self.palette = palette;
        if let Some(render) = &self.render {
            render.set_palette(palette);
        }
    }

    /// Marks the list for a rebuild: the facts changed.
    pub fn touch(&mut self) {
        self.stale = true;
    }

    /// Routes one event against targets built from `facts`.
    pub fn route(&mut self, event: SheetEvent, facts: &SheetFacts) -> Vec<Step> {
        self.build(facts);
        let steps = route(event, facts, &mut self.view, &self.targets);
        self.window.set_recording(self.view.recording.is_some());
        if !steps.is_empty() {
            self.stale = true;
        }
        steps
    }

    /// Hands the client size to the render thread.
    pub fn resize(&mut self, width_px: u32, height_px: u32, scale: f64) {
        if scale.is_finite() && scale > 0.0 {
            self.scale = scale;
        }
        if let Some(render) = &self.render {
            render.resize(width_px, height_px, scale);
        }
    }

    /// Whether the caret blinks now.
    #[must_use]
    pub fn caret_wanted(&self) -> bool {
        field_focused(&self.view, &self.targets)
    }

    /// Flips the caret.
    pub fn blink(&mut self) {
        self.view.caret_on = !self.view.caret_on;
        self.stale = true;
    }

    /// Rebuilds the list and the targets when stale and publishes a list not yet published.
    pub fn publish(&mut self, facts: &SheetFacts) {
        self.window.set_recording(self.view.recording.is_some());
        self.build(facts);
        if let Some(render) = &self.render {
            // The art goes first: the list may name it.
            field::deliver(render, &mut self.field_art, facts, &self.view, self.scale);
        }
        if let (Some(list), Some(render)) = (self.pending.take(), &self.render) {
            render.publish(Arc::new(list));
        }
    }

    /// Rebuilds the list and the targets when stale; the list waits in `pending`.
    fn build(&mut self, facts: &SheetFacts) {
        if !self.stale {
            return;
        }
        self.measure_field();
        let (list, targets) = sheet_build(facts, &self.view);
        self.targets = targets;
        self.pending = Some(list);
        self.stale = false;
    }

    /// Fills the caret position and the text width for the field's text, when either moved.
    fn measure_field(&mut self) {
        let field = &self.view.field;
        let now = (field.text.clone(), field.caret);
        if self.measured.as_ref() == Some(&now) {
            return;
        }
        let Some(measure) = self.measure.as_mut() else {
            return;
        };
        let before: String = field.text.chars().take(field.caret).collect();
        self.view.caret_x = measure.width(&before, TextStyle::Body);
        self.view.text_w = measure.width(&field.text, TextStyle::Body);
        self.measured = Some(now);
    }

    /// Stops the render thread, then destroys the window; the view goes back to the caller.
    #[must_use]
    pub fn close(mut self) -> SheetView {
        if let Some(render) = self.render.take() {
            render.stop_and_join();
        }
        let view = std::mem::take(&mut self.view);
        self.window.close();
        view
    }
}

mod deactivate;
mod field;
mod icon;

#[cfg(test)]
mod tests;
