# Brief changes Implementation Plan

> A ticked box means the step was taken, not that nothing deviated. Deviations, deliberate
> omissions and decisions are in STATUS / journal. Merged as PR #6 (`2f1601d9`, 2026-12-07).
> Task 2 Step 2 was never ticked during the run; its tests exist and pass. The Hidden look
> rule of this plan was changed by ADR 0030 (`plans/done/brief-hidden.md`).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** When the idle island is visible at rest, a volume, mute or brightness change, a track
change and a default output change grow the pill into one wider "brief" shape that shows the
change, and about 1.5 s after the last change it shrinks back. When the island cannot show the
change, the OSD seal shows it as today. One change never shows in both places.

**Architecture:** A pure `BriefRouter` in `plith-core` decides for every change: island, seal or
nothing. It works from a `Stage` (collapsed, suppressed, Hidden look, hint, settled) and from
whether the seal is still up. The feed sends every level change through the router before the
OSD sink. That makes the sink call at `feed/osd.rs:43` the single place where "who shows it" is
decided. A routed change sets `Idle.brief`. `Idle::rest()` then returns `BRIEF`, the
scene's `rest` retargets the spring, and the pill draws `brief_pill`. A feed timer clears the
brief. This is the same path the game hint uses (`feed/hint.rs`), with a wider shape.

**Tech Stack:** Rust 2024; existing `plith-core`, `plith`, `plith-render` crates; no new dependency.

**Spec:** `docs/specs/2026-11-29-island-in-context-design.md`. It covers goal 1, "Calls made
after the builder check" (who decides, brief priority) and the anti-goals. The code map was
measured on 2026-12-05 and is summed up below.

## Today in code (measured 2026-12-05)
- Level changes: `Feed::feed_osd` (`plith/src/app/feed/osd.rs:27`) diffs `reading(..)` with
  `changes(prev, &next, open)` (`plith-core/src/osd.rs:104`) and calls `sink(level)` (line 43).
  This is the only `Message::Level` sender. It returns early without a sink, and demo,
  fixture and idle-check runs have no sink.
- Track and output arrive as `Facts` diffs in `Feed::on_wake` (`feed.rs:~266`):
  `facts.media` (title, artist, source_id, playing; the timeline also changes it) and
  `facts.audio.default_id`. Neither has an event of its own, and neither reaches the seal today.
- The rest shape: `Idle::rest()` (`app/idle_facts.rs:113`) calls
  `rest_shape_for(look, hint)` (`plith-core/src/pages/idle_pill.rs:147`). The feed publishes
  it as `scene.rest`, and a collapsed rest change is an `Aimed` retarget.
- The game hint is the pattern to copy: `Feed::set_hint` (`feed/hint.rs:15`), `HINT_TIMER =
  FIRST_APP_TIMER + 11`, `idle_pill` draws `hint_pill` first, and the shape stays `REST`.
- At rest: there is no flag on the UI thread for it. `ShapeCell::latest()` gives a `ShapeFrame { shape,
  previous, .. }` (`plith-core/src/scene.rs:221`); `previous == shape` means no motion moved
  in the last painted frame.
- `MotionKind::classify` (`motion.rs:83`) works by `== REST`. `IslandMotion::retarget`
  (`island.rs:65`) uses card tunings when neither side is `REST`.
- There is no hover peek in the code (`input.rs:156`). The spec's "hover peek" rule has nothing
  to bind to yet.
- No headroom left: `feed.rs` 464, `settings.rs` 482, `app.rs` 484. `services.rs` 511 and
  `services/fixture.rs` 529 are over the limit, so do not grow them.

## Global Constraints
- Motion bar: 240 fps at 240 Hz, 0 to 1 hitches per motion, measured on the console only,
  with Warp minimized.
- Pure logic (router, change detection, shape choice, pill drawing) lives in `plith-core`
  with sibling `foo/tests.rs` files. The UI thread never draws.
- Limits: 500 source lines, 80 per function, 800 test; `foo.rs` + `foo/bar.rs`, never `mod.rs`.
  New code goes in new files (`plith-core/src/brief.rs`, `plith/src/app/feed/brief.rs`).
- Brief hold `BRIEF_HOLD_MS = 1500`, counted from the last change (spec; tuned on the console).
- Held key: repeated changes update the brief in place and never restart the grow motion.
- Anti-goal: never two indicators for one change; a brief never flickers while a key is held.
- Anti-goal: no hitch in a game from anything added. Suppressed means seal, as today.
- Copy: no new string. The output brief reuses `Text::DefaultOutput`, and the level brief uses
  `OsdLevel.label` and `muted_word`, which are already localized.
- Never move the mouse from a script; motions come from the demo driver.
- Builds and full test runs go through `node ~/.claude/bin/heavy-run.mjs -- <cmd>`. No em dash.

## Calls made for this plan (mine, Berke may correct)
- **One brief shape for every kind** (`BRIEF`, 300 x 32 DIP, r16, picked by Berke 2026-12-05). A newer brief of
  another kind then replaces the shown one with no width morph, so it is never "a second grow".
  Task 1's comps fixed the width.
- **The seal is sticky.** While the seal still shows from an earlier change (its hold,
  `display.osd_hold_ms`), the next level changes go to the seal too, even if the island has
  become free. The island is sticky the same way: while a brief shows, changes stay in the
  island even mid-grow.
- **Track and output have no seal fallback.** Today they show nowhere, so when the island
  cannot show them, nothing shows.
- **A click on a brief** opens the island as a click on the pill does today. The brief is
  dropped and later changes follow the open-page rules (seal, or quiet for that page's meter).
- **The brief's wider click area** for 1.5 s is accepted until click pass-through (part 2).
- **No setting.** Briefs are on whenever the look is not Hidden (YAGNI; the spec names none).
- **ADR 0029** records the routing rule (one indicator per change, the client decides, the seal
  and the island are each sticky).

## Review Focus
1. The seal is still up when the island becomes free (collapse just settled) and a key
   press comes: the change must stay on the seal. Test in Task 2.
2. A key is held while the grow motion is still in flight (not settled, brief shown): the change
   stays in the island, `rest` is not republished, there is no second grow. Tests in Task 2 and Task 5.
3. The first facts at start, a reconnected media session, or the same track re-reported
   (pause, play, timeline) must not make a track or output brief. Test in Task 2.
4. The island opens or is suppressed while a brief shows; then the timer fires. The brief is
   dropped at the open, the tick changes nothing, the page stays open. Test in Task 5.
5. The Hidden look, or a hint showing: no brief, and level changes go to the seal. Test in Task 2.

---

### Task 1: Mock the brief and let Berke pick

**Files:**
- Create: `design/brief/brief.html` (three kinds on the Gece and Halka materials, two widths)
- Create: `design/brief/README.md` (what was shown, what Berke picked)

**Interfaces:**
- Produces: the picked width of `BRIEF` and the layout per kind. Later tasks use the
  provisional values below until this task records otherwise.

- [x] **Step 1: Create the branch** `feature/brief-changes` in a worktree (`superpowers:using-git-worktrees`).
- [x] **Step 2: Draw the comps** at 1x and 2x, each against `REST` (200 x 32) for scale:
  level (label left, bar, percent right; the muted form with `muted_word` in place of the
  percent and a dimmed bar), track (title in Value style, artist in Label style, ellipsized),
  and output (`VARSAYILAN ÇIKIŞ` label, then the device name). Two widths: 300 and 340.
- [x] **Step 3: Render headless** (skill `headless-browser`), show Berke the PNGs, and
  record his pick in `design/brief/README.md`.
- [x] **Step 4: Commit** `docs(design): brief comps and the pick`.

### Task 2: The router and change detection in core

**Files:**
- Create: `crates/plith-core/src/brief.rs`, `crates/plith-core/src/brief/tests.rs`
- Modify: `crates/plith-core/src/lib.rs` (module)
- Create: `docs/decisions/0029-one-indicator-per-change.md`

**Interfaces:**
- Consumes: `OsdLevel` (`plith-core/src/osd.rs:22`).
- Produces:
  ```rust
  pub const BRIEF_HOLD_MS: u32 = 1500;
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub enum Brief { Level(OsdLevel), Track { title: String, artist: String }, Output { name: String } }
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
  pub struct Stage { pub collapsed: bool, pub suppressed: bool, pub hidden_look: bool, pub hint: bool, pub settled: bool }
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum Route { Island, Seal, Drop }
  #[derive(Debug, Default)]
  pub struct BriefRouter { /* shown: Option<Brief>, seal_until_ms: Option<u64> */ }
  impl BriefRouter {
      pub fn route(&mut self, change: Brief, stage: Stage, now_ms: u64, seal_hold_ms: u32) -> Route;
      pub fn expire(&mut self) -> bool;      // timer: clears shown, true if one was shown
      pub fn drop_shown(&mut self);          // the island opened, was suppressed, or the look changed
      pub fn shown(&self) -> Option<&Brief>;
  }
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub struct TrackId { pub source: String, pub title: String, pub artist: String }
  pub fn track_brief(prev: Option<&TrackId>, next: Option<&TrackId>) -> Option<Brief>;
  pub fn output_brief(prev_id: Option<&str>, next_id: Option<&str>, next_name: &str) -> Option<Brief>;
  ```
- Rules for `route`, in this order:
  1. A `Level` while `now_ms < seal_until` goes to `Seal` and pushes `seal_until` forward.
  2. The island is free when `collapsed && !suppressed && !hidden_look && !hint && (settled ||
     shown.is_some())`. Then `shown = Some(change)` and the route is `Island`.
  3. Otherwise a `Level` goes to `Seal` with `seal_until = now + hold`; `Track` and `Output`
     are `Drop`.

- [x] **Step 1: Write the failing tests** in `brief/tests.rs`:
  - `free_stage_routes_to_island`: a free, settled stage and `Level(35%)` gives `Island`, and
    `shown()` is that level.
  - `held_key_stays_in_island_mid_grow`: after one `Island` route, a stage with
    `settled: false` and `Level(40%)` still gives `Island`, and `shown()` holds 40.
  - `sticky_seal`: a level routes to `Seal` at t=0 because the stage is not collapsed, with hold
    1200. At t=500 the stage is free and settled, and the next level still gives `Seal`. At t=1800
    the stage is free and the route is `Island`.
  - `hidden_look_and_hint_go_to_seal`: either flag set makes a level `Seal` and a track `Drop`.
  - `suppressed_track_is_dropped`: suppressed makes `Track` give `Drop`, and `shown()` is `None`.
  - `expire_clears_once`: `expire()` is true once and false after that. `drop_shown` empties it.
  - `track_brief_needs_a_baseline`: `(None, Some(a))` gives `None`; `(Some(a), Some(a))` gives `None`;
    `(Some(a), Some(b with another title))` gives `Some(Track)`; `(Some(a), Some(empty title))` gives `None`.
  - `output_brief_on_switch_only`: `(None, Some("x"))` gives `None`; `(Some("x"), Some("x"))` gives `None`;
    `(Some("x"), Some("y"))` gives `Some(Output { name })`.
- [ ] **Step 2: Run them and see them fail:**
  `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-core brief::` gives a compile error.
  Not done: tests and code were written together, no RED run (tests pass, 4a24ad6).
- [x] **Step 3: Implement** `brief.rs` per the Interfaces and rules above.
- [x] **Step 4: Run the tests and see them pass:** the same command passes 8 tests.
- [x] **Step 5: Write ADR 0029** (context: two indicators; decision: the three rules above, the
  client decides, no new channel; consequence: track and output have no fallback).
- [x] **Step 6: Commit** `feat(core): route each change to brief or seal`.

### Task 3: The brief shape and its motion

**Files:**
- Modify: `crates/plith-core/src/shapes.rs` (`BRIEF`), `pages/idle_pill.rs:147`,
  `motion.rs:52-93`, `island.rs:65`, plus each module's sibling `tests.rs`

**Interfaces:**
- Produces: `pub const BRIEF: IslandShape` (width from Task 1, height 32, radius 16, the same
  `y` as `REST`); `rest_shape_for(look: IdleLook, hint: bool, brief: bool) -> IslandShape`
  (brief gives `BRIEF` unless the look is Hidden); `MotionKind::BriefIn` and `MotionKind::BriefOut`
  with `as_str` `"brief in"` and `"brief out"`; `pub fn is_pill(s: IslandShape) -> bool` (`REST` or `BRIEF`).

- [x] **Step 1: Write the failing tests:**
  - `brief_shape_for_every_look_but_hidden`: for each look except Hidden, `rest_shape_for(look,
    false, true) == BRIEF`; for Hidden it gives `REST_HIDDEN`.
  - `classify_brief`: `REST -> BRIEF` gives `BriefIn`; `BRIEF -> REST` gives `BriefOut`;
    `BRIEF -> page` gives `Expand`; `page -> REST` still gives `Collapse`.
  - `brief_retarget_uses_pill_tunings`: `BRIEF -> page` picks the same tunings as `REST -> page`,
    not the card-to-card ones.
- [x] **Step 2: Run them and see them fail:** `cargo test -p plith-core shapes:: motion:: island::
  idle_pill::` (through heavy-run).
- [x] **Step 3: Implement.** Update every caller of `rest_shape_for` (`Idle::rest` passes
  `false` until Task 5). In `classify` and `retarget`, test `is_pill` where the code compares
  with `REST` today.
- [x] **Step 4: Run the tests and see them pass.**
- [x] **Step 5: Commit** `feat(core): brief shape and its motion kinds`.

### Task 4: The brief pill

**Files:**
- Create: `crates/plith-core/src/pages/idle_pill/brief.rs`, `.../idle_pill/brief/tests.rs`
- Modify: `crates/plith-core/src/pages/idle_pill.rs` (`IdleFacts.brief`, `idle_pill` order)

**Interfaces:**
- Consumes: `Brief` (Task 2), `BRIEF` (Task 3), the picked layout (Task 1).
- Produces: `pub fn brief_pill(brief: &Brief, lang: Lang) -> DisplayList`;
  `IdleFacts.brief: Option<Brief>`. In `idle_pill` the hint comes first, then the brief,
  then the look.

- [x] **Step 1: Write the failing tests:**
  - `level_brief_size_and_text`: the size is `(BRIEF.w, BRIEF.h)`, and the list holds the label and `"35"`.
  - `muted_brief_shows_the_word`: a muted level holds `muted_word` and no percent.
  - `track_brief_holds_title_and_artist` and `output_brief_holds_label_and_name`: the output
    label is `text(Text::DefaultOutput, lang)`.
  - `long_title_fits`: a 200-character title stays inside `BRIEF.w` (check against the fit
    rules in `lang/fit.rs`).
  - `idle_pill_prefers_brief_over_look`: with `brief: Some(..)`, every look but Hidden draws the brief.
- [x] **Step 2: Run them and see them fail.**
- [x] **Step 3: Implement** per Task 1's pick, with the node styles `hint_pill` uses.
- [x] **Step 4: Run the tests and see them pass**, then the whole `idle_pill::` set, which must not regress.
- [x] **Step 5: Commit** `feat(core): draw the brief pill`.

### Task 5: Wire it in the feed

**Files:**
- Create: `crates/plith/src/app/feed/brief.rs`, `crates/plith/src/app/feed/brief/tests.rs`
- Modify: `crates/plith/src/app/feed/osd.rs` (route before the sink; compute without a
  sink), `app/idle_facts.rs` (`brief` field, `rest()`, `idle_facts`), `feed.rs` (call
  sites only, with net growth of at most 10 lines), the timer dispatch where `HINT_TIMER` is
  handled, and `input.rs` `expand_on` (drop the brief)

**Interfaces:**
- Consumes: Tasks 2 to 4.
- Produces: `pub const BRIEF_TIMER: usize = FIRST_APP_TIMER + 12;`
  `Feed::offer_brief(&mut self, change: Brief, scene: &Scene, mailbox: &SceneMailbox) -> Route`,
  `Feed::on_brief_tick(&mut self, mailbox: &SceneMailbox)`, `Feed::drop_brief(&mut self, mailbox)`,
  and `fn settled(frame: Option<ShapeFrame>, target: IslandShape) -> bool` (true when
  `shape == target && previous == shape`).
- Behaviour:
  - `feed_osd` routes each level. `Island` sets `Idle.brief`, republishes `scene.rest` only when
    it changes, rebuilds the pill and re-arms `BRIEF_TIMER` for `BRIEF_HOLD_MS`. `Seal` calls the
    sink if there is one. `Drop` does nothing.
  - The `seen` baseline stays as today, and levels are computed with or without a sink.
  - `on_wake` turns the media and `default_id` diffs into `track_brief` and `output_brief`
    and offers them.
  - The tick runs `expire()`, clears `Idle.brief` and republishes `rest`, which starts the shrink.

- [x] **Step 1: Write the failing tests**, with a fake sink that counts calls:
  - `level_goes_to_brief_not_sink`: a collapsed, settled scene gets a volume change. Then
    `idle.rest() == BRIEF`, the sink count is 0, and the timer is armed.
  - `held_key_no_republish`: three level changes in a row give one `rest` change and three pill
    rebuilds.
  - `open_page_goes_to_sink`: an expanded scene sends the level to the sink, and `rest` is unchanged.
  - `expand_drops_brief_and_tick_is_harmless`: a brief shows, then `expand_on`, then the tick
    fires. The scene stays expanded and `Idle.brief` is `None`.
  - `settled_reads_the_frame`: `None` gives false, a mid-motion frame gives false, and a still
    frame on target gives true.
  - `no_sink_still_briefs`: with no sink installed, the brief still shows (demo runs).
- [x] **Step 2: Run them and see them fail:** `cargo test -p plith feed::brief::` through heavy-run.
- [x] **Step 3: Implement** per the Interfaces and Behaviour above.
- [x] **Step 4: Run them and see them pass**, then the whole `plith` crate suite.
- [x] **Step 5: Commit** `feat(feed): show changes as a brief in the pill`.

### Task 6: Demo steps for measuring

**Files:**
- Modify: `crates/plith-core/src/demo.rs` (+ `demo/tests.rs`), `crates/plith/src/app/input.rs`
  (`apply_demo_steps`)

**Interfaces:**
- Produces: `DemoStep::Volume(u8)` (calls `Services::set_volume`). Parsed from `volume <0-100>`.
  A built-in script `brief`:
  `wait 1500; volume 30; wait 2500; volume 32; wait 80; volume 34; wait 80; volume 36; wait
  80; volume 38; wait 2500; content 1; wait 2500`.
  It is one brief-in and one brief-out per block; the held block is the middle one, and the
  track change is the last one.

- [x] **Step 1: Write the failing tests:** `parse_volume` (`volume 30` gives `Volume(30)`; `volume
  101` is an error) and `builtin_brief_parses`.
- [x] **Step 2: Run them and see them fail.**
- [x] **Step 3: Implement**, then extend `demo/tests.rs` only (`fixture.rs` must not grow).
- [x] **Step 4: Run them and see them pass.** Then do a local run under one hidden console:
  `plith.exe --fixture banana --demo brief --exit-after-demo` (`--fixture` takes a value). The
  log shows `motion brief in` three times and `motion brief out` three times. The held block's
  line shows `retargets 0` and no second `brief in` inside it.
  The tests passed on CI; the local run moved to Task 7 Step 3 (no local runs on this PC since
  2026-12-05, low RAM; Tasks 3 to 6 and the fix wave were verified on GitHub Actions, PR #6).
  Done there on 2026-12-07, after the first-change fix below.
- [x] **Step 5: Commit** `feat(demo): volume steps and the brief script`.

### Task 7: Gates, review, console

**Files:**
- Create: `docs/quality/2026-12-XX-brief-changes.md`
- Modify: `docs/STATUS.md`, `docs/ROADMAP.md`, `docs/journal/2026-12.md`; move this plan to `plans/done/`

- [x] **Step 1: Run every CI step** (memory: fmt, clippy `-D warnings`, the whole workspace
  suite, `node scripts/structure-check.mjs`, the deps check). Expected: all green, and the
  test count is above 2262.
- [x] **Step 2: Review the branch** (`superpowers:requesting-code-review`), against the Review
  Focus list and ADR 0029.
- [x] **Step 3: Console run, with Berke at the PC** (`query session`, Warp minimized, release
  build, `--demo brief`). Expected: every `brief in` and `brief out` at 240 fps with 0 to 1
  hitches. Record the hold time and width he wants.
  2026-12-07: the first run showed two briefs, not three. The first level change after start
  was taken as the OSD baseline (the baseline was read on the first wake, which in a fixture
  run is the change itself; `set_osd` also reset it, so the first key after the OSD link
  connects could vanish in a real run too). Fixed: the baseline is the facts the feed is built
  with, and a new sink keeps it. After the fix: three `brief in`, three `brief out`, each
  240.0 fps, 0 hitches, worst gap 4.2 ms, `retargets 0`; the held block grows once. Hold time
  and width: Berke's word still owed.
- [x] **Step 4: By hand, with Berke** (not scripted): real volume keys (held), mute, brightness
  if there is a laptop, the next track in Spotify, a default output switch, a key press in each
  of these cases, where only the seal must show: the Hidden look, an open page, a game, and
  right after a collapse.
  2026-12-07: Berke used it in the Karot look (volume, mute, track, output): "karaortta
  çalışıyor". Brightness (no laptop), an open page and a game were not checked by hand.
- [x] **Step 5: Ask Berke** before merging to `main`; then update the records and close the plan
  with the honest banner.
