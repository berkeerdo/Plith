//! The OSD state: which brief shows, where the island springs have taken its shape, when to hide
//! and when to exit.
//!
//! Pure: no Windows calls, every time is an explicit `now` in seconds on one time base (the
//! render thread uses seconds since its origin, the same base the compositor clock reports).
//! The brief is the island's own (`brief_pill`), grown from [`SEAL_REST`] to [`BRIEF`] on the
//! island's springs (`IslandMotion`, tuning `brisk`) and shrunk back.

use plith_core::brief::Brief;
use plith_core::draw::DisplayList;
use plith_core::geometry::IslandShape;
use plith_core::island::IslandMotion;
use plith_core::lang::{Lang, Text, text};
use plith_core::osd::{OsdLevel, OsdMeter};
use plith_core::pages::idle_pill::brief_pill;
use plith_core::settings::display::OsdHold;
use plith_core::shapes::{BRIEF, REST_HIDDEN, SEAL_REST};
use plith_core::tuning::BRISK;
use plith_ipc::{Message, Meter};
use std::sync::Arc;

/// How long the helper waits for a new client after the last one went away, in seconds.
pub const EXIT_GRACE_S: f64 = 2.0;
/// How long a new helper waits for its first `Hello`, in seconds from time zero.
pub const START_GRACE_S: f64 = 10.0;
/// The longest the shrink after `Bye` may delay the exit, in seconds.
pub const BYE_SHRINK_S: f64 = 0.5;

/// What the painter draws for one frame: the island shape and the brief list inside it.
#[derive(Debug, Clone, PartialEq)]
pub struct SealFrame {
    /// The island's current size and corner radius in DIP.
    pub shape: IslandShape,
    /// The brief, laid out for [`BRIEF`]; the shape clips it.
    pub list: Arc<DisplayList>,
}

/// The label drawn before any `Level` has set one.
const DEFAULT_LABEL: &str = "VOLUME";

/// The core level of one `Level` message.
#[must_use]
pub fn level_of(meter: Meter, percent: u8, muted: bool, label: &str, muted_word: &str) -> OsdLevel {
    let meter = match meter {
        Meter::Volume => OsdMeter::Volume,
        Meter::Brightness => OsdMeter::Brightness,
    };
    OsdLevel {
        meter,
        percent,
        muted,
        label: label.to_owned(),
        muted_word: muted_word.to_owned(),
    }
}

/// The island's brief for `level`. Level nodes read only the label and the muted word, which
/// arrive localized, so the language does not change the list.
fn brief_of(level: &OsdLevel) -> Arc<DisplayList> {
    Arc::new(brief_pill(&Brief::Level(level.clone()), Lang::En))
}

/// Frames on the hidden sliver that touch every text slot of the brief (the label, the
/// percent, the muted word), so a prewarm pays the first-draw costs (text formats, layout
/// cache, glyphs) before the first show.
#[must_use]
pub fn warm_frames(label: &str, muted_word: &str) -> [SealFrame; 2] {
    let frame = |muted: bool| SealFrame {
        shape: REST_HIDDEN,
        list: brief_of(&level_of(Meter::Volume, 100, muted, label, muted_word)),
    };
    [frame(false), frame(true)]
}

/// The OSD state machine.
#[derive(Debug)]
pub struct OsdModel {
    /// The shape on its three springs.
    motion: IslandMotion,
    /// Where the shape is headed: [`BRIEF`] while showing, [`SEAL_REST`] otherwise.
    target: IslandShape,
    /// The last level shown, `None` before the first `Level`.
    level: Option<OsdLevel>,
    /// The brief of `level`; a new `Arc` only when the level changed.
    list: Arc<DisplayList>,
    hide_at: Option<f64>,
    /// How long a `Level` keeps the OSD up, one of the [`OsdHold`] choices.
    hold: OsdHold,
    exit_at: Option<f64>,
    /// When `Bye` arrived.
    bye: Option<f64>,
    /// Time of the previous step while animating; `None` at rest.
    last: Option<f64>,
    /// The list changed without the shape moving (a held key, mute): one repaint.
    dirty: bool,
}

impl Default for OsdModel {
    fn default() -> Self {
        Self::new()
    }
}

impl OsdModel {
    /// A hidden OSD with no client. Time zero is the helper's start: without a `Hello` by
    /// `START_GRACE_S` it exits.
    #[must_use]
    pub fn new() -> Self {
        Self {
            motion: IslandMotion::new(SEAL_REST, BRISK),
            target: SEAL_REST,
            level: None,
            list: Arc::new(DisplayList::empty()),
            hide_at: None,
            hold: OsdHold::default(),
            exit_at: Some(START_GRACE_S),
            bye: None,
            last: None,
            dirty: false,
        }
    }

    /// Applies one message received at `now`. `Level` shows (or keeps showing) and arms the
    /// hide at `now` plus the hold (1.5 s until `Prefs` set another); `Prefs` set the hold (the
    /// look is the render thread's); `Hide` shrinks at once; `Hello` disarms a pending exit;
    /// `Bye` shrinks and makes [`should_exit`](Self::should_exit) true once hidden (at most
    /// `BYE_SHRINK_S` later). Every message after `Bye` is ignored.
    pub fn apply(&mut self, msg: &Message, now: f64) {
        if self.bye.is_some() {
            return;
        }
        match msg {
            Message::Hello { .. } => self.exit_at = None,
            Message::Level {
                meter,
                percent,
                muted,
                label,
                muted_word,
            } => self.show(level_of(*meter, *percent, *muted, label, muted_word), now),
            Message::Hide => {
                self.hide_at = None;
                self.aim_rest(now);
            }
            Message::Prefs { hold_ms, .. } => self.set_hold(*hold_ms),
            Message::Ping => {}
            Message::Bye => {
                self.bye = Some(now);
                self.hide_at = None;
                self.aim_rest(now);
            }
        }
    }

    /// Shows `level`: a new list only when the level changed (the same level keeps the `Arc`
    /// and the painter's cached bitmap). From hidden or a shrink the shape grows again from
    /// where it is on screen, with no velocity carried down; while showing it stays put.
    fn show(&mut self, level: OsdLevel, now: f64) {
        if self.level.as_ref() != Some(&level) {
            self.list = brief_of(&level);
            self.level = Some(level);
            self.dirty = true;
        }
        self.hide_at = Some(now + f64::from(self.hold.ms()) / 1000.0);
        if self.target != BRIEF {
            self.mark_moving(now);
            self.motion = IslandMotion::new(self.motion.shape(), BRISK);
            self.motion.retarget(BRIEF);
            self.target = BRIEF;
        }
    }

    /// Sends the shape back to the rest line, unless it is already headed there.
    fn aim_rest(&mut self, now: f64) {
        if self.target != SEAL_REST {
            self.mark_moving(now);
            self.motion.retarget(SEAL_REST);
            self.target = SEAL_REST;
        }
    }

    /// Sets how long a `Level` keeps the OSD up, snapped to the nearest [`OsdHold`] choice. A
    /// hide already armed keeps its time; the next `Level` uses the new hold.
    pub fn set_hold(&mut self, ms: u16) {
        self.hold = OsdHold::nearest(i64::from(ms));
    }

    /// The hold in milliseconds.
    #[must_use]
    pub fn hold_ms(&self) -> u16 {
        self.hold.ms()
    }

    /// Starts the step clock at `now` when the model was at rest.
    fn mark_moving(&mut self, now: f64) {
        self.last.get_or_insert(now);
    }

    /// The client process ended at `now`: exit unless another `Hello` arrives within
    /// `EXIT_GRACE_S`.
    pub fn client_gone(&mut self, now: f64) {
        self.arm_exit(now + EXIT_GRACE_S);
    }

    /// The client closed the pipe at `now`: exit unless another `Hello` arrives within
    /// `EXIT_GRACE_S`.
    pub fn disconnected(&mut self, now: f64) {
        self.arm_exit(now + EXIT_GRACE_S);
    }

    /// Arms the exit at `at`, keeping an earlier one.
    fn arm_exit(&mut self, at: f64) {
        self.exit_at = Some(self.exit_at.map_or(at, |armed| armed.min(at)));
    }

    /// Fires the hide timer when due and advances the springs to `now`. Returns true while
    /// animating, and once after a change that moved no spring (it needs one repaint); false
    /// at rest, where nothing changes until a message or the [`deadline`](Self::deadline).
    pub fn step(&mut self, now: f64) -> bool {
        if self.hide_at.is_some_and(|at| now >= at) {
            self.hide_at = None;
            self.aim_rest(now);
        }
        let dt = self.last.map_or(0.0, |last| now - last);
        let mut settled = self.motion.step(dt);
        // A shrink whose height reached zero shows nothing more: the width and radius
        // springs would only move an invisible line, so it lands at the rest line now.
        if !settled && self.target == SEAL_REST && self.motion.shape().height <= 0.0 {
            self.motion = IslandMotion::new(SEAL_REST, BRISK);
            settled = true;
        }
        let animating = !settled;
        self.last = animating.then_some(now);
        let dirty = std::mem::take(&mut self.dirty);
        animating || dirty
    }

    /// The frame to draw.
    #[must_use]
    pub fn frame(&self) -> SealFrame {
        SealFrame {
            shape: self.motion.shape(),
            list: Arc::clone(&self.list),
        }
    }

    /// The label and muted word a prewarm draws: the last ones sent, else `"VOLUME"` and the
    /// English muted word.
    #[must_use]
    pub fn warm_words(&self) -> (&str, &str) {
        let label = self.level.as_ref().map_or("", |level| level.label.as_str());
        let word = self
            .level
            .as_ref()
            .map_or("", |level| level.muted_word.as_str());
        let label = if label.is_empty() {
            DEFAULT_LABEL
        } else {
            label
        };
        let word = if word.is_empty() {
            text(Text::Muted, Lang::En)
        } else {
            word
        };
        (label, word)
    }

    /// Whether the helper should exit at `now`: after `Bye` once hidden (or `BYE_SHRINK_S`
    /// after it), `EXIT_GRACE_S` after the client went away with no new `Hello`, or at
    /// `START_GRACE_S` when no `Hello` ever came.
    #[must_use]
    pub fn should_exit(&self, now: f64) -> bool {
        let bye_done = self
            .bye
            .is_some_and(|at| self.is_hidden() || now >= at + BYE_SHRINK_S);
        bye_done || self.exit_at.is_some_and(|at| now >= at)
    }

    /// The next time something is due while at rest (the hide, the exit or the end of the
    /// `Bye` shrink), `None` when nothing is.
    #[must_use]
    pub fn deadline(&self) -> Option<f64> {
        [
            self.hide_at,
            self.exit_at,
            self.bye.map(|at| at + BYE_SHRINK_S),
        ]
        .into_iter()
        .flatten()
        .reduce(f64::min)
    }

    /// Whether the shape is moving (a grow or a shrink), as opposed to a list-only change or a
    /// repaint.
    #[must_use]
    pub fn is_moving(&self) -> bool {
        !self.motion.is_settled()
    }

    /// Whether the brief is shown or growing (false while shrinking or hidden).
    #[must_use]
    pub fn is_showing(&self) -> bool {
        self.target == BRIEF
    }

    /// Whether nothing is on screen: the shape rests at the rest line.
    #[must_use]
    pub fn is_hidden(&self) -> bool {
        self.target == SEAL_REST && self.motion.is_settled()
    }

    /// Whether a new graphics stack should draw its warm frames: only while hidden (the first
    /// build and hidden rebuilds). A rebuild while the OSD is on screen skips them, since the
    /// warm present would blink over the shown frame until the repaint.
    #[must_use]
    pub fn wants_prewarm(&self) -> bool {
        self.is_hidden()
    }
}

#[cfg(test)]
mod tests;
