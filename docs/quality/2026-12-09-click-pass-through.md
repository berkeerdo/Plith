# Click pass-through, measured on the PC (2026-12-09)

Branch `feature/click-pass-through`, release build of `a9c070de`, Windows build 26300.

## Gates

Every CI step ran locally on `a9c070de`: fmt, clippy `--all-targets -D warnings`, the workspace
suite, the structure check (0 violations), the deps check and its test (9 passed).

## Demo run over RDP (function only, not a motion measurement)

`plith.exe --fixture banana --demo gate --exit-after-demo`, then with `--idle-look hidden`,
04:54. Session `rdp-tcp#0`, log `remote true`, 32 Hz: the frame numbers of this run say nothing
about the bar. Both runs exited with code 0 and no panic line.

What the log shows in both looks:

- `rest on` gives `gate: through -> ready (rest)` and a `ready in` motion; `rest off` gives the
  reverse and `ready out`.
- A rest 60 ms long turns ready and back with one `ready in` motion that is turned around.
- A rest over a brief: the brief keeps `brief in` and `brief out`, the cue is its own
  `ready in` and `ready out`.
- A rest 400 ms before an expand: the gate goes through at the expand, the island opens.
- A rest 100 ms into a collapse: the gate turns ready while the collapse runs.

In the Hidden look the expand and the collapse log as `resize`. That is older than this branch:
`is_pill` is false for the Hidden sliver.

## The sampler never ran in a normal run (found by hand, fixed)

Berke's first try on the branch build (console session, 12:08): "şuan hiç açamıyorum plitihi".
The log had no `gate:` line at all. Cause: `attach_render_and_demo` attached the demo channel on
every run, and `gate_wants` stops the sampler while a demo is attached. The new
`gate: sampling on/off` line showed the sampler starting at launch and stopping 180 ms later,
for good. The demo run above could not see it (`rest` feeds the gate past the sampler) and no
test builds the app with the real composition. Fix: the demo channel is attached only with
`--demo`. Owed: a test that pins it.

## Berke by hand (console, 14:00, build with the fix)

Ctrl and click opened at once (`gate: through -> ready (ctrl)`); a rest opened after 200 ms
(`through -> ready (rest)`, `ready in`). Asked about the file drag to the shelf (moving and held
still), a tab under the pill, a title bar drag and the feel, his answer: "evet dediğin hepsi
oluyor". The stop rule did not fire. The motions of this try, at 240 Hz in the console: all at
240 fps with 0 hitches but one `resize` (237.5 fps, 2 hitches, worst gap 8.3 ms).

## Owed

- The console run of the gate demo (240 Hz, Warp minimized) with the table of every `motion`
  line.
- By hand, not asked yet: a text selection across the pill, the same over a brief and in the
  Hidden look, a click right after a collapse, how the drawn content sits in the ready shape.
