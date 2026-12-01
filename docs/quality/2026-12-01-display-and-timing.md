# Display and timing, measured on the console (2026-12-01)

Branch `feature/display-timing`, this PC: one monitor (PG27AQDM, 2560x1440, 240 Hz, primary).
Session: `query session` showed `>console`; every `start:` line says `remote false`, 240 Hz.
Builds and runs started under one hidden console, so no window took the foreground.

## Collapse delay (Kapanma)

Release `plith.exe`, demo `delay N; expand; wait 800; leave; wait N+1500`, fixture banana, no
pointer moves. The time is the `collapse: after .. ms` log line (from `leave` to the collapse).

| Setting | Measured | Collapse motion |
|---|---|---|
| 0.4 s | 413 ms | 168 frames, 240.0 fps, 0 hitches, worst gap 4.2 ms |
| 1 s | 1006 ms | 240.0 fps, 0 hitches, worst gap 4.2 ms |
| 2 s | 2007 ms | 240.0 fps, 0 hitches, worst gap 4.2 ms |
| 5 s | 5007 ms | 240.0 fps, 0 hitches, worst gap 4.2 ms |

The 6 to 13 ms over the setting is the timer tick that notices the delay ran out.

## OSD hold (Ekranda kalma)

Installed from `release\Plith-Setup-0.4.0.exe` built on the branch (plith.exe `CB814B90...`,
plith-osd.exe `DE146059...`, both matching the installed copies). For each hold: Plith closed
with `WM_CLOSE`, `display.osd_hold_ms` set in `settings.ini`, Plith started, volume key up then
down (net zero). The helper log shows `osd prefs: display primary, hold N` and
`osd hide after N ms` after every start, in the UIAccess band (`inband band=2 uiaccess=true`).

Measured from the last `osd msg: level` to the start of the hide (the `motion osd-hide` line is
written when the 425 ms fade ends):

| Setting | Measured | Show and hide motion |
|---|---|---|
| 1.5 s | 1506 ms | 240.0 fps, 0 hitches, worst gap 4.3 ms |
| 3 s | 3004 ms | 240.0 fps, 0 hitches, worst gap 4.4 ms |
| 5 s | 5006 ms | 240.0 fps, 0 hitches, worst gap 4.2 ms |

The hold was put back to 1500 ms afterwards.

## Not measured

- A second monitor: the island and the OSD on it, unplug and replug, a move without a hitch.
  This PC has one monitor; owed until one is connected.
- The monitor list over RDP (the resolve falls back to the primary there by code and test).
