# 0026 Protocol v3 carries the monitor and the hold; a monitor is its device path

Date: 2026-12-01. Status: accepted (Berke approved the display and timing spec and plan,
"önerilerinle devam edelim"). Spec: `specs/2026-11-30-display-and-timing-design.md`.

**Context:** The island and the OSD lived on the primary monitor, and the OSD hold was a
constant in the UIAccess helper. The user now picks the monitor and the hold in the settings
window of `plith.exe`; the helper is a separate process that learns only what the pipe carries
(protocol v2: `Hello`, `Level`, `Hide`, `Bye`, `Ping`).

**Decision:**
- Protocol version 3 adds `Prefs { display, hold_ms }` (kind 6). `display` is the monitor's
  device path, at most 255 bytes; `MAX_MESSAGE` grows from 144 to 272.
- `Prefs` is not a slot message: `OsdLink` keeps the last one and writes it before any queued
  level and after every admitted `Hello`, so a restarted helper gets it back.
- A monitor is known by `DISPLAYCONFIG_TARGET_DEVICE_NAME.monitorDevicePath`, not the
  `\\.\DISPLAYn` name, which renumbers after a reconnect. Each exe resolves the path itself
  through the shared `plith-monitor` crate; the helper never takes a rectangle from the client.
- A chosen monitor that is gone falls back to the primary; the choice is kept.
- A v2 helper refuses a v3 client (fatal version error), which is correct: the setup ships both
  exes together. A dev build after this change needs the setup or `install-osd.ps1` rerun.

**Consequences:** One more message kind to keep in step on both sides; the helper's clock now
follows the refresh rate of the resolved monitor. Following the mouse or one island per monitor
stay out (spec non-goals).
