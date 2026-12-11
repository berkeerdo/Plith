# 0035 Kit stage 1 shares the frame pacer, not the render loop

Date: 2026-12-11. Status: accepted (Berke); amends 0034 stage 1 and the loop in its stage 2.
Spec `specs/2026-12-11-frame-pacer-design.md`.

**Context:** ADR 0034 stage 1 split the island's render loop into a generic loop and a driver
trait. Reading the loop for the spec: page prewarm, ambient runs, material, relayout and mailbox
takes are woven between the clock waits, so the trait would be the island loop with a hook for
each. Plith already has three loops with three wake models (island mailbox, OSD channel with a
deadline, sheet paint on arrival), and `plith-osd` writes its own short loop on Plith's clock and
GPU parts. A menu bar is closer to the OSD than to the island.

**Decision:**
- Stage 1 lifts the pacing (clock choice and demotion, vblank phase lock, whole-period steps,
  the wait of each frame) into a public `FramePacer` in `plith-render`. The island loop uses it
  and keeps its control flow. No behaviour change; the gates of 0034 stage 1 stand.
- A surface outside the island (desktop-shell's bar) writes its own short loop on the pacer,
  `Gpu`, `CompositionTarget` and `TextSystem`, as the OSD does.
- In 0034 stage 2, `plith-kit-render` carries the pacer where it said "the loop from stage 1".
  Stage 3 is unchanged.

**Rejected:** the generic loop and driver trait (0034 as written), for the reason above; one
loop for island, OSD and sheet, which changes two of them.

**Consequences:**
- desktop-shell writes about one OSD-sized loop instead of a driver; told on 2026-12-11.
- The OSD keeps its own pacing (one dcomp clock, a timeout counts as a tick). Moving it onto the
  pacer is a later choice with its own console run.
