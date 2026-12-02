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
  change (measured with Muelle: four reorders in 12 s, no WinEvent). A 100 ms `WM_TIMER` on the UI
  thread, running only while the island is shown (started and killed on the away, lock and
  display-off edges), walks the windows above it. A window is a cover only if it is visible,
  uncloaked, not minimized, overlaps the drawn island, touches the monitor's top edge (as a bar
  does; dropdowns, the snap bar and drag images sit below it), has no owner, is not
  `WS_EX_TRANSPARENT`, is not a menu (`#32768`) or tooltip, and is not our process or
  `plith-osd.exe`. Then the island is raised.
- Brake: more than 8 raises in 10 s stops the guard for 30 s. If the same window still covers
  after the quiet time and the brake fires again, the quiet time doubles (30, 60, 120, 240, then
  300 s). The fight line is logged when the window changes or the level rises, not on capped
  repeats; a different window or no cover at all resets the level. Raises log at most once a
  minute. The decisions are pure in `plith-core::topmost::guard`; the Win32 walk is
  `plith-shell/src/topmost/guard.rs`.
- Normal windows (settings, setup) keep the work area.

**Consequences:** With a Windows taskbar moved to the top, the island covers the bar's centre. This
is accepted. A work-area change no longer moves the island. The guard costs one z-order walk every
100 ms while the island is shown, and nothing while it is hidden or locked (the timer is off) or
backing off (the tick returns at once). A bar that does not touch the top edge is not fought.
