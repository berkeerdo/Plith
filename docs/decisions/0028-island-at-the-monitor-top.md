# 0028 The island sits at the monitor top, over top bars

Date: 2026-12-02. Status: accepted.

**Context:** The island was placed at the top of the monitor's work area. With Muelle (a 28 px menu
bar registered as a top appbar) the work area starts at y=28, so the island sat under the bar and
flicking the pointer to the top edge hit the bar, not the island.

**Decision:**
- The surface is placed at the monitor's top edge (`rcMonitor.top`), whatever appbars reserve, like
  a Mac notch inside the menu bar. `SurfaceLayout::new` takes no work area and `MonitorInfo` no
  longer carries `work_top_px`.
- The window is topmost and raised on every foreground change (the topmost fight in
  `plith-core::topmost`), so it draws over the centre of a top bar. The OSD already used the
  monitor top and is unchanged.
- Normal windows (settings, setup) keep the work area.

**Consequences:** With a Windows taskbar moved to the top, the island covers the bar's centre. This
is accepted. A work-area change no longer moves the island. A top appbar that raises itself without
a foreground change can cover the island until the next foreground event; no polling is added for
that.
