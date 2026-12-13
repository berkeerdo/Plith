# Frame pacer, measured on the PC (2026-12-11)

Branch `feature/frame-pacer` (kit stage 1, ADR 0035), release build of `a345ab32`, against
`main` at `6d411227` (the branch base), both built the same hour. Windows build 26300.

## Gates

Every CI step ran locally on the branch: fmt, clippy `--workspace --all-targets -D warnings`,
the workspace suite, `cargo doc -p plith-render` (no warnings), the structure check
(0 violations) and the deps check. The thread tests were not edited by the refactor and pass
(90 lib tests in `plith-render`).

## Console run (11:27, both builds back to back)

Session `console`, log `remote false`, 240 Hz, Warp minimized by script, the installed Plith
stopped for the run. `plith.exe --fixture banana --demo <basic|gate> --exit-after-demo`; all
four runs exited with code 0 and no panic line. Every motion drew on the `dcomp` clock.

| Build | Demo | Motions | At 240.0 fps, 0 hitches | Other |
|---|---|---|---|---|
| main | basic | 15 | 14 | first `expand`: 238.3 fps, 1 hitch, worst gap 8.3 ms |
| main | gate | 11 | 11 | |
| branch | basic | 15 | 15 | |
| branch | gate | 11 | 11 | |

Frame counts match motion for motion between the builds (expand 143/144 vs 144, page 101,
collapse 168, gate motions 91, 117, 134, 133, 92, 130, 159). Present p99 stays at or under
0.22 ms on the branch outside the first `ready in` (0.54 ms; main 0.59 ms). Retargets match
(1 on the turned-around `ready in`, the gate `expand` and `collapse`). The branch is at the bar
on all 26 motions and no worse than `main` in the same session.

## Setup window

`plith-setup.exe` from the branch release build opened its window (`Plith Setup`) and closed
with exit code 0.

## The volume key, not pressed

The branch build ran twice for 5 minutes (11:30, 11:43) waiting for a volume key; none came, so
the log has no volume brief. The OSD helper connected (`osd: link connected`) and flyout
suppression came on both times. Closed without it: the motion a volume key starts is the
`brief in` and `brief out` the gate demo already measured on the branch (240.0 fps, 0 hitches
each), and the branch does not touch the path from a volume event to that brief. The next
release run presses it as usual.

Side note, older than this branch: after a run killed the notch, the installed Plith's new OSD
helper logged `already served, exiting` every 4 s for about 20 s, until the old helper dropped
the dead client (`IDLE_TIMEOUT`) and the link came back. Same lines on 2026-11-17 and
2026-12-06.
