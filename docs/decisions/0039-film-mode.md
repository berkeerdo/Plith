# 0039 Film mode: a pause pill with the time left, and a slim seal

Date: 2026-12-16. Status: accepted (Berke, on the plan's proposals); the pause pill is replaced by
ADR 0040 (a pause brief), the slim seal by ADR 0041 (one volume look), the 400 ms settle by
ADR 0042 (700 ms). Spec `specs/2026-11-29-island-in-context-design.md`, plan `plans/active/film-mode.md`.

**Context:** over any fullscreen window that is no game the island went away and a volume change
showed the full seal. Over a film that is right while it plays, but a pause is the moment people
look for the time left, and a 300 x 40 seal with a device name is a lot over a picture.

**Decision:**
- A film is a fullscreen window whose own media session was **seen playing** there. Paused from
  the start, a presentation and unsure all stay "other fullscreen". A game always wins.
- The session is tied to the window by the packaged id, else by the process name, the same
  matching the app output routing uses. Plith watches every media session for this, since the
  current one is often another app's (a music player, a game launcher). It reads only the source,
  playing or not, and the timeline; never titles or pictures.
- A pause counts after 400 ms, so a seek or a buffer shows nothing. The film is remembered across
  Alt+Tab by its process, until no session of that process is left.
- While paused the pill shows over the film with the time left in place of the look. Without a
  timeline, or at the very end, the look stays. A brief replaces the line and the line returns.
  The Hidden look shows no pause pill.
- The pill fades in over 180 ms and out over 160 ms; nothing else fades. The compositor runs it on
  the window's opacity, so it draws no frames and writes no `motion` line. A change in the middle
  turns around from the opacity on screen.
- An island opened from the pause pill is a summoned one: it stays open when the film plays on.
- Over a film, playing or paused, a level that goes to the seal uses a slim form: 200 x 22, no
  device name. The band window keeps its size. A seal on screen keeps its form.
- The OSD protocol is version 4 (`slim` on `Level`). As in ADR 0026, an older helper refuses the
  new client, so the helper is installed again with the release.

**Rejected:**
- Detecting a film from the window title or the site: wrong too often, and it reads what the user
  watches.
- A `Film` situation in the island state other programs read (ADR 0033): the layout stays 1, a
  film is reported as fullscreen.

**Consequences:**
- A player without a media session, and a browser with its media keys switched off, get no film
  mode; the behaviour there is the old one. Firefox is expected among them: it names its session
  by a hash that matches no process (not tried).
- A browser has one process name for all its windows: a fullscreen page of the same browser whose
  tab plays in another window counts as a film.
