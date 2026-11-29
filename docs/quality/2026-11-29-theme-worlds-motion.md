# Theme worlds motion on the console (plan 3 Task B8)

Measured 2026-11-29 12:00 to 12:10, console session (`tscon` from RDP; `query session` showed
`>console`, log line `remote false`), 240 Hz, release build of `a1621ad` (main after the part B
merge), latency 2, tune brisk, scale 1, `--fixture banana`.

## Demo runs (audio, media, welcome expand and collapse in turn)
Script `page 0; expand; wait 1200; collapse; wait 1000; page 1; ...; page 4; ...; repeat 9`
(Gece: `repeat 10`). Every run ended with exit 4 from the 75 s demo watchdog after its last
motion; no motion was cut short.

| Theme | Expand at 240.0 | Collapse at 240.0 | Hitches | Worst gap | Draw p99 max | Present p99 max |
|---|---|---|---|---|---|---|
| gece (control) | 30 of 30 | 30 of 30 | none | 4.2 ms | 0.78 ms | 0.42 ms |
| firn | 24 of 27 | 27 of 27 | 3 expands: 1 each | 8.3 ms | 0.63 ms | 3.63 ms |
| kablo | 27 of 27 | 26 of 27 | 1 collapse: 1 | 8.3 ms | 0.63 ms | 3.01 ms |
| serit run 1 | 25 of 27 | 24 of 27 | 2 expands: 1, 1; 3 collapses: 2, 1, 1 | 8.3 ms | 1.19 ms | 6.46 ms |
| serit run 2 | 27 of 27 | 25 of 27 | 2 collapses: 1, 1 | 8.3 ms | 1.12 ms | 2.59 ms |

- The bar is 0 to 1 hitches per motion. One Şerit collapse in run 1 had 2; its draw p99 stayed
  near 1.2 ms and its present p99 was 6.46 ms, a present stall, not paint cost. It did not come
  back in run 2 (54 motions), so Step 4's cut order (shorter overlay span, no overlays, plain
  fade) was not used.
- Şerit draws about twice Gece's cost (draw p99 up to 1.19 ms against 0.78 ms): the punched
  levels and the double floor. Well inside the 4.17 ms frame.
- Kablo's collapsed pill skips its clip layer at reveal 0 (fix `40e70e5`); no collapsed-pill
  frame time was measured with a scrolling title (see below).

## Idle (`--idle-check 60 --theme <id> --fixture banana`)
| Theme | Render wake-ups (allowed 2) | Process CPU | Exit |
|---|---|---|---|
| firn | 1 | 203.1 ms | 0 |
| kablo | 1 | 93.8 ms | 0 |
| serit | 1 | 93.8 ms | 0 |

## Normal run (`--theme kablo`, real services, 12:10 to 13:23)
Five motions from Berke's pointer (3 page, 1 expand, 1 collapse): all 240.0 fps, 0 hitches,
worst gap 4.2 ms, draw p99 at most 0.78 ms. No error or warn line.

## Not done (Berke chose to move on: "önerilerinle devam edelim lütfen")
- The live switch between two worlds while open (Step 2) has no log evidence.
- Kablo's collapsed pill with a scrolling title was not timed.
- Firn reopened mid-collapse (band 1 can reach the audio footer by up to 6 DIP for under 180 ms,
  final review triage) was not looked at.
- Berke gave no word on how each opening reads, so no constant was tuned (Step 4).
