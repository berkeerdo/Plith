//! Film mode on the app side: it ties the media sessions to the window in front, feeds the
//! tracker in core, and shows the pause brief when the film pauses (ADR 0040).

use super::state::App;
use plith_core::app_route::matching::{Candidate, is_source};
use plith_core::brief::{BRIEF_HOLD_MS, paused_brief};
use plith_core::demo::FilmStep;
use plith_core::presence::Island;
use plith_core::situation::Situation;
use plith_core::situation::film::{FilmSource, FilmTime, FilmTracker};
use plith_media::{SourceState, Timeline, position_at};
use plith_shell::FIRST_APP_TIMER;
use std::time::{Duration, SystemTime};

/// A one-shot for the moment a pause has lasted long enough to count.
pub const FILM_TIMER: usize = FIRST_APP_TIMER + 13;

/// A one-shot that ends the pause brief's moment: the window goes away again over the film.
pub const PAUSE_TIMER: usize = FIRST_APP_TIMER + 15;

/// The tracker and what it is fed with.
#[derive(Debug, Default)]
pub(super) struct FilmHost {
    tracker: FilmTracker,
    /// What every media session does.
    sources: Vec<SourceState>,
    /// The packaged id of the film the tracker remembers.
    aumid: Option<String>,
    /// The last logged line, so a change is logged once.
    logged: Option<String>,
    /// The pause timer runs.
    armed: bool,
    /// The last answer was a paused film.
    was_paused: bool,
    /// The pause brief's moment runs: presence sees the pause until `PAUSE_TIMER`.
    moment: bool,
}

/// What the media session of the process `exe` (with the packaged id `aumid`) does; a playing
/// session wins over a paused one of the same app.
#[must_use]
pub fn source_of(sources: &[SourceState], exe: &str, aumid: Option<&str>) -> Option<FilmSource> {
    let front = Candidate {
        pid: 0,
        aumid: aumid.map(str::to_owned),
        exe_stem: exe.strip_suffix(".exe").unwrap_or(exe).to_owned(),
    };
    let mine = || sources.iter().filter(|s| is_source(&s.source_id, &front));
    let state = mine().find(|s| s.playing).or_else(|| mine().next())?;
    Some(FilmSource {
        playing: state.playing,
        time: state.timeline.map(|t| time_of(&t, state.playing)),
    })
}

/// Where the timeline stands now, in whole seconds.
fn time_of(timeline: &Timeline, playing: bool) -> FilmTime {
    let position = position_at(timeline, playing, SystemTime::now());
    FilmTime {
        left_s: timeline.duration.saturating_sub(position).as_secs(),
        length_s: timeline.duration.as_secs(),
    }
}

/// The session a demo's `film` step stands for, under the demo's foreground process.
fn demo_source(step: FilmStep, exe: &str) -> Vec<SourceState> {
    if step == FilmStep::Off {
        return Vec::new();
    }
    vec![SourceState {
        source_id: exe.to_owned(),
        playing: step == FilmStep::Play,
        timeline: Some(Timeline {
            position: Duration::from_secs(2870),
            duration: Duration::from_mins(90),
            stamp: SystemTime::now(),
        }),
    }]
}

impl App {
    /// Applies film mode to the classified `base`, and says what presence gets: a pause only
    /// for the pause brief's moment, so the window shows it and goes away again.
    pub(super) fn film_situation(&mut self, base: Situation) -> Situation {
        let now = self.now_ms();
        let (exe, aumid) = self.situation.front();
        let source = exe.and_then(|exe| source_of(&self.film.sources, exe, aumid));
        let situation = self.film.tracker.update(base, exe, source, now);
        if matches!(situation, Situation::Film { .. }) {
            self.film.aumid = aumid.map(str::to_owned);
        }
        self.sync_film_timer(now);
        self.sync_moment(matches!(situation, Situation::Film { paused: true }));
        self.log_film(&situation);
        let Situation::Film { paused } = situation else {
            self.tell_feed_film(false);
            return situation;
        };
        self.tell_feed_film(true);
        Situation::Film {
            paused: paused && self.film.moment,
        }
    }

    /// A level over a film shows on the slim seal.
    fn tell_feed_film(&mut self, on: bool) {
        if let Some(feed) = &mut self.feed {
            feed.set_film_seal(on);
        }
    }

    /// Runs the timer while a pause waits to count.
    fn sync_film_timer(&mut self, now: u64) {
        let Some(feed) = &self.feed else {
            return;
        };
        match self.film.tracker.due() {
            Some(at) => {
                let ms = u32::try_from(at.saturating_sub(now).max(1)).unwrap_or(1);
                feed.timers().set(FILM_TIMER, ms);
                self.film.armed = true;
            }
            None if std::mem::take(&mut self.film.armed) => feed.timers().kill(FILM_TIMER),
            None => {}
        }
    }

    /// Starts the pause brief's moment when a pause begins, and ends it when the film is no
    /// longer paused.
    fn sync_moment(&mut self, paused: bool) {
        let was = std::mem::replace(&mut self.film.was_paused, paused);
        if paused && !was {
            self.film.moment = true;
            if let Some(feed) = &self.feed {
                feed.timers().set(PAUSE_TIMER, BRIEF_HOLD_MS);
            }
        } else if !paused
            && std::mem::take(&mut self.film.moment)
            && let Some(feed) = &self.feed
        {
            feed.timers().kill(PAUSE_TIMER);
        }
    }

    /// The pause brief's moment ran out: the window goes away over the paused film.
    pub(super) fn on_pause_tick(&mut self) {
        if let Some(feed) = &self.feed {
            feed.timers().kill(PAUSE_TIMER);
        }
        self.film.moment = false;
        self.situation_to_presence();
    }

    /// Shows the pause brief when the window comes up for a pause; `was` is what it showed.
    pub(super) fn offer_pause(&mut self, was: &Island, island: &Island) {
        if *island != Island::Paused || *was == Island::Paused {
            return;
        }
        let brief = paused_brief(self.film.tracker.time());
        if let Some(feed) = &mut self.feed {
            feed.offer_pause(brief, &self.mailbox);
        }
    }

    /// One log line per change: `film: playing`, `film: paused left=2530`, `film: ended`.
    fn log_film(&mut self, situation: &Situation) {
        let line = match situation {
            Situation::Film { paused: true } => Some(format!(
                "film: paused left={}",
                self.film
                    .tracker
                    .time()
                    .map_or_else(|| String::from("-"), |t| t.left_s.to_string())
            )),
            Situation::Film { paused: false } => Some(String::from("film: playing")),
            _ => None,
        };
        if line == self.film.logged {
            return;
        }
        self.log.line(line.as_deref().unwrap_or("film: ended"));
        self.film.logged = line;
    }

    /// The pause timer ticked: the pause is asked again and counts now.
    pub(super) fn on_film_tick(&mut self) {
        if let Some(feed) = &self.feed {
            feed.timers().kill(FILM_TIMER);
        }
        self.film.armed = false;
        self.situation_to_presence();
    }

    /// On a wake: takes what the media sessions do now, when that changed.
    pub(super) fn poll_film(&mut self) {
        let news = self
            .feed
            .as_mut()
            .and_then(|feed| feed.services().take_sources());
        if let Some(sources) = news {
            self.set_film_sources(sources);
        }
    }

    /// What the media sessions do changed. A film whose session is gone is forgotten here, since
    /// a player that closes is no longer in front by then. The situation is asked again only when it can be a
    /// film: a track change on the desktop touches nothing here.
    pub(super) fn set_film_sources(&mut self, sources: Vec<SourceState>) {
        self.film.sources = sources;
        let film = &mut self.film;
        let gone = film
            .tracker
            .film()
            .is_some_and(|exe| source_of(&film.sources, exe, film.aumid.as_deref()).is_none());
        if gone {
            film.tracker.forget();
        }
        if self.situation.current(&self.settings.games) == Situation::OtherFullscreen {
            self.situation_to_presence();
        }
    }

    /// A demo's `film` step: the process in front plays, pauses or closes its film.
    pub(super) fn demo_film(&mut self, step: FilmStep) {
        let exe = self.situation.front().0.unwrap_or_default().to_owned();
        self.set_film_sources(demo_source(step, &exe));
    }
}

#[cfg(test)]
mod tests;
