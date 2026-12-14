# 0033 Plith publishes its island state for a top bar below it

Date: 2026-12-11. Status: accepted; built 2026-12-14 (branch feature/island-publisher); details pinned by 0037. Asked for by desktop-shell (its ADR 0002 and
0004), whose menu bar leaves a gap for the island and sits directly below it in z-order.

**Context:** A top bar that opens a gap for the island needs the island's collapsed size, where
it is, and when it is gone. Plith's only IPC is the OSD pipe (`plith-ipc`), where the OSD helper
is the server and a new message kind bumps `PROTOCOL_VERSION` and breaks installed pairs (ADR
0026). The island is one window (`Plith.Notch`) on one monitor at `rcMonitor.top` (ADR 0028), and
the render thread reports every painted frame through `RenderSinks::on_shape`, posted to the UI
thread (up to 240 a second during a motion).

**Decision:**
- A per-user named file mapping plus a named auto-reset event, apart from the OSD pipe and its
  version: `Local\Plith.Island.<sid>` and `Local\Plith.Island.<sid>.Changed`, with the pipe's
  per-user DACL. `Local\` already scopes them to the session. Plith creates both; if the mapping
  already exists and its owner is not this user, Plith does not publish and logs it.
- Content is a fixed `#[repr(C)]` struct with a `layout` version first and a seqlock `seq`
  (odd while writing). Fields: `pid`, process creation time, the island `hwnd`, its `HMONITOR`
  and monitor rect, the **rest** rect of the collapsed shape in physical pixels (the drawn pill,
  not the larger surface window), a `phase` (`Collapsed`, `Brief`, `Expanded`, `Hidden`), and a
  `situation` (`Normal`, `Game`, `GameExclusive`, `Away` for lock, display off and RDP away).
- Plith writes on the UI thread when a field changes, and only for **settled** states and phase
  edges, never per painted frame: a bar that does not reflow on expand (desktop-shell 0002) has
  no use for 240 updates a second, and each signal wakes the reader.
- The struct and its writer rules live in `plith-core` (pure, unit tested, so desktop-shell
  reads it with the same type through its pinned git rev); the Win32 mapping lives in
  `plith-shell`.
- Liveness without a heartbeat: the reader opens the `pid` with `SYNCHRONIZE`, checks the
  creation time, and waits on the process handle next to the event. A heartbeat would wake
  Plith on a timer for nothing; it already wakes about 3 times a second in the background
  (Open risks).
- Plith writes `Away` before it exits normally and the struct zeroes `hwnd`; a crash is seen
  through the process handle.

**Rejected:**
- A new kind on the OSD pipe: version bump, and the OSD helper would become a broker for a
  third process.
- A window message broadcast or `WM_COPYDATA`: Plith would have to know the bar's window, and a
  bar that starts after Plith has no state to read.
- One `hwnd` per monitor (desktop-shell 0004 asks for it): Plith has one island. If islands on
  several monitors ever come, `layout` goes up.

**Consequences:**
- The bar finds the island by `FindWindow("Plith.Notch")` until this ships, as desktop-shell
  0004 says. The class name is now a contract; renaming it needs a note to desktop-shell.
- A bar placed below the island is never a cover for the ADR 0028 guard, which walks only the
  windows above it. A bar above the island is fought; that needs a new ADR on both sides.
- Plith reads nothing back. The bar's own state is not Plith's concern.
