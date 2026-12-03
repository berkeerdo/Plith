# In-app update 0.4.0 to 0.4.2, this PC, 2026-12-03

First measured run of the update path past the check (the reason 0.4.1 was cut). Installed
0.4.0 from `C:\Program Files\Plith`, release `v0.4.2` Latest on GitHub with the signed setup.

| Time | Line (`plith.log`, `setup.log`) |
|---|---|
| 03:03:20.879 | `update: check requested` (Berke, Settings > Güncelleme) |
| 03:03:21.299 | `update: notice shown for 0.4.2` |
| 03:03:22.102 | `update: install requested` |
| 03:03:27.669 | setup: checking the install folder, writing the three `.new` files |
| 03:03:27.771 | setup: closing Plith, stopping everything under Program Files |
| 03:03:27.865 | setup: replacing plith.exe, osd\plith-osd.exe, setup\plith-setup.exe |
| 03:03:28.330 | `start:` of 0.4.2, island at (934,0) (the monitor top, new in 0.4.2) |
| 03:03:30.551 | `osd: link connected` |

From install to the new island: 6.2 s (download included). After: `plith.exe` reports 0.4.2;
`plith.exe` and `osd\plith-osd.exe` Authenticode `Valid`.

Not seen: the automatic notice. The last automatic check ran 2026-12-02 22:29, before 0.4.2
existed, and the next is a day later; the check was started by hand. A running Plith learns of a
new release up to a day late.

## 0.4.2 to 0.4.3, 2026-12-04

Installed 0.4.2, release `v0.4.3` Latest with the signed setup. Berke started the check by hand
(Settings > Güncelleme) and installed.

| Time | Line (`plith.log`, `setup.log`) |
|---|---|
| 00:05:59.372 | `update: check requested` |
| 00:05:59.763 | `update: notice shown for 0.4.3` |
| 00:06:00.200 | `update: install requested` |
| 00:06:05.388 | setup: closing Plith |
| 00:06:05.565 | setup: replacing plith.exe, osd\plith-osd.exe, setup\plith-setup.exe |
| 00:06:06.123 | `start:` of 0.4.3, island at (934,0), 240 Hz, remote false |
| 00:06:08.411 | `osd: link connected` |

From install to the new island: 5.9 s (download included). After: `plith.exe` reports 0.4.3, its
SHA-256 (`7334715D...FB13`) equals the build from `build-setup.ps1`; `plith.exe` and
`osd\plith-osd.exe` Authenticode `Valid`. The automatic notice is still not seen.
