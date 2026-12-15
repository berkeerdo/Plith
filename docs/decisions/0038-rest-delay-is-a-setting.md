# 0038 The rest before the pill takes clicks is a setting

Date: 2026-12-15. Status: accepted (Berke, on the spec's proposals); amends 0032. Spec
`specs/2026-12-15-rest-delay-setting-design.md`, plan `plans/active/rest-delay.md`.

**Context:** ADR 0032 lets clicks on the collapsed pill reach the window below until the pointer
has rested on the pill for 200 ms, and it rejected a setting for that time ("if 200 ms feels
slow, the answer is the constant"). Berke asked for it as a setting on 2026-12-15: one wait does
not suit every hand, and the collapse delay already shows the pattern.

**Decision:**
- Settings, General section: a Tıklama row right above Kapanma, steps 100, 200, 400 and 700 ms,
  default 200 ms (the 0032 behaviour). The file key is `display.rest_ms`; a missing key reads
  200, an off-list number snaps to the nearest step (a tie goes up).
- No 0 ms step. It would switch the pass-through off in practice, the protection 0032 built on
  Berke's request; 100 ms already feels close to instant.
- `plith_core::gate::Gate` holds its rest time; the app sets it from the live setting before
  every pointer reading, so a change applies to a rest already in progress. `REST_MS` (200)
  stays only as the gate's starting value.
- The gate's `ready (rest)` log line carries ` after N ms` (from the moment the pointer stopped
  within 4 DIP, not its arrival), so rest start to ready can be read per
  step from a run by hand (no script moves the mouse on this PC).
- The demo has a `restdelay <ms>` step, the twin of `delay` for the collapse; never saved.

**Rejected:**
- A free number or a slider: the settings window has no slider, and nothing else in it is
  free-form.
- Named presets (Hızlı, Normal, Sakin): they hide the number the ADR and the measurements use.

**Consequences:**
- 0032's consequences that name 200 ms now mean the chosen rest: a deliberate click inside the
  first `rest` milliseconds is lost to the window below, and a brief that grows under a still
  pointer turns ready after the chosen rest.
- At 100 ms more stray clicks on the pill open the island; at 700 ms more deliberate clicks
  pass through. Ctrl still opens at once at every step.
- The General page holds eight rows; the fit test checks it ends inside the 560 px window in all
  eight languages.
