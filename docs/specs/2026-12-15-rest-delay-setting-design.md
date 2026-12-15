# The rest delay as a setting

Date: 2026-12-15. Size: a small change. Status: approved by Berke ("önerin ne ise o şekilde
devam et", 2026-12-15).

## Intent
Click pass-through (ADR 0032) lets clicks on the collapsed pill reach the window below until
the pointer has rested on the pill for 200 ms (`REST_MS`) or Ctrl is held. Berke wants that
wait chosen in Settings, so a user who finds 200 ms slow or too eager can move it. ADR 0032
rejected a setting ("the answer is the constant"); a new ADR replaces that line.

## Goals
- A stepped row in the General section, built like the Kapanma (collapse delay) row.
- Steps 100, 200, 400 and 700 ms; default 200 ms, today's behaviour.
- The gate reads the chosen value; nothing else about the gate changes (Ctrl, drags, the cue).
- Every step measured with the `gate` demo on the console.

## Non-goals and anti-goals
- No 0 ms ("instant") step. It would switch the pass-through protection off in practice, and
  ADR 0032 built that protection on Berke's request; 100 ms already feels close to instant.
- No free number field. A hand-edited file value snaps to the nearest step, as the collapse
  delay does.
- Anti-goal: a row that runs off the bottom of the fixed 560 px General page in any of the
  eight languages.

## Approaches
1. **A `RestDelay` enum beside `CollapseDelay` (chosen).** Same model, key, snapping, change
   and row code as the collapse delay; `Gate` takes the rest time as a value instead of the
   constant. Cheapest, and the window stays consistent.
2. A free millisecond value with a slider: more freedom, but the settings window has no slider
   control and nothing else in it is free-form. Rejected.
3. Presets tied to a named "feel" (Hızlı, Normal, Sakin): reads nicer but hides the number the
   ADR and the measurements speak in. Rejected.

## Design
- `plith-core::settings::display`: `RestDelay { Ms100, Ms200 (default), Ms400, Ms700 }` with
  `ALL`, `ms()`, `nearest()`; `DisplayPrefs.rest`; file key `display.rest_ms` (a missing key is
  200, an off-list number snaps, a tie goes up); `lines()` writes it.
- `SettingChange::Rest(RestDelay)` with its own `Effects` flag (only for saving).
- `plith-core::gate`: `Gate` holds `rest_ms`, set through a setter the app calls before every
  reading, so a change applies at once with no extra plumbing; `REST_MS` (200) stays as the
  default. Tests and the demo's rest stand-in use the live value, not the constant.
- The gate's `ready (rest)` log line gains ` after N ms` (counted from the rest start, not the
  arrival), so rest start to ready can be read per
  step from a by-hand run (no script may move the mouse on this PC).
- Sheet: a row right above Kapanma, labels `seconds_label` (`0,1 SN` to `0,7 SN`). Copy (my
  call, open to Berke's word): Turkish label "Tıklama", sub "İmleç durunca bekleme"; English
  "Click", "Wait once the pointer rests"; the other six written in the plan.
- Fit: a test that every General row ends inside `SHEET_H` in all eight languages. If it does
  not fit, the row moves to the Idle section (the resting island), not a smaller font.
- ADR 0038 replaces ADR 0032's "a setting for the rest time" line; 0032 gets an "amended by
  0038" note.

## Settled in the plan
- The demo grows a `restdelay <ms>` step, the twin of `delay` for the collapse.
- Measurement: the `gate` demo per step proves motion; rest start to ready per step comes from
  Berke resting on the pill by hand, read from the new log suffix.
