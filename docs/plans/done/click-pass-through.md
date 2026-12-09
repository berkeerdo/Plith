# Click Pass-Through Implementation Plan

> A ticked box means the step was taken, not that nothing deviated. Deviations, deliberate omissions and decisions are in STATUS / journal. Task 1 Steps 2 to 5 stay open: the spike ran only in part (see the note under Task 1); the file drag, flicker and cost were then measured on the real gate in Task 6.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The collapsed island lets every click through to the window below unless the pointer
rested on it for 200 ms or Ctrl is held; when it is ready to take a click it shows a small cue.

**Architecture:** A pure `Gate` in `plith-core` turns pointer samples into `Through`, `Ready` or
`Drag`. The shell samples the pointer on its own timer (the window gets no mouse messages while
it is click-through) and emits the samples; the app owns the gate and is the single owner of
the click-through bit (hint or gate). The cue is a slightly larger rest shape, so it runs
through the existing spring motion and gets its own `motion` line.

**Tech Stack:** Rust 2024 workspace: `plith-core` (pure, unit tested), `plith-shell` (Win32
through the pinned `windows` crate), `plith` (app). Check any new `windows` API with context7.

**Spec:** `docs/specs/2026-12-08-click-pass-through-design.md`. Read it first; this plan argues
from it. Older rules it touches: ADR 0004 (hit testing), 0011 (click to expand), 0018 (file
drag), 0027 (presence).

## Global Constraints
- Rest: inside the drawn shape for `REST_MS = 200` while moving at most `REST_SLOP = 4.0` DIP.
  Ctrl with the pointer on the shape and the left button up: ready at once.
- A left button that is already down never makes the gate ready. Button down on the shape and
  no move-size loop: `Drag` (takes input for the drop target, no cue).
- Ready holds until the pointer leaves the shape. Expanded or summoned: gate off, input taken.
  After a collapse: through, fresh rest. A hint is click-through whatever the gate says.
- The window takes input **before** the cue shows. On the way out the order is free.
- Sampling runs only while the island is shown and collapsed and no demo runs.
- No setting, no hook, no injected input, no change to the OSD process.
- Motion bar: 240 fps at 240 Hz, 0 to 1 hitches, console session only, Warp minimized. No
  script moves the pointer.
- Limits: 500 source, 150 entry, 800 test, 80 per function; `foo.rs` + `foo/bar.rs`, never
  `mod.rs`. `window.rs` (469) and `window/tests.rs` (504) must not grow by more than a
  dispatch line: new shell code goes to `sampler.rs`.
- English code and docs, Turkish only in UI strings (none are added here), no em dash,
  Conventional Commits with a bullet body written to a file (`git commit -F`), no AI mention.
- Builds and full test runs: `node ~/.claude/bin/heavy-run.mjs -- <cmd>`, one at a time.
  Processes started from the tool shell use `CreateNoWindow`. Never `bash` from PowerShell,
  never `rm` with a variable or glob path, no `node -e` or `bash -c` one-liners.
- Work on branch `feature/click-pass-through` in a worktree (skill
  `superpowers:using-git-worktrees`). Commits on the branch are asked of Berke unless he said
  otherwise for this plan.

## Review Focus
1. A click in the very tick the gate turns ready: the window already takes input when the cue
   starts, never the other way round. Pinned in Task 4 (`ready_takes_input_before_the_cue`).
2. A press that started while ready, then the pointer slides off the pill before the release:
   the gate stays ready until the button is up, so the capture is never cut. Pinned in Task 2
   (`a_press_begun_ready_holds_until_release`).
3. A brief growing or shrinking under a resting pointer: the rest goes on, one cue, no flap
   between ready shapes. Pinned in Task 2 (`a_changing_shape_keeps_the_rest`) and Task 5
   (`ready_brief_keeps_one_motion_kind`).
4. A click while the island is still shrinking after a collapse: the gate is already through,
   the click reaches the window below, the island does not reopen. Pinned in Task 4
   (`collapse_starts_through_at_once`); pressed for real in Task 6 (demo `gate`).
5. A game or lock arriving while the gate is ready: sampling stops, the gate resets, the hint
   keeps click-through. Pinned in Task 4 (`away_resets_the_gate_and_stops_sampling`).

---

### Task 1: Spike, the four unknowns measured on this PC

Throwaway code on the branch, removed in Task 3. Needs Berke at the PC (console, or RDP for
steps 3 to 5; flicker in step 2 only counts at the console).

**Files:**
- Create: `crates/plith-shell/src/gate_spike.rs`
- Modify: `crates/plith-shell/src/lib.rs` (module), `crates/plith-shell/src/window.rs`
  (`shell_timer` dispatch, start when the env var `PLITH_GATE_SPIKE=1` is set)

- [x] **Step 1: Write the spike.** A shell timer (id below `FIRST_APP_TIMER`, 15 ms). Each
  tick: `GetCursorPos`, inside or outside the island shape (`shapes.latest()`), left button and
  Ctrl read **both** ways (`GetAsyncKeyState` and `GetKeyState`), `GetGUIThreadInfo(0)`
  `GUI_INMOVESIZE`. Start click-through. After 300 ms inside: `set_click_through(false)`; on
  leaving: `set_click_through(true)`. Button down and inside and no move-size: take input.
  Log through `ShellEvent::TopGuard(String)` (it only logs): every change of any reading, the
  cost of each style flip in ms, and every tick gap over 25 ms.
- [ ] **Step 2: Flicker and cost.** Release build, console session, Berke rests on and leaves
  the pill 20 times, once during a brief (volume key). Pass: he sees no flicker, the flip
  costs under 1 ms mean, no `motion` line of the brief gains a hitch.
- [ ] **Step 3: Clicks.** A browser tab under the pill: click at once (expected: the tab
  takes it), rest then click (the island opens). A window dragged by a title bar under the
  pill (expected: the drag goes on, log shows move-size).
- [ ] **Step 4: File drag.** Drag a file from Explorer onto the pill, moving; again and hold
  still right after entering. Expected: the shelf opens both times. Then a text selection
  dragged across the pill: nothing opens.
- [ ] **Step 5: Readings.** From the log: which of `GetAsyncKeyState` / `GetKeyState` told the
  truth for the left button and for Ctrl while another program had the foreground; whether
  `Enter` and `Leave` still arrive after a flip back; arrival to ready in ms.
- [x] **Step 6: Record.** Write `docs/quality/2026-12-09-gate-spike.md` with the
  numbers and Berke's words. **Stop and report if** the flip flickers or hitches, a file drag
  is not found, or neither key call reads the button: that is a design round, not a patch.
- [x] **Step 7: Commit** `chore(shell): gate spike`.

Steps 2 to 5 ran in part (2026-12-09): the key readings, the flip cost and the arrival time are
in the record; flicker, the file drag and the text selection were not looked at. Berke disliked
the cue-less spike, so the real gate is built with `REST_MS = 200` and judged with its cue. The
file drag is checked by hand first in Task 6 and still carries the stop rule.

### Task 2: The gate, pure logic

**Files:**
- Create: `crates/plith-core/src/gate.rs`, `crates/plith-core/src/gate/tests.rs`
- Modify: `crates/plith-core/src/lib.rs` (module)

**Interfaces (produces):**
```rust
pub const REST_MS: u64 = 200;
pub const REST_SLOP: f64 = 4.0;
/// One reading of the pointer. `at` is island DIP, `Some` only inside the drawn shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample { pub at: Option<(f64, f64)>, pub left: bool, pub ctrl: bool, pub move_size: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why { Rest, Ctrl }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateState { Through, Ready(Why), Drag }
impl GateState { pub fn takes_input(self) -> bool; pub fn cue(self) -> bool; } // cue: Ready only
impl Gate {
    pub fn new() -> Self;                                   // Through
    pub fn on_sample(&mut self, s: Sample, now_ms: u64) -> GateState;
    pub fn reset(&mut self) -> GateState;                   // Through, rest forgotten
    pub fn state(&self) -> GateState;
}
/// "gate: through -> ready (rest)", "gate: ready (ctrl) -> through", "gate: through -> drag".
pub fn gate_line(from: GateState, to: GateState) -> String;
```

Rules the tests pin (the rest anchors at the first inside sample; a sample more than
`REST_SLOP` from the anchor moves the anchor there and restarts the clock):

- [x] **Step 1: Write the failing tests** in `gate/tests.rs`, one per line, values as given:
  - `a_pass_by_stays_through`: inside at 0 and 100 ms, outside at 150: `Through` each time.
  - `a_rest_turns_ready`: inside (10, 10) at 0, (11, 10) at 199: `Through`; at 200: `Ready(Rest)`.
  - `jitter_past_the_slop_restarts`: (10, 10) at 0, (15, 10) at 200, (15, 10) at 499:
    `Through`; at 500: `Ready(Rest)`.
  - `ready_holds_while_moving_inside`: ready, then (60, 10): still `Ready(Rest)`.
  - `leaving_ends_ready`: ready, then `at: None`, left up: `Through`; back inside needs a new
    300 ms.
  - `ctrl_is_ready_at_once`: inside with `ctrl` at 0: `Ready(Ctrl)`.
  - `ctrl_released_early_goes_through`: `Ready(Ctrl)` at 0, ctrl up at 100: `Through`; at 300
    (same spot): `Ready(Rest)`. Ctrl up at 350 instead: `Ready(Rest)` straight away.
  - `button_down_never_rests`: inside with `left` and `move_size` from 0 to 1000: `Through`.
  - `button_down_on_the_shape_is_drag`: inside with `left`, no move-size: `Drag`; `takes_input`
    true, `cue` false.
  - `ctrl_does_not_count_while_the_button_is_down`: inside, `left`, `ctrl`: `Drag`, not ready.
  - `release_starts_a_fresh_rest`: `Drag` at 0 to 400, left up at 400: `Through`; at 699:
    `Through`; at 700: `Ready(Rest)`.
  - `a_press_begun_ready_holds_until_release`: ready, `left` down, then `at: None` with `left`:
    `Ready`; `at: None`, left up: `Through`.
  - `a_changing_shape_keeps_the_rest`: inside at 0 and 300 with different points less than 4
    DIP apart: `Ready(Rest)` (the gate knows no shape, only `at`).
  - `reset_forgets_everything`: ready, `reset()`: `Through`; the same inside sample right
    after: `Through` until 300 ms from it.
  - `gate_line_names_both_ends`: the three strings in the doc comment above.
- [x] **Step 2: Run** `cargo test -p plith-core gate` (focused, local): fails to compile.
- [x] **Step 3: Implement** `gate.rs`. Add or adjust the key read rules only if Task 1 Step 5
  says a reading is not available; then stop and report instead of guessing.
- [x] **Step 4: Run** the same command: all pass. `cargo clippy -p plith-core -- -D warnings`.
- [x] **Step 5: Commit** `feat(core): pointer gate for the collapsed island`.

### Task 3: The shell samples the pointer

**Files:**
- Create: `crates/plith-shell/src/sampler.rs`, `crates/plith-shell/src/sampler/tests.rs`
- Delete: `crates/plith-shell/src/gate_spike.rs` (literal path) and its start in `window.rs`
- Modify: `crates/plith-shell/src/window/event.rs`, `window/state.rs` (two `Cell`s),
  `window.rs` (`shell_timer` dispatch only), `away.rs` (`AwayHandle::set_sampling`), `lib.rs`

**Interfaces:**
- Consumes: `plith_core::gate::Sample`; `window::mouse::island_point`.
- Produces: `ShellEvent::Pointer(Sample)`; `AwayHandle::set_sampling(&self, on: bool)`;
  pure helpers `pub(crate) fn rate(near: bool) -> u32` (`SLOW_MS = 100`, `FAST_MS = 10`) and
  `pub(crate) fn should_emit(last: Option<Sample>, next: Sample) -> bool`.

Behaviour: `set_sampling(true)` starts the timer at `SLOW_MS`, `false` kills it and forgets
the last sample. A tick reads the pointer (`GetCursorPos`, `ScreenToClient`, `island_point`
against `shapes.latest()`), the buttons with the calls Task 1 proved, and move-size. "Near" is
the pointer within the window rectangle grown by 40 px; the timer period follows `rate(near)`.
`should_emit`: always while `next.at` is `Some` (the gate needs time to pass), otherwise only
when `next != last`.

- [x] **Step 1: Failing tests** in `sampler/tests.rs`: `rate(true) == 10`, `rate(false) ==
  100`; `should_emit(None, outside)` true; `should_emit(Some(outside), outside)` false;
  `should_emit(Some(inside), inside)` true; `should_emit(Some(inside), outside)` true; the
  button changing while outside emits.
- [x] **Step 2: Run** `cargo test -p plith-shell sampler`: fails.
- [x] **Step 3: Implement** `sampler.rs`, the event, the handle method, the dispatch line.
  Remove the spike.
- [x] **Step 4: Run** the focused tests and `cargo clippy -p plith-shell -- -D warnings`.
- [x] **Step 5: Commit** `feat(shell): pointer sampler for the gate`.

### Task 4: The app owns the gate and the click-through bit

**Files:**
- Create: `crates/plith/src/app/gate.rs`, `crates/plith/src/app/gate/tests.rs`
- Modify: `crates/plith/src/app/presence.rs` (`IslandWindow`, `apply_island`),
  `crates/plith/src/app/state.rs` (field, `ShellEvent::Pointer` arm),
  `crates/plith/src/app/input.rs` (expand and collapse call the sync),
  `crates/plith/src/app/tests.rs` (the two fakes gain `set_sampling`)

**Interfaces:**
- Consumes: `Gate`, `GateState`, `Sample`, `gate_line`; `ShellEvent::Pointer`.
- Produces: `IslandWindow::set_sampling(&self, on: bool)`; `App::on_pointer(&mut self, s:
  Sample)`; `App::sync_gate(&mut self)`, the only caller of `set_click_through`:
  `through = hint || (island == Shown && !expanded && !gate.takes_input())`,
  `sampling = island == Shown && !expanded && !suppression.any() && no demo`. It applies each
  only when it changed and logs `gate_line` on a gate change. `apply_island` calls it instead
  of flipping the bit itself (the `hint: click-through ...` log line stays). Expand, collapse,
  a suppression change and a summon call `gate.reset()` then `sync_gate()`.
- A `Click` that arrives while the gate is `Through` or `Drag` and the island is collapsed is
  dropped (a queued message from before the flip must not open the island).

- [x] **Step 1: Failing tests** in `app/gate/tests.rs` with the fake window recording calls:
  - `collapsed_island_starts_through_and_sampling`
  - `a_rest_takes_input` (two samples 300 ms apart: `set_click_through(false)` once)
  - `ready_takes_input_before_the_cue` (call order: click-through off, then the scene's rest
    changes; with Task 5 not built yet assert only the call and leave a `// cue order` test
    marked `#[ignore = "Task 5"]`, enabled there)
  - `leaving_goes_through_again`
  - `expand_stops_sampling_and_takes_input`
  - `collapse_starts_through_at_once` (collapse while the pointer is inside: through, and a
    `Click` delivered right after does not expand)
  - `a_hint_stays_through_when_the_gate_is_ready`
  - `away_resets_the_gate_and_stops_sampling`
  - `summoned_island_takes_input`
  - `a_demo_run_never_samples`
- [x] **Step 2: Run** `cargo test -p plith gate`: fails.
- [x] **Step 3: Implement.** Keep `presence.rs` under its size: the gate lives in `gate.rs`.
- [x] **Step 4: Run** the focused tests, then the whole suite once through `heavy-run.mjs`
  (`cargo test --workspace`), and clippy on the workspace.
- [x] **Step 5: Start it** (release, this PC, `CreateNoWindow`): the island shows, the log has
  `gate:` lines when the pointer rests and leaves, no panic in `plith.log`. Close with
  `WM_CLOSE` to `Plith.Notch`. Say which half was measured.
- [x] **Step 6: Commit** `feat(app): collapsed island lets clicks through`.

### Task 5: The ready cue

**Files:**
- Modify: `crates/plith-core/src/shapes.rs` (three shapes, `is_pill`, a `plain` helper),
  `crates/plith-core/src/motion.rs` (`MotionKind`), `crates/plith-core/src/pages/idle_pill.rs`
  (`rest_shape_for`), the idle model that calls it, `crates/plith/src/app/feed/hint.rs` or a
  new `feed/ready.rs` (`Feed::set_ready`), `crates/plith/src/app/gate.rs`
- Test: the `tests.rs` next to each

**Interfaces (produces):**
```rust
pub const REST_READY: IslandShape = IslandShape { width: 204.0, height: 33.0, radius: 16.5 };
pub const BRIEF_READY: IslandShape = IslandShape { width: 304.0, height: 33.0, radius: 16.5 };
pub const REST_HIDDEN_READY: IslandShape = IslandShape { width: 200.0, height: 6.0, radius: 0.0 };
pub fn plain(s: IslandShape) -> IslandShape;   // a ready shape's plain twin, others unchanged
pub fn rest_shape_for(look: IdleLook, hint: bool, brief: bool, ready: bool) -> IslandShape;
// MotionKind gains ReadyIn ("ready in") and ReadyOut ("ready out")
impl Feed { pub fn set_ready(&mut self, on: bool, mailbox: &SceneMailbox); }
```
The sizes are a first guess; Task 6 tunes them with Berke. A hint is never ready-shaped.

- [x] **Step 1: Failing tests.**
  - shapes: `is_pill` is true for `REST_READY` and `BRIEF_READY` and false for both Hidden
    shapes, as today; `plain(REST_READY) == REST`, `plain(BRIEF_READY) == BRIEF`,
    `plain(REST_HIDDEN_READY) == REST_HIDDEN`, `plain(PAGES[0]) == PAGES[0]`.
  - motion `classify`: `REST -> REST_READY` and `REST_HIDDEN -> REST_HIDDEN_READY` and
    `BRIEF -> BRIEF_READY` are `ReadyIn`, the reverses `ReadyOut`; `REST_READY -> BRIEF_READY`
    is `BriefIn`, `BRIEF_READY -> REST_READY` is `BriefOut` (`ready_brief_keeps_one_motion_kind`);
    `REST_READY -> PAGES[0]` is `Expand`; `PAGES[0] -> REST` stays `Collapse`;
    `REST_HIDDEN_READY -> BRIEF` is `BriefIn`.
  - idle pill: `rest_shape_for(look, true, _, true) == REST` for a hint; the six look, brief,
    ready combinations give the six shapes.
  - app: enable `ready_takes_input_before_the_cue`; `leaving_takes_the_cue_back`;
    `drag_shows_no_cue`.
- [x] **Step 2: Run** the focused tests in `plith-core` and `plith`: fail.
- [x] **Step 3: Implement.** `sync_gate` calls `feed.set_ready(gate.cue(), ..)` after the
  click-through call. Every existing caller of `rest_shape_for` passes its ready flag.
- [x] **Step 4: Run** the focused tests, the whole suite through `heavy-run.mjs`, clippy.
- [x] **Step 5: Commit** `feat(island): ready cue on a rested pointer`.

### Task 6: Demo, console run, Berke's hand check

**Files:**
- Modify: `crates/plith-core/src/demo.rs` and `demo/tests.rs` (`DemoStep::Rest(bool)`, words
  `rest on` / `rest off`, named demo `gate`), `crates/plith/src/app/input.rs` (the step feeds
  the gate two inside samples `REST_MS` apart at the pill's centre, or one outside sample)
- Create: `docs/quality/2026-12-09-click-pass-through.md`

Named demo `gate` (it presses in the middle of each motion):
`wait 1500; rest on; wait 1500; rest off; wait 1500; rest on; wait 60; rest off; wait 1500; volume 30; wait 600; rest on; wait 2500; rest off; wait 2500; rest on; wait 400; expand; wait 1500; collapse; wait 100; rest on; wait 1500; rest off; wait 1500`

- [x] **Step 1: Failing tests:** the parser accepts `rest on` and `rest off`, rejects `rest`
  and `rest maybe`; the `gate` demo parses; an app test runs `Rest(true)` then `Rest(false)`
  and sees ready then through with no sampler.
- [x] **Step 2: Implement, run** focused tests, then every CI step locally in order: fmt,
  clippy `-D warnings`, the workspace suite, `node scripts/structure-check.mjs`, the deps
  check and its test.
- [x] **Step 3: Console run.** `query session` shows console Active, log `remote false`, Warp
  minimized. `plith.exe --fixture banana --demo gate --exit-after-demo`, then again with
  `--idle-look hidden`. Table of every `motion` line (frames, fps, hitches, worst gap,
  retargets). Pass: 240 fps, 0 to 1 hitches each.
- [x] **Step 4: Berke by hand at the console**, normal start: click a browser tab under the
  pill; drag a window by a title bar under it; rest and click; Ctrl and click; drag a file to
  the shelf; a text selection across it; the same clicks over a brief and in the Hidden look;
  a click right after a collapse. His words go in the quality doc. Tune the cue sizes and
  `REST_MS` on his word (constants only; rerun Step 3 after a change).
- [x] **Step 5: Commit** `feat(demo): gate demo and console numbers`.

### Task 7: Decision, record, review

**Files:**
- Create: `docs/decisions/0032-collapsed-island-lets-clicks-through.md`
- Modify: `docs/decisions/0004-hit-testing.md` and `0011-click-to-expand.md` (one status line
  each: "narrowed by 0032" / "amended by 0032", nothing else), `docs/STATUS.md` (rewritten,
  at most 120 lines: move stale lines to `journal/2026-12.md`), `docs/ROADMAP.md` (the island
  in context row), this plan (boxes, honest banner, move to `plans/done/`)

- [x] **Step 1: ADR 0032** with the spike's numbers: what 0004 said ("clicks inside toggle"),
  what holds now, the rejected routes (re-sent click, hook, raw input), the known limits
  (touch and pen pass through; the first 200 ms).
- [x] **Step 2: Review** the whole branch with one reviewer (skill
  `superpowers:requesting-code-review`); fix Critical and Important, list the Minors.
- [x] **Step 3: Every CI step again** on the final commit; start the release build once more.
- [x] **Step 4: Docs** (STATUS, ROADMAP, journal, plan to `done/` with the banner).
- [ ] **Step 5: Ask Berke** for the commit, the push and the PR; merge is his word.
