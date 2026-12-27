# Film Mode Implementation Plan

> A ticked box means the step was taken, not that nothing deviated.
> Deviations: Task 1 Step 1 was skipped on Berke's word and the probe was not run; the code of
> Tasks 2 to 5 was written before its tests first ran, so "failing tests" were not watched
> failing; Tasks 2 to 5 are one commit. Merged as PR #15 on 2026-12-27. Open boxes: the probe
> (Task 1 Steps 1 and 4) and the film demo and hand checks of Task 6 (Steps 3 to 5) were not run
> as written; Berke saw the pause brief on 12-25 instead. Owed: why Dia resumed.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** While a film plays fullscreen the island stays away; pausing fades the pill in with the
time left, playing fades it out, and a volume change shows a slimmer OSD seal.

**Architecture:** `plith-media` watches every media session, not only the current one. A pure
tracker in `plith-core` turns "other fullscreen" into `Film { paused }` when the foreground
process is the source of a session, and `Presence` gains a `Paused` island. The render thread
fades the composition visual (no redraws). The slim seal is a flag on the OSD `Level` message.

**Tech Stack:** Rust 2024, `windows` crate (SMTC, DirectComposition effect group), existing crates.

**Spec:** `docs/specs/2026-11-29-island-in-context-design.md` (goal 3, "Decided details", "Calls
made after the builder check").

## Today in code (read 2026-12-16)
- Any fullscreen window already hides the island (`presence.rs`, `settled`), so film mode adds
  only the pause pill, the time left and the slim seal.
- `plith-media/src/service.rs` follows `GetCurrentSession` only: a paused film is invisible to
  it while Spotify is current. The file is 497 lines, so new code goes in a new file.
- `plith_core::app_route::matching::is_source` already matches a source id to a process (id,
  family, stem).
- The browser most often fullscreen in Berke's log is `dia.exe`, a packaged app.
- Nothing fades the island: `away.rs` shows and hides the window at once.

## Global Constraints
- Film is only ever a refinement of `OtherFullscreen`. Game wins; unsure stays `OtherFullscreen`.
- A film starts only after its session was seen **playing** while its window was fullscreen.
- The pill appears after 400 ms of pause (`PAUSE_SETTLE_MS`), so a seek or a buffer shows nothing.
- It stays for the whole pause and leaves on play. Fade in 180 ms, fade out 160 ms, no grow.
- Time left is `duration - position`, through `pages::media::format_time`. Copy, in `Lang::ALL`
  order (en, tr, de, es, fr, pt, it, pl): `{time} LEFT`, `KALAN {time}`, `NOCH {time}`,
  `QUEDAN {time}`, `RESTE {time}`, `FALTAM {time}`, `MANCANO {time}`, `ZOSTAŁO {time}`.
- No timeline from the source: the pill shows the user's usual idle look, never an invented time.
- The Hidden look shows no pause pill. Clicks follow the desktop gate (ADR 0032).
- Anti-goals: no work per frame in a game; the island and the seal never show the same change.
- Motion bar 240 fps at 240 Hz, 0 to 1 hitches, console only. Never move the mouse from a script.
- Limits 500 source, 800 test, 80 per function; no `mod.rs`; no em dash. Builds and tests through
  `node ~/.claude/bin/heavy-run.mjs -- <cmd>`, started with `CreateNoWindow`.
- Every commit is asked first (project rule).

## Calls made for this plan (Berke may correct)
- No mpv or PotPlayer list: it existed in WPF to hide the island, and every fullscreen hides it now.
- A background tab playing music under an F11 page in the same browser counts as film; harmless.
- No on/off setting in this version.
- Slim seal: 200 x 22 DIP, ruler and value only, no device label. Berke judges it on screen.
- Protocol v4: a dev build needs the installed helper replaced (`install-osd.ps1` under sudo, his yes).

## Review Focus
1. Alt+Tab away from a paused film and back: the pill is there again (Task 2).
2. Spotify playing over a paused film: the film is still paused, the pill stays (Task 3).
3. Play pressed during the fade in: it turns around and the window ends hidden (Task 4).
4. The island opened over a paused film, then play: it stays open, and goes away on collapse (Task 3).
5. The player closes while paused: the film ends with no stale time (Task 2).

---

### Task 1: Measure the sources, then watch every session

**Files:**
- Create: `crates/plith-media/src/watch.rs`, `crates/plith-media/src/watch/tests.rs`
- Modify: `crates/plith-media/src/service.rs` (wiring only, total at or under 500; move one
  private helper out to pay for it), `lib.rs`, `examples/probe_media.rs`
- Create: `docs/quality/2026-12-16-film-mode-sources.md`

**Interfaces:**
- Produces: `pub struct SourceState { pub source_id: String, pub playing: bool, pub timeline:
  Option<Timeline> }`; `MediaService::sources(&self) -> Vec<SourceState>`;
  `MediaService::subscribe_sources(&self) -> Receiver<Vec<SourceState>>`.

- [ ] **Step 1: Measure.** Run `probe_media` while Berke plays a film fullscreen in Dia and
  pauses it. Record source id, playing true and false, whether a timeline exists and whether its
  position is right on pause. Repeat with Spotify playing. If pause is not reported, stop and report.
- [x] **Step 2: Failing tests** for the pure `fn worth_sending(old: &[SourceState], new:
  &[SourceState]) -> bool`: `a_playing_position_alone_is_not_sent`, `a_pause_is_sent`,
  `a_seek_while_paused_is_sent`, `a_closed_session_is_sent`.
- [x] **Step 3: Implement** `watch.rs`: `SessionsChanged` on the manager, `PlaybackInfoChanged` and
  `TimelinePropertiesChanged` per session, all posted to the existing worker and coalesced.
  Handlers are removed on detach and on stop. Never read thumbnails or titles here.
- [ ] **Step 4:** `cargo test -p plith-media` passes; the probe prints every source's changes.
- [x] **Step 5: Commit** `feat(media): watch every session`

### Task 2: The film tracker in core

**Files:**
- Create: `crates/plith-core/src/situation/film.rs`, `crates/plith-core/src/situation/film/tests.rs`
- Modify: `crates/plith-core/src/situation.rs`, `crates/plith-shell/src/foreground.rs`

**Interfaces:**
- Produces: `Situation::Film { paused: bool }`; `pub struct FilmSource { pub playing: bool, pub
  left_s: Option<u64> }`; `pub const PAUSE_SETTLE_MS: u64 = 400`; `FilmTracker::update(&mut self,
  base: Situation, exe: Option<&str>, source: Option<FilmSource>, now_ms: u64) -> Situation`;
  `FilmTracker::due(&self) -> Option<u64>` (when a pause settles); `FilmTracker::left_s(&self) ->
  Option<u64>`.
- Produces: `ForegroundFacts.aumid: Option<String>`, from the process, else from the window's
  `PKEY_AppUserModel_ID` (store apps behind `ApplicationFrameHost`).

- [x] **Step 1: Failing tests:** `playing_in_fullscreen_is_film`; `a_game_is_never_film`;
  `paused_from_the_start_is_other_fullscreen`; `a_pause_under_400_ms_stays_playing` (399 playing,
  400 paused); `alt_tab_back_to_a_paused_film_is_paused` (desktop between);
  `another_process_does_not_inherit_the_film`; `a_gone_source_ends_the_film` (`left_s` is `None`);
  `no_timeline_has_no_time`.
- [x] **Step 2: Implement.** The latch is keyed by exe, survives `Desktop`, and ends when its
  source is gone. A pause after playing again starts a new settle time.
- [x] **Step 3:** `cargo test -p plith-core situation` passes.
- [x] **Step 4: Commit** `feat(core): film situation`

### Task 3: The pause pill

**Files:**
- Create: `crates/plith-core/src/lang/film.rs`, `crates/plith/src/app/film.rs`,
  `crates/plith/src/app/film/tests.rs`
- Modify: `crates/plith-core/src/presence.rs`, `crates/plith-core/src/pages/idle_pill.rs`,
  `crates/plith/src/services.rs` (wiring; it is over 500 total lines, count non-blank first), and
  in `crates/plith/src/app/`: `situation.rs`, `presence.rs`, `idle_facts.rs`

**Interfaces:**
- Consumes: Task 1 `SourceState`, Task 2 `FilmTracker`, `is_source`.
- Produces: `Island::Paused`; `IdleFacts.film: Option<String>` (the line, drawn by `hint_pill`);
  `film::source_of(sources: &[SourceState], exe: &str, aumid: Option<&str>) -> Option<FilmSource>`;
  a one-shot `FILM_TIMER` on a free `FIRST_APP_TIMER` offset, armed from `FilmTracker::due`.

- [x] **Step 1: Failing presence tests:** `a_playing_film_is_away`, `a_paused_film_shows_the_pill`,
  `play_hides_it_again`, `play_leaves_an_open_island_open`, `collapse_after_play_goes_away`.
- [x] **Step 2: Failing app tests:** `the_line_is_the_time_left` (duration 5400 s, position 2870 s,
  Turkish: `KALAN 42:10`); `without_a_timeline_the_look_stays`; `the_hidden_look_stays_hidden`;
  `another_playing_source_keeps_the_film_paused`; `a_volume_change_on_the_pause_pill_is_a_brief`;
  `every_language_fits_the_pill` (`9:59:59`, `hint_fits`).
- [x] **Step 3: Implement.** A brief replaces the line, then the line returns. Log
  `film: playing`, `film: paused left=<s|->`, `film: ended`, one line per change.
- [x] **Step 4:** `cargo test --workspace` passes. The island publisher reports the pause pill as
  visible and a playing film as hidden, with layout 1 unchanged.
- [x] **Step 5: Commit** `feat(app): pause pill over films`

### Task 4: The fade

**Files:**
- Create: `crates/plith-render/src/fade.rs`
- Modify: `crates/plith-core/src/scene.rs`, `crates/plith-render/src/target.rs`,
  `crates/plith-render/src/thread/run/engine.rs`, `crates/plith/src/app/presence.rs`,
  `crates/plith-core/src/demo.rs`

**Interfaces:**
- Produces: `pub enum Fade { #[default] None, In, Out }` as `Scene.fade`;
  `CompositionTarget::fade(&mut self, fade: Fade) -> Result<()>`; demo steps `film play|pause|off`
  and a built-in `film` script that also presses play inside both fades.

- [x] **Step 1: Failing app tests:** `a_pause_fades_in`; `play_fades_out_then_hides` (away only after
  the 160 ms timer); `pause_during_the_fade_out_keeps_the_window`; `other_shows_have_no_fade`.
- [x] **Step 2: Implement** with an `IDCompositionEffectGroup` opacity animation on the root visual,
  owned by the render thread. Opacity 0 is committed before the frame that shows the window. A
  turnaround starts from the current opacity. `Fade::None` sets 1. A recreated device starts at 1.
- [x] **Step 3:** `cargo test --workspace` passes; the demo parses.
- [x] **Step 4: Commit** `feat(render): fade the island over films`

### Task 5: The slim seal

**Files:**
- Create: `crates/plith-osd/src/paint/form.rs` (geometry per form)
- Modify: `crates/plith-ipc/src/message.rs`, `crates/plith-core/src/osd.rs`,
  `crates/plith/src/osd.rs`, `crates/plith/src/app/feed/osd.rs`, `crates/plith-osd/src/model.rs`,
  `crates/plith-osd/src/paint.rs`

**Interfaces:**
- Produces: `PROTOCOL_VERSION = 4`; `slim: bool` on `Message::Level`, `OsdLevel` and `OsdFrame`.

- [x] **Step 1: Failing tests:** `slim_round_trips`; `a_bad_slim_byte_is_a_flag_error`;
  `a_level_during_a_film_is_slim`; `a_level_in_a_game_is_not_slim`; `the_form_changes_only_from_hidden`
  (a seal on screen keeps its form); `slim_fits_100_and_every_muted_word`.
- [x] **Step 2: Implement.** The band window keeps its size; the slim form is centred at its top.
  The prewarm draws both forms.
- [x] **Step 3:** `cargo test --workspace` passes.
- [x] **Step 4: Commit** `feat(osd): slim seal over films`

### Task 6: ADR, CI steps, console

**Files:** Create `docs/decisions/0039-film-mode.md` and
`docs/quality/2026-12-DD-film-mode-console.md`; modify `docs/STATUS.md`, `docs/ROADMAP.md`.

- [x] **Step 1:** Every CI step locally: fmt, clippy `-D warnings`, full tests, structure check, deps.
- [x] **Step 2:** Branch-wide code review; fix what is real.
- [ ] **Step 3:** Console, `query session` first, `remote false`, Warp minimized: the `film` demo.
  Motion lines for the brief on the pill meet the bar; the fade is run by the compositor and has no
  `motion` line, so it is judged by eye and the record says so.
- [ ] **Step 4:** By hand, Berke: pause, play, seek, Alt+Tab, volume while playing and while
  paused, the island opened over a paused film, a game afterwards (normal seal, no pill).
- [ ] **Step 5:** ADR 0039, STATUS and ROADMAP; commit, then PR on his word.
