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

## Console run of the gate demo (20:51, build b73c9d83)

Session `console`, log `remote false`, 240 Hz, Warp minimized by script. Both looks exited with
code 0. Columns: frames, visible ms, fps, hitches, worst gap ms, present p99 ms.

| Look | Motion | Frames | Visible | fps | Hitches | Worst | Present p99 |
|---|---|---|---|---|---|---|---|
| Pill | ready in | 91 | 129 | 240.0 | 0 | 4.2 | 1.11 |
| Pill | ready out | 117 | 192 | 240.0 | 0 | 4.2 | 0.14 |
| Pill | ready in (60 ms rest, turned around) | 135 | 250 | 240.0 | 0 | 4.2 | 0.12 |
| Pill | brief in | 133 | 304 | 240.0 | 0 | 4.2 | 0.15 |
| Pill | ready in (over the brief) | 91 | 129 | 240.0 | 0 | 4.2 | 0.16 |
| Pill | brief out | 92 | 292 | 240.0 | 0 | 4.2 | 0.15 |
| Pill | ready out | 117 | 192 | 240.0 | 0 | 4.2 | 0.17 |
| Pill | ready in | 91 | 129 | 240.0 | 0 | 4.2 | 0.14 |
| Pill | expand | 130 | 346 | 240.0 | 0 | 4.2 | 0.17 |
| Pill | collapse | 159 | 346 | 240.0 | 0 | 4.2 | 0.16 |
| Pill | ready out | 115 | 192 | 233.9 | 3 | 8.3 | 4.18 |
| Hidden | ready in | 75 | 150 | 240.0 | 0 | 4.2 | 0.71 |
| Hidden | ready out | 75 | 142 | 240.0 | 0 | 4.2 | 0.11 |
| Hidden | ready in (60 ms rest, turned around) | 88 | 192 | 240.0 | 0 | 4.2 | 0.31 |
| Hidden | brief in | 132 | 304 | 238.2 | 1 | 8.3 | 0.18 |
| Hidden | ready in (over the brief) | 91 | 129 | 240.0 | 0 | 4.2 | 0.15 |
| Hidden | brief out | 186 | 446 | 240.0 | 0 | 4.2 | 0.16 |
| Hidden | ready out | 75 | 142 | 240.0 | 0 | 4.2 | 0.26 |
| Hidden | ready in | 75 | 150 | 240.0 | 0 | 4.2 | 0.14 |
| Hidden | expand (logs `resize`) | 130 | 346 | 240.0 | 0 | 4.2 | 0.16 |
| Hidden | collapse (logs `resize`) | 195 | 479 | 240.0 | 0 | 4.2 | 0.15 |
| Hidden | ready out | 75 | 142 | 240.0 | 0 | 4.2 | 0.21 |

21 of 22 motions meet the bar (240 fps, 0 to 1 hitches); the Hidden `brief in` with 1 hitch is
inside it. One misses: the last Pill `ready out` (3 hitches, one present at 4.18 ms p99), the
`ready out` that follows the collapse. It is a single run; the same motion earlier in the run
had 0 hitches, so this reads as a present stall, not the motion. Watch it in the next run.

## Owed

- By hand, not asked yet: a text selection across the pill, the same over a brief and in the
  Hidden look, a click right after a collapse, how the drawn content sits in the ready shape.
