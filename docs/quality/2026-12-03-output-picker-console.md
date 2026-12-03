# Output picker, measured on the PC (2026-12-03)

Branch `feature/output-picker`, release build of `18f7fa8`, Windows build 26300. Berke did every
click; no script moved the pointer. The first half ran over RDP, the second at the console
(`query session`: console Active; log `relayout: ... remote=false`).

## Over RDP (sound to the Mac, only `Remote Audio` in the session)

| Check | Result |
|---|---|
| Self check at start | Failed on the first run: a route read on Plith's own process got `E_INVALIDARG` (0x80070057), so routing was off on every run. A process without a render session gets that error; Spotify with a session answers. Fixed in `7f9a197` (the check reads processes that have a render session and waits until one exists). After the fix: `10:40:01 service app-route: available (build 26300)` once Spotify played. |
| Review Focus 3, a refused write | Picking `Remote Audio`: `10:49:55 service app-route: writes refused: SetPersistedDefaultAudioEndpoint (HRESULT 0x80070057)`. Spotify's route read `None` afterwards (the old route was written back). The picker showed `ÇIKIŞ DEĞİŞMEDİ`; the route stayed read-only. Repeated at `11:01:01`, same result. |
| Caption place | Berke: the caption sat a blank row too low. Moved to the station row in `18f7fa8`; Berke: "yazının yeri güzel". |

## At the console

Outputs active: NVIDIA High Definition Audio (Windows default), Realtek, Steam Streaming
Speakers. The G733 was not connected, so the plan's G733 and Realtek steps ran on NVIDIA.

| Check | Result |
|---|---|
| Picker opens | Stations `VARSAYILAN`, `STEAM STREAM...`, `NVIDIA HIGH...`, `REALTEK(R) A...`, `DAHA FAZLA` (screenshot). Berke: the names sat on the branch line; they now hang under it (`18f7fa8`). |
| Route to an output | Berke routed Spotify to NVIDIA and heard it; a read of Spotify's process returned `{0.0.0.00000000}.{6a3335b9-...}` (NVIDIA). |
| `VARSAYILAN` | The read returned `None`: the route was cleared. |
| Persistence | With Plith closed the read still returned NVIDIA; after a restart (`12:07:47 available`) too, and the picker showed NVIDIA filled (screenshot). |
| Motion, Warp visible | `--demo basic` A/B: branch 185 to 233 fps, 2 to 31 hitches; installed 0.4.2 181 to 240 fps, 0 to 23. `warp.exe` used 54% of the 3D engine. Not the branch. |
| Motion, Warp minimized | Branch: 14 of 15 motions 240.0 fps 0 hitches, the first expand 238.3 fps 1 hitch (in the bar). Installed 0.4.2: 15 of 15 at 240.0 fps 0 hitches. |

## Owed

- The picker's own open and close (a `resize` motion) was measured only with Warp visible
  (168 to 221 fps, like the control's resizes then); `--demo basic` does not open the picker.
- The G733 unplug of Review Focus (a routed output that is gone: `SEÇİLİ ÇIKIŞ BAĞLI DEĞİL`).
- The Volume mixer view of the route; the route was read through the policy API instead.
- Persistence across a reboot: not run; Windows stores the route, and the closed-Plith read
  shows it does not depend on Plith.
