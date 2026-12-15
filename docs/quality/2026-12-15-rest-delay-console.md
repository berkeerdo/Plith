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

**Open, owed before 0.4.10** (the merge did not wait for it, Berke 2026-12-15). One real rest so far, at the default 200 ms: ready after 201 ms (22:50:51). Still to do:
a few real rests at each step, and the settings row (pick a step, it saves, reopen shows it).
