# One volume look: console record

Date: 2026-12-27. Branch `feature/film-mode`. Plan `plans/active/one-volume-look.md`, ADR 0041.

## Setup
- v5 helper built and signed, SHA-256 `5FE4B23B2EE6FB54F6CD4568E6DB26C0EF586534B333454CF303848C2B7DC487`,
  installed under sudo on Berke's yes (2026-12-26, admin-only ACL, exit 0).
- Release `plith.exe` built in the heavy queue and started 2026-12-26 18:03:23. Log:
  `osd prefs: display primary, hold 1500, floor #0B0B0A, punch false`, then `osd: link connected`.
- Session: `query session` shows `console`, Active.

## Berke's check
Berke used volume up, down and mute on the desktop, over a film and in a game, and said on
2026-12-27: "evet düzgün çalışıyor her şey temiz onaylıyorum" (it works, everything is clean,
approved). He did not list each case separately.

## Motion (from the logs)
| When | Motion | fps at 240 Hz | Hitches | Worst gap |
|---|---|---|---|---|
| 12-26 23:43:14 | helper osd-show | 240.0 | 0 | 4.2 ms |
| 12-26 23:43:16 | helper osd-hide | 240.0 | 0 | 4.2 ms |
| 12-27 02:44 to 02:49 | helper show and hide, 4 runs | 186.5 to 207.5 | 12 to 16 | 8.4 to 16.7 ms |
| 12-27 04:33 to 04:34 | island brief in and out, 4 runs | 240.0 | 0 | |

The 02:44 to 02:49 runs miss the bar. Lead, not proven: a game (`tlou-ii.exe`) started between
02:38 and 02:49, two heavy queue jobs started at 02:42, and another session unpacked packages
about 02:49. The quiet runs before and after meet it. Re-measure in a quiet console if the
helper ever feels slow.
