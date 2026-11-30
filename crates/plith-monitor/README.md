# plith-monitor

Monitors for the island (`plith.exe`) and the OSD (`plith-osd.exe`). Both exes resolve a stored
monitor through this crate, so they always agree (ADR 0026).

| Item | What it does |
|---|---|
| `MonitorInfo` | Handle, rectangle and work area top in physical pixels, DPI scale, refresh rate. |
| `primary_monitor()`, `monitor_info(hmon)` | One monitor; a failed query gives the screen metrics, 96 DPI and 60 Hz. |
| `list() -> Vec<Listed>` | The active display paths (`QueryDisplayConfig`, `QDC_ONLY_ACTIVE_PATHS`): device path, friendly name, primary flag and the GDI source name. One entry per source, so a cloned pair lists once. Empty in a session without paths. |
| `monitor_for(path) -> (MonitorInfo, Resolved)` | The monitor for a stored device path (empty for the primary). A gone monitor, a remote session and any failed query give the primary with `Resolved::Gone` or `Primary`. |
| `is_remote_session()` | True over RDP, where Windows turns animation off. |

A monitor is known by `DISPLAYCONFIG_TARGET_DEVICE_NAME.monitorDevicePath`, which survives a
reconnect and a reboot; the `\\.\DISPLAYn` name does not and is only used to find the
`HMONITOR` at the moment of a resolve.

`cargo run -p plith-monitor --example list_monitors` prints the list and what each entry and a
gone path resolve to.
