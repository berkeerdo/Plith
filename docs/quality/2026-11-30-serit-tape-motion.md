# Şerit bottom tape on the console

Measured 2026-11-30 23:39 to 23:50, console session (`query session` showed `>console`, log line
`remote false`), 240 Hz, scale 1, latency 2, tune brisk, release build of `b067479`
(`feature/serit-edge`), `--fixture banana`. Script as on 2026-11-29: `page 0; expand; wait 1200;
collapse; wait 1000; page 1; ...; page 4; ...; repeat 9` (54 motions), `--exit-after-demo`.

## Run 1, outside the machine lock (not used for the verdict)
Şerit: 33 of 54 motions in the bar; 21 with 2 to 7 hitches, worst gap 37.5 ms, draw p99 up to
22.55 ms while present p99 stayed under 0.7 ms. The spikes came and went mid run (the first four
motions were clean), which is CPU contention on paint, not the strip: another session's test
runs were taking the heavy-run lock on this PC at the time and this demo did not hold it.

## Run 2, inside the heavy-run lock, control first
| Theme | Motions | In the bar (0 to 1 hitches) | Over | Worst gap | Draw p99 max |
|---|---|---|---|---|---|
| gece (control) | 54 | 53 | one with 3 | 8.3 ms | 5.58 ms |
| serit (tape) | 54 | 54 | none | 8.3 ms | 1.27 ms |

Şerit's draw p99 max is 1.27 ms against 1.19 ms on 2026-11-29 without the tape: the strip adds no
measurable paint cost. Both runs exit 0.

## Checks on the branch
`cargo test --workspace` 1993 passed, 0 failed (heavy-run); clippy all targets `-D warnings`
exit 0; fmt clean; `structure-check` 839 files, 0 violations. Offscreen renders reviewed at 1x
and 2x (open pages, strip frames, the settings card).

## Not measured
- Berke's own look at the live tape (renders only, he approved those: "okey olmuş").
- A demo run inside the lock is the method from now on: run 1 shows an unlocked demo can lose
  to a parallel suite.
