# Rest delay console checks (2026-12-15, 21:05 to 23:05)

Release build of `b8d5ff53` (`feature/rest-delay`), session `console` (Berke at the PC), log
`remote false`, 692 x 461 px, scale 1, **240 Hz**. Warp was not running. The installed 0.4.9 was
closed with `WM_CLOSE` first. The demos ran inside the heavy-run lock, so no other heavy job that
uses the lock started beside them.

## Motion at the bar

`plith.exe --fixture banana --demo "restdelay <ms>; <gate script>" --exit-after-demo`, one run per
step (100, 200, 400, 700 ms), every exit 0, no panic or error line.

| Run | Clock | Motions | At 240.0 fps, 0 hitches | Worst gap |
|---|---|---|---|---|
| 21:05, four steps | `timer` | 44 | 44 | 4.2 ms |
| 23:03, four steps | `dcomp` | 44 | 44 | 4.2 ms |

Frame counts (dcomp): ready in 91 / 135 (134 once at 700 ms; turned around, 1 retarget), ready
out 117, brief in 133, brief out 92, expand 130, collapse 159. They match the 0.4.9 gate run.

The first round ran on the fallback `timer` clock, which shows the frames were made in time but
not that they line up with the vblank, so it was repeated. Why `dcomp` was not in use at 21:05 was
not investigated. The branch changes no clock code, and the log shows `timer` motions earlier the
same day (10:30 to 10:59, 18:11). It was back on `dcomp` by 22:47.

In every demo the gate line names the chosen step (`ready (rest) after 100 / 200 / 400 / 700 ms`).
The demo's `rest on` is synthetic: this shows the gate reads the step, not how long a real rest
takes.

## By hand

**Partly done** (the merge did not wait for it, Berke 2026-12-15; 0.4.10 shipped before it).

| Step | Build, session | Real rests (`ready (rest) after N ms`) | Over the step |
|---|---|---|---|
| 200 | `b8d5ff53`, console, 2026-12-15 | 201 (22:50:51); installed builds 2026-12-25 to 28: 200 to 206, one 215 | 0 to 15 ms |
| 100 | installed 0.4.10, console (`remote=false` from 2026-12-28 20:31) | 107, 109, 107, 109 (2026-12-29 02:14 to 03:50) | 7 to 9 ms |

The 100 step was picked in the settings row over RDP on 2026-12-28 18:19 (one rest there: 109 ms)
and `settings.ini` kept `display.rest_ms=100` through the night, so the row saves. Still owed: real
rests at 400 and 700, and pick 700, close settings, reopen it, the row still shows 700.

### Closed without 400 and 700 by hand, 2026-12-29

Berke was away and on RDP from a Mac, which does not give clean pointer rests. The installed
0.4.10 ran once with the demo `restdelay 400; rest on; ...; restdelay 700; rest on` (session
RDP): the log gave `ready (rest) after 400 ms` (14:10:50) and `after 700 ms` (14:10:53). That is
the logic half only: the demo feeds its second reading exactly `rest_ms` later, so no real time
is measured. A demo run attaches no settings saver (`app.rs` `attach_settings_side`), so
`settings.ini` stayed at `display.rest_ms=100` by design; the save is shown by the 100 step
above. Why the step closed (Berke's call): the excess over the step is the sampling gap (7 to 15
ms at 100 and 200) and does not depend on the step. Real rests at 400 and 700 and the reopen
showing 700 moved to the console list in STATUS.

## Film pause settle, 700 ms (ADR 0042), 2026-12-28 17:38

Release build of `bd8c3983` (built 14:06, running since), session RDP, so the motions ran on the
`timer` clock at 32 Hz: this is the logic half, not a motion measurement. Driven without the
pointer: Dia opened a YouTube film, F11 made it fullscreen, a Windows PowerShell script drove its
media session through SMTC (`TryChangePlaybackPositionAsync`, `TryPauseAsync`, `TryPlayAsync`).

| Step (script time) | Plith log |
|---|---|
| F11 on, 56.821 | 56.907 `situation: other ... fullscreen=true`, `film: playing` |
| 5 seeks of +10 s, 02.930 to 14.959 | nothing: no `film: paused`, no brief |
| pause, 17.976 | 18.717 `film: paused left=521` (741 ms later), `motion brief in` |
| play, 22.987 | 23.004 `film: playing` |
| pause, 27.000 | 27.724 `film: paused left=517` (724 ms later), `motion brief in` |
| F11 off, 30.818 | 30.853 `situation: desktop`, `film: ended` |

A pause counts 700 ms plus 24 to 41 ms of report time after the call. Not shown: whether an SMTC
seek makes Dia report the short pauses its own seek bar and buffering did (410 to 500 ms); short
pauses are not logged, so "nothing flashed" is proven for these seeks only. The brief was not
seen by eye.
