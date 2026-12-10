# Gate spike, tried on the PC (2026-12-09)

Branch `feature/click-pass-through`, release build of `fd8f082c` with `PLITH_GATE_SPIKE=1`,
Windows build 26300. Console session (`query session`: console Active; log `remote false`),
240 Hz. Warp was not minimized, so the motion lines of this run are not a measurement. No script
moved the pointer: Berke used the island by hand for about seven minutes, 03:31 to 03:38.

The spike kept the collapsed window click-through, sampled the pointer on a shell timer and took
input after 300 ms inside the drawn shape. It had no ready cue, and Ctrl did not open the gate.

## What the log says

| Unknown | Result |
|---|---|
| Cost of one style flip | 42 flips: median 0.82 ms, p95 1.59 ms, worst 1.66 ms |
| Arrival to ready | 18 rests: 300 to 323 ms |
| Timer period | 15 ms asked, 30 ms given (median 30, p95 31, worst 46, 2568 ticks) |
| Left button, another program in front | `GetAsyncKeyState` and `GetKeyState` agreed on every press |
| Ctrl, another program in front | both calls agreed on every press |
| Move-size | `GUI_INMOVESIZE` read true on 24 samples; the window stayed click-through |

The flip is over the 1 ms bar at p95. It runs on the UI thread, not the render thread.

## Berke's word

"ben anlamadım garip baya şuan hoşuma gitmedi bişeyler kolay açılmıyor gibi". The island did
not open on a plain click, and nothing showed when it would. He named no flicker.

Decided with him the same night: build the real thing with the ready cue and judge that. The
rest drops from 300 ms to 200 ms (`REST_MS`), Ctrl opens at once as designed. If he still
dislikes it, the branch is dropped.

## Not measured

- Flicker and hitches from the flip: nobody looked for them, and Warp was up. The console run
  of the `gate` demo measures it.
- A file drag onto the island, moving and held still. The design's stop rule hangs on this.
  Checked by hand first thing when the real gate runs.
- A text selection dragged across the island.
- `Enter` and `Leave` after a flip back.

## For the sampler

- `GetAsyncKeyState` for the left button and Ctrl.
- A 15 ms timer ticks every second system tick here. Ask for 10 ms and log the real gap.
