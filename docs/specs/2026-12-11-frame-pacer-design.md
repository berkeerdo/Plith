# Frame pacer: kit stage 1 as a shared part, not a shared loop

Date: 2026-12-11. ADR 0035 (amends 0034, stage 1). Asked for by desktop-shell (its ADR 0003 and
0009), whose menu bar needs Plith's 240 fps pacing without Plith's island.

## Intent
desktop-shell builds a menu bar that must move at Plith's bar (240 fps at 240 Hz, 0 to 1
hitches). The pacing that gets Plith there (clock choice and demotion, vblank phase lock, whole
period steps) is buried in the island's render loop. Stage 1 lifts that pacing into one public
part that the island uses and another program can use, with **no behaviour change** in Plith.

## Why a part, not a loop (approaches)
- **A. A generic loop with a driver trait** (ADR 0034 as written). The island loop interleaves
  page prewarm, ambient runs, material, relayout and mailbox takes with the clock waits; a trait
  would need a hook for each, and the result is the island loop with hooks. It also reshapes
  Plith's hottest code.
- **B. A shared pacing part; each surface writes its own short loop** (chosen, Berke
  2026-12-11). The island loop keeps its control flow line for line; only the pacing state moves
  behind one type. `plith-osd` already shows the shape a small consumer takes: its own 440-line
  loop on Plith's clock and GPU parts. A menu bar is closer to the OSD (mostly still, small
  motions) than to the island.
- **C. One loop for island, OSD and sheet.** Three different wake models (mailbox park, channel
  with a deadline, paint on arrival); rejected as stage 1 scope and a behaviour change for two of
  them.

## Today
`plith-render/src/thread/run/engine.rs` (`Engine`) holds the pacing in loose fields:
`clocks: Clocks<C, O>` (`thread/clocks.rs`: lazy open, demotion down `order`, restart,
`replace_order`), `prev_raw`, `timeline: VsyncTimeline`, `stamper: FrameStamper`, `period`,
`hz`, `now` (also read by `run/material.rs` for the material time), `wait_ms`. Callers:
- `run.rs` `animate`: `wait_clock()?` then `timeline.lock(raw)` then `stamper.stamp(tick)`.
- `run/ambient.rs`: the same three steps; it uses `tick.periods`.
- `engine.rs`: `restart_clock` (clock restart, `prev_raw`, timeline and stamper reset),
  `wait_clock` (wait, `stats.note_first_wait`, `observe_tick`, demotion with a dropped sample,
  the last clock never demoted), `observe_tick`.
- `run/relayout.rs`: a display change sets `period`, `timeline = VsyncTimeline::new(hz)` and
  `clocks.replace_order(order)`.
- `aim` names the clock kind in `MotionStats::new`; `animate` reads `clocks.kind()` for the
  report.

## Design
- A public `FramePacer<C, O, N>` in `plith-render` (`src/pacer.rs`, with `src/pacer/` for its
  parts and tests), generic over the same `C: FrameSource`, `O: FnMut(ClockKind) -> Result<C,
  ClockError>` and `N: Fn() -> f64` the loop already uses. It owns what is listed under Today:
  the clocks (the `Clocks` type moves in, private), `prev_raw`, the timeline, the stamper, `hz`,
  `period` and `now`.
- Its surface, matching today's call sites one to one:
  - `new(open, order, now, hz)` refuses an empty `order` (`Clocks::kind` would underflow);
    `run_loop` turns that into today's `Fatal::Error("no frame clock kinds to try")`.
  - `restart()`: what `restart_clock` does.
  - one call per frame that waits, observes, demotes, locks and stamps, and returns either a
    paced frame (the `Tick`, `anim_t`, `dt`, the wait in ms) or no frame (a dropped sample
    after a demotion, or a spurious wake), **always with the wait in ms**, because
    `MotionStats::note_first_wait` takes the first wait even when no frame comes of it. A clock
    error on the last kind stays an error.
  - The per-frame call takes the loop's wake as a callback (`on_wait: impl FnOnce()`) and calls
    it exactly where `wait_clock` calls `shared.wake()` today: right after `source.wait()`
    returns, on success **and on error**, before the wait in ms is read; a failed clock open
    (`source()?`) does not call it. The thread tests count wakes exactly, so this order is
    the contract. The pacer takes no `LoopShared`.
  - `set_display(hz, order)`: what `relayout.rs` does to the pacing fields.
  - `kind()`, `hz()`, `period()` for the report and the stats, and `now()` (raw seconds since
    the origin): the pacer owns `now`, and `material.rs` reads the time through it.
- **Reset table, copied exactly** (a tidier reset changes the motion):

  | Entry | clock index and health | `prev_raw` | timeline | stamper |
  |---|---|---|---|---|
  | `restart` | back to the first kind, fresh health | cleared | reset | reset |
  | demotion inside the per-frame call | next kind, fresh health | cleared | reset | kept (animation time runs on) |
  | `set_display` | new order from its first kind, fresh health | kept | new for `hz` | kept |
- Known quirk, kept: `animate` reads `kind()` for the report after a relayout, so a relayout
  with a new order names that order's first kind; `aim` names `order[0]` before any clock
  opened. Both stay as they are (no change to a motion line); the per-frame result does not
  carry a kind. A fix is a separate change.
- `Engine` replaces its pacing fields with one `pacer` field. `animate` and `ambient` keep
  their order of work (wait, then relayout, then mailbox, then springs and paint). `wait_ms`
  stays an `Engine` field with today's meaning (the wait of the frame it paced, 0 for a repaint
  without a wait).
- `LoopParts` keeps its fields; `run_loop` builds the pacer from them. The OSD, the sheet and
  every public type other than the new one are untouched.
- Docs on the type say what desktop-shell needs to write a loop on it (the OSD loop as the
  example shape, the dropped-sample rule, `restart` before each motion).

## Goals
- One public type that paces frames the way the island does today, usable without
  `IslandMotion`, `Scene`, `PageContent` or the `Paint` trait.
- Plith's island motion unchanged: same frames, same hitches, same log lines.

## Non-goals
- No change to the OSD loop or the sheet (the OSD's timeout-as-tick and single dcomp clock
  stay). Moving the OSD onto the pacer is a later choice with its own console run.
- No GPU recovery part: `GpuHealth` in `plith-core` is already the shared decision; the
  recovery call is the surface's own.
- No crate moves (that is stage 2), no new crate, no rename.

## Anti-goals
- Any change to what a motion line reports on this PC, or a new hitch.
- A pacer API shaped around the island (a scene, pages, a mailbox).

## Constraints
- File limits: 500 source, 80 per function; `engine.rs` is 368 lines and must not grow.
- Every existing `plith-render` thread test passes **unchanged** (`thread/tests*`, the fake
  clock harness); they are the no-behaviour-change guard. New unit tests cover the pacer alone:
  demotion and the dropped sample, the last clock never demoted, restart, `set_display`, the
  wait reported on a dropped sample.
- `cargo fmt`, `cargo clippy --workspace -- -D warnings`, tests, `structure-check.mjs` and the
  deps check before merge (all CI steps, locally).
- Builds and tests through `heavy-run.mjs`.

## Verification (ADR 0034 stage 1 gates)
- A console motion run, Warp minimized, at 240 Hz: the `demo` and the `gate` demo, and an OSD
  show (the OSD shares no code with this change, but the gate is in the ADR). The bar: 240 fps,
  0 to 1 hitches, compared with a run of the current `main` in the same session.
- The setup window started on this PC (it does not use the changed code; started as the ADR
  asks).
- Ships in a patch release after Berke ran it; then message desktop-shell with the commit.

## Left to the builder
- The names of the per-frame call and its result type, and whether the dropped and spurious
  cases are one variant or two.
- Whether `Clocks` stays a separate private type inside `pacer/` or folds into `FramePacer`.
- Where the pacer's unit tests' fake clock comes from (reuse the thread harness's or a small
  one of its own).
