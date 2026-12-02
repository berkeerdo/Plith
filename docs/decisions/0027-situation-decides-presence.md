# 0027 The situation decides the island's presence

Date: 2026-12-01. Status: accepted. Spec: `specs/2026-11-29-island-in-context-design.md`.

**Context:** The island suppressed itself while a fullscreen window was in front, but suppression
did not hide the window: it stayed on screen over games and videos. The decision of "what is the
user doing" was spread over the Windows code and could not be tested.

**Decision:**
- `plith-core` owns the decision as pure logic: `classify(&Signals) -> Situation` with
  `Situation` being `Desktop`, `Game { exe, exclusive }` or `OtherFullscreen`. The Windows side only
  measures the signals (fullscreen, `SHQueryUserNotificationState`, process image name, monitor,
  built-in game rules) and the user's game list (`games=a.exe|b.exe` in the settings file,
  lower case, sorted).
- A failed notification query never makes a game; with no exe or on another monitor the answer is
  the desktop unless something covers the screen.
- The app owns `Suppression.away`, the flag that says the island is not shown, and derives it from
  `Situation` and the presence rules; any fullscreen situation hides the window itself, not only
  its content.
- This narrows nothing in ADR 0004 yet; the OSD over exclusive fullscreen is unchanged.

**Consequences:** The rules are unit tested without a window. The signals and the hide itself
arrive in later tasks; until then `classify` has no caller.
