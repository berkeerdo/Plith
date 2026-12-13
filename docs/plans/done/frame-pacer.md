# Frame Pacer Implementation Plan

> A ticked box means the step was taken, not that nothing deviated. Merged 2026-12-13 (PR #12, `a9bbda5f`). Deviations: Task 3 Step 2 closed without the volume key (note under it); a last-clock test and the consumer doc lines were added after the final review.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A public `FramePacer` in `plith-render` paces frames exactly as the island loop does
today, and the island loop uses it with no change in behaviour.

**Architecture:** The pacing fields of `Engine` (`clocks`, `prev_raw`, `timeline`, `stamper`,
`hz`, `period`, `now`) move behind one type in `plith-render/src/pacer.rs`; `Clocks` moves into
`pacer/clocks.rs`. The engine keeps its control flow and gets one thin `pace` method that wraps
the pacer's per-frame call with its own wait bookkeeping.

**Tech Stack:** Rust 2024 workspace; `plith-render` (D3D11 and DComp clocks behind
`FrameSource`), `plith-core` (`VsyncTimeline`, `FrameStamper`, `ClockHealth`, pure).

**Spec:** `docs/specs/2026-12-11-frame-pacer-design.md` (read it first, its reset table is the
contract). ADR 0035, amending 0034.

## Global Constraints
- No behaviour change: every existing test under `crates/plith-render/src/thread/tests*`
  passes **without an edit**. If one fails, the change is wrong, not the test.
- The reset table in the spec is copied exactly (restart, demotion, `set_display`).
- `on_wait` runs right after `source.wait()` returns, on success and on error, before the wait
  in ms is read; never on a failed clock open.
- Limits: 500 lines a source file, 80 a function, 800 a test file; `src/foo.rs` plus
  `src/foo/bar.rs`, never `mod.rs`. `engine.rs` (368 lines) must not grow.
- Builds and test runs: `node ~/.claude/bin/heavy-run.mjs -- <cmd>`. Never move the mouse from
  a script. Never call `bash` from the PowerShell tool.
- English everywhere, no em dash, Conventional Commits (subject 50 chars max), no AI mention.
  Lanes and subagents commit to `feature/frame-pacer` only.

## Review Focus
- A clock that fails on its first wait and is demoted: the motion's first wait is still noted
  (Task 1 test `wait_is_reported_on_a_dropped_sample`).
- Fast ticks that demote mid-motion: animation time runs on, no jump (Task 1
  `demotion_keeps_animation_time`).
- A display change mid-motion: new rate and first kind, stamper kept (Task 1
  `set_display_reopens_at_the_new_rate`; the thread relayout tests in Task 2).
- An empty order from a caller outside Plith: refused, not a panic (Task 1
  `new_refuses_an_empty_order`).
- The wake count on a clock error of the last kind (Task 1 `on_wait_runs_on_a_clock_error`).

---

### Task 1: `FramePacer` with its own tests

**Files:**
- Create: `crates/plith-render/src/pacer.rs`, `crates/plith-render/src/pacer/tests.rs`
- Move: `crates/plith-render/src/thread/clocks.rs` to `crates/plith-render/src/pacer/clocks.rs`
  (`pub(crate)` items; `thread.rs` and `run.rs`, `engine.rs` import it from the new path, no
  other change in this task)
- Modify: `crates/plith-render/src/lib.rs` (`pub mod pacer;` and
  `pub use pacer::{FramePacer, PacedFrame, Waited};`)

**Interfaces:**
- Produces:
  ```rust
  pub struct FramePacer<C, O, N> { /* clocks, prev_raw, timeline, stamper, hz, period, now */ }
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct PacedFrame { pub tick: Tick, pub anim_t: f64, pub dt: f64 }
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct Waited { pub wait_ms: f64, pub frame: Option<PacedFrame> }
  impl<C: FrameSource, O: FnMut(ClockKind) -> Result<C, ClockError>, N: Fn() -> f64> FramePacer<C, O, N> {
      pub fn new(open: O, order: Vec<ClockKind>, now: N, hz: f64) -> Option<Self>; // None for an empty order
      pub fn restart(&mut self);
      pub fn next_frame(&mut self, on_wait: impl FnOnce()) -> Result<Waited, String>;
      pub fn set_display(&mut self, hz: f64, order: Vec<ClockKind>);
      pub fn kind(&self) -> ClockKind;
      pub fn hz(&self) -> f64;
      pub fn period(&self) -> f64;
      pub fn now(&self) -> f64;
  }
  ```
- `next_frame` is today's `Engine::wait_clock` plus `timeline.lock` plus `stamper.stamp`, with
  the same order of work and the same error texts (`frame clock {kind} failed: {error}`, and
  `no frame clock: ...` from `Clocks::source`). `frame` is `None` for a dropped sample after a
  demotion and for a spurious wake (`lock` returned `None`).

- [ ] **Step 1: Write the failing tests** in `pacer/tests.rs`, on a scripted clock of their own
  (a `FrameSource` that pops `Result<f64, ClockError>` from a `VecDeque` and, before returning,
  advances a shared `Cell<f64>` time by a scripted amount; `open` hands out one script per
  `ClockKind` and can be told to fail a kind). `hz = 240.0`, `P = 1.0 / 240.0`.
  - `new_refuses_an_empty_order`: `FramePacer::new(open, vec![], now, 240.0).is_none()`.
  - `first_frame_anchors_one_period_after_its_wake`: Dcomp returns `1.0` →
    `frame == Some(PacedFrame { tick.vblank: 1.0, periods: 1, anim_t: 1.0 + P, dt: P })`.
  - `wait_is_reported_on_a_dropped_sample`: order `[Dcomp, Timer]`, Dcomp's wait takes 5 ms
    then `Err(Timeout)` → `Ok(Waited { wait_ms ≈ 5.0, frame: None })`, `kind() == Timer`.
  - `demotion_keeps_animation_time`: Dcomp returns `1.0`, `1.0001`, `1.0002`, `1.0003` (the
    third fast interval demotes), Timer returns `1.01` → frames `Some`, `None`, `None`, `None`,
    then `Some` with `anim_t == 1.0 + 2.0 * P` and `tick.vblank == 1.01` (timeline re-anchored,
    stamper kept).
  - `restart_goes_back_to_the_first_kind`: after the demotion above, `restart()` →
    `kind() == Dcomp`; the next frame at `2.0` has `anim_t == 2.0 + P` (stamper reset).
  - `set_display_reopens_at_the_new_rate`: mid-run `set_display(120.0, vec![Timer])` →
    `kind() == Timer`, `hz() == 120.0`, `period() == 1.0 / 120.0`; the next frame's `dt` is
    `1.0 / 120.0` and `anim_t` continues from the last one (stamper kept).
  - `last_clock_error_is_an_error`: order `[Timer]`, `Err(Timeout)` →
    `Err(e)` with `e.starts_with("frame clock timer failed")`.
  - `on_wait_runs_on_a_clock_error`: same as above with a counter in `on_wait` → counter `1`.
  - `failed_open_does_not_call_on_wait`: order `[Timer]`, opening Timer fails → `Err` starting
    with `"no frame clock: timer"`, counter `0`.
- [ ] **Step 2: Run them and see them fail to compile**
  Run: `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-render pacer`
  Expected: errors naming `FramePacer`.
- [ ] **Step 3: Implement `FramePacer`** in `pacer.rs` by moving the bodies of
  `Engine::restart_clock`, `wait_clock` and `observe_tick` and the relayout lines
  (`relayout.rs:122-125`) as they are; `wait_clock`'s `self.shared.wake()` becomes `on_wait()`
  at the same place, its `note_first_wait` stays with the engine (Task 2). Type docs say how a
  surface outside the island writes its loop: `restart` before each motion, a `None` frame
  means wait again, the OSD loop (`plith-osd/src/render.rs`) as the example shape.
- [ ] **Step 4: Run the pacer tests and the whole crate**
  Run: `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-render`
  Expected: all pass, the thread tests untouched.
- [ ] **Step 5: Commit** `feat(render): frame pacer as a public part`

### Task 2: The island loop on the pacer

**Files:**
- Modify: `crates/plith-render/src/thread/run/engine.rs` (fields, `restart_clock`,
  `wait_clock`, `observe_tick`, `aim`), `crates/plith-render/src/thread/run.rs` (`run_loop`,
  `animate`), `crates/plith-render/src/thread/run/ambient.rs`,
  `crates/plith-render/src/thread/run/relayout.rs`, `crates/plith-render/src/thread/run/material.rs:44`

**Interfaces:**
- Consumes: Task 1's `FramePacer`, `Waited`, `PacedFrame`.
- Produces: `Engine.pacer: FramePacer<C, O, N>` in place of `clocks`, `prev_raw`, `timeline`,
  `stamper`, `hz`, `period`, `now`; `Engine::pace(&mut self) -> Result<Option<PacedFrame>, String>`
  that calls `self.pacer.next_frame(|| self.shared.wake())`, sets `self.wait_ms` and calls
  `stats.note_first_wait(wait_ms)` when `stats` is `Some` (today's `wait_clock` side effects).
  `restart_clock` becomes `self.pacer.restart()`.

- [ ] **Step 1: Swap the fields** and route every use: `animate` and `ambient` replace
  `wait_clock` + `lock` + `stamp` with `let Some(frame) = self.pace()? else { continue; };`;
  `aim` and `ambient` read `self.pacer.hz()` and `self.pacer.kind()`; `animate` keeps
  `let drawn_by = self.pacer.kind();` at the same line (quirk kept, spec); `relayout.rs` calls
  `self.pacer.set_display(next.hz, order)` and logs `self.pacer.hz()`; `material.rs` reads
  `self.pacer.now()`. `run_loop` builds the pacer first and, on `None`, reports
  `Fatal::Error("no frame clock kinds to try")` as today.
- [ ] **Step 2: Run the crate tests, unchanged**
  Run: `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-render`
  Expected: all pass; `git diff --stat crates/plith-render/src/thread/tests*` shows nothing.
- [ ] **Step 3: Every CI step locally**
  Run, each through `heavy-run.mjs`: `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  `node scripts/structure-check.mjs`, and the deps check CI runs (see
  `.github/workflows/`).
  Expected: all green; `engine.rs` not longer than 368 lines.
- [ ] **Step 4: Commit** `refactor(render): island loop on the frame pacer`

### Task 3: Console run and the record

**Files:**
- Create: `docs/quality/2026-12-xx-frame-pacer.md`
- Modify: `docs/STATUS.md`, this plan (boxes), `docs/ROADMAP.md` if it lists the kit

- [x] **Step 1: Release build of `main` and of the branch** (`cargo build --release`, through
  `heavy-run.mjs`, `CreateNoWindow`), copied to two folders.
- [x] **Step 2: Console run, Berke present** (`query session` shows console; Warp minimized):
  for each build start `plith.exe`, run the `demo` and the `gate` demo with the demo driver and
  show the OSD once (a volume key, by Berke). Read the `motion` lines in
  `%LOCALAPPDATA%\Plith\plith.log`.
  Expected: the branch at the bar (240 fps at 240 Hz, 0 to 1 hitches a motion) and no worse
  than `main` in the same session; `remote false` in the log.
  Done 2026-12-11 without the volume key (not pressed in two 5-minute waits): the brief
  motions it starts are in the gate demo, measured on the branch.
- [x] **Step 3: Start the setup window** from the branch build once; it opens and closes.
- [x] **Step 4: Write the quality record** (both runs' lines side by side), tick the boxes,
  rewrite STATUS.
- [x] **Step 5: Commit** `docs(quality): frame pacer console run`; push and the PR are
  Berke's word. After the merge, message desktop-shell with the commit.
