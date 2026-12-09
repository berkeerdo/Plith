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

## Owed

- The console run (240 Hz, Warp minimized) with the table of every `motion` line.
- Berke by hand: a tab under the pill, a title bar drag, rest and click, Ctrl and click, a file
  dragged to the shelf (moving and held still, this one carries the stop rule), a text
  selection across the pill, the same over a brief and in the Hidden look, a click right after
  a collapse, and how the drawn content sits in the larger ready shape.
