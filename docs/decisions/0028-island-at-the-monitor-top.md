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
- A keep-on-top guard covers bars that re-assert their own topmost state without a foreground
  change (measured with Muelle: four reorders in 12 s, no WinEvent). While the island is shown, a
  250 ms `WM_TIMER` on the UI thread walks the windows above it and raises it when a visible,
  uncloaked one overlaps the drawn island. Menus (`#32768`), tooltips, our own process and
  `plith-osd.exe` are ignored. Brake: more than 8 raises in 10 s stops the guard for 30 s and logs
  the fight once; raises log at most once a minute. The decisions are pure in
  `plith-core::topmost::guard`; the Win32 walk is `plith-shell/src/topmost/guard.rs`.
- Normal windows (settings, setup) keep the work area.

**Consequences:** With a Windows taskbar moved to the top, the island covers the bar's centre. This
is accepted. A work-area change no longer moves the island. The guard costs one z-order
walk every 250 ms while the island is shown, and none while it is hidden, locked or backing off.
