# The island in context: brief changes, clicks, film and game

Date: 2026-11-29. Status: approved by Berke 2026-11-29 ("önerilerinle devam edelim"). Brainstorm; Berke
handed the how to the proposals ("önerilerinle devam edelim").

## Intent
Berke (2026-11-29): the idle island should behave differently when something else owns the
screen, a game or a film or series in fullscreen; not only "a click does not open it" but how it
hides; and the island must not keep him from clicking what lies under it. His own example: a
volume change while idle (and not Hidden) grows the island from its idle look to show the
volume, then it shrinks back to idle. "Think of clever things like this."

The why, as far as he said it: the island should feel like part of the screen that knows what
he is doing, not a window that sits on top of everything the same way at all times.

## Today (measured in code, 2026-11-29)
- Fullscreen: `ABN_FULLSCREENAPP` (`plith-shell/src/suppress.rs`) sets
  `Suppression.fullscreen`, and the island is not shown at all. `SHQueryUserNotificationState`
  (`plith-shell/src/process.rs`) can name `QUNS_RUNNING_D3D_FULL_SCREEN`, `QUNS_BUSY` and
  `QUNS_PRESENTATION_MODE`. Over an exclusive fullscreen game only `plith-osd` draws (ADR 0002,
  0009).
- Volume, brightness and mute: Plith hides the Windows flyout and `plith-osd` draws its seal,
  300 x 40 DIP at the top centre of the primary monitor, a separate window from the island, in
  every situation. The island itself does not react.
- Clicks: the window region is the island's shape plus 3 px (ADR 0004). Outside clicks pass;
  the collapsed pill (`REST` 200 x 32 DIP at the top centre) takes every click on it.
- Idle looks: Karot, Clock, Playing, Seal, Plain, Hidden (`REST_HIDDEN`, a 3 DIP sliver). The
  look is one setting for all situations.

## Goals
1. **Brief changes in the island.** When the island is visible at rest (any look but Hidden, no
   suppression), a volume, mute or brightness change, a track change and an output device
   change grow the pill into a wider "brief" shape that shows the change; about 1.5 s after the
   last change it shrinks back to the idle look. Repeated changes (holding the volume key) keep
   it open and only move the level; they never restart the grow motion. When the island is not
   visible (Hidden look, suppressed, or open on a page), the OSD seal shows as today, and the
   two never show the same change at once.
2. **The island never steals a click.** A click on the collapsed pill opens it only when the
   pointer rested on the pill first (dwell) or when a modifier is held. A pointer that arrives
   and clicks at once (aiming at a tab or a title bar under the pill) gets a pass-through: the
   pill shows it is getting out of the way, and that click and the ones right after it reach the
   window below. While a window is being dragged, the pill never takes input.
3. **Film mode.** Fullscreen with a video playing (the media session reports playing while a
   fullscreen window is in front): the island stays hidden; a volume change shows the OSD seal
   in a slimmer form; when the video is paused the pill comes back quietly (fade, no grow) and
   may show the time left; on play it leaves again.
4. **Game mode.** Fullscreen game (D3D fullscreen, or a fullscreen foreground window that is not
   a video): clicks never open the island; only the OSD shows (volume, and the mute state of
   the microphone or the Voicemeeter strip); an optional hotkey opens the island. A per-game
   choice ("always off in this game") is kept by process name.
5. **Quiet.** After a long time with no event the pill may shrink to a small dot and come back
   to its look at the first event. Lowest priority; may be dropped.

## Non-goals
- Reading or hiding Windows notifications (separate idea in the roadmap).
- Any change to how the open island and its pages behave.
- Changing the OSD's UIAccess model (ADR 0002) or its band window (ADR 0009).

## Anti-goals (a failure even if it works)
- A frame hitch or a missed vblank in a game from anything this adds; the game bar stays
  "only the OSD over exclusive fullscreen".
- The island grabbing a click the user meant for the window below, ever.
- Two indicators for one change (island and seal at once), or a brief shape that flickers when
  the volume key is held.
- Moving the mouse from a script to test any of this (project rule).

## Constraints
- Motion bar: 240 fps at 240 Hz, 0 to 1 hitches per motion, measured on the console only.
- Pure logic (the situation, the brief timer, dwell and pass-through decisions) lives in
  `plith-core` with tests; Windows signals stay in `plith-shell` and `plith-system`.
- The UI thread never draws. Structure limits as the project's CLAUDE.md.
- Every new setting gets the eight languages; Turkish labels upper-case with Turkish rules.

## Approaches
**A. One situation state in core, everything reads it (picked).** A pure `Situation` (desktop,
film, game, locked, display off) computed from the signals Plith already has plus the media
session's playing state and the foreground process; a pure `Presence` decides per situation
what the island and the OSD do (show, brief, hide, seal only, clicks allowed). Brief changes,
pass-through and the modes are three consumers of it. One place to test, one log line per
change. Cost: the suppression flag becomes a richer value and touches its readers.

**B. Each feature on its own.** Brief changes in the feed, pass-through in the shell's hit
code, modes as more suppression flags. Faster to start, but the rules for "who shows a volume
change" end up in three places and contradict each other at the edges (film paused plus volume
key, for example).

**C. Hand the whole top of the screen to the OSD window.** The OSD band window draws briefs and
the pill in fullscreen too. Rejected: it is UIAccess and sits above games; widening its job
widens the elevated surface ADR 0002 keeps small.

Call (mine, since Berke handed over the how): A.

## Order (mine)
1. Brief changes (goal 1): the example Berke gave, and the base for the others.
2. Pass-through clicks (goal 2): the second complaint, independent of fullscreen.
3. Film and game modes (goals 3 and 4) on the situation state.
4. Quiet dot (goal 5) only if Berke still wants it after 1 to 3.
Each part is its own plan and branch; this document covers all four so the rules agree.

## Decided details (proposals Berke accepted wholesale; open to correction)
- Brief hold about 1.5 s after the last change; values are tuned from what Berke sees on the
  console, not fixed here.
- Dwell about 300 ms; modifier Ctrl.
- Film mode shows the time left on pause.
- Game mode per-game choice keyed by process name. Berke 2026-11-29: managed with a hotkey (in
  a game it adds or removes the foreground process) **and** a list in Settings > Osd with a
  remove button per game, in the eight languages.

## Calls made after the builder check (mine; Berke may correct)
- **Three fullscreen kinds, not two.** Game: `QUNS_RUNNING_D3D_FULL_SCREEN`, or the foreground
  process is on the per-game list. Film: a fullscreen foreground window whose process is the
  media session's source app and that session is playing. Anything else fullscreen (a browser
  in F11, a presentation, a borderless game not on the list) behaves as today: island hidden,
  volume on the OSD seal. When detection is unsure the answer is "other fullscreen", never film
  or game. Spotify playing under a fullscreen game is game, not film (source app differs).
- **`plith.exe` decides who shows a change.** The OSD already draws what the client sends over
  the pipe; when the island will show a brief, the client does not send that change to the
  OSD. If the island cannot show it (mid-motion, open on a page, about to hide), the change goes
  to the seal. No new channel; if the link is down, the brief still shows or nothing changes
  from today.
- **Brief priority.** A brief shows only at rest; during a motion or a hover peek the change
  goes to the seal. A newer brief replaces the shown one in place (no second grow). With the
  Playing look, a track change still grows the brief with the new title, then returns.
- **Dwell.** The pointer must have been on the collapsed pill for at least 300 ms before the
  press; a pointer already there when the pill appears counts from the moment it appears. A
  press without dwell passes through, and so does any further press within 500 ms. Only the
  collapsed pill changes; the open island and its pages take clicks as today. Touch and pen:
  a tap opens as today (they have no hover). This narrows ADR 0004's "the pill takes every
  click" and needs a new ADR. Tested in core with injected pointer events and the demo driver,
  never by moving the mouse.
- **Film mode's slim seal** is a mode of the existing seal window (ADR 0009), not a new window.

## Left to the builder
- The brief shape's exact size and content per change kind, mocked and picked by Berke the
  way the theme comps were.
- How "a video is playing in the fullscreen window" is detected reliably (media session
  source app versus the foreground process), measured on this PC before any UI.
- How pass-through is drawn (fade to a line, slide up) and how long it lasts; how a drag in
  progress is detected.
- Where the hotkey is set and its default.

## Addendum 2026-11-30: the hotkey hint (Berke)
Berke on the game problem: the island covers the top of the screen and takes clicks in a game,
and "oyunlar açıldığı zaman yukarıda yazabilir belki kısayol tuşu ... notchta yazdığını düşün,
bu şekilde açabilirsin diye". Goal 4 gains one rule: when game mode starts and a summon hotkey
is bound, the pill shows one short line with the combination ("AÇMAK İÇİN CTRL+ALT+N") for a
few seconds, then gets out of the way as goal 4 says. On every return to a game from the desktop, by launch or by Alt+Tab back (changed 2026-12-02 at the console: on every return from the desktop), never
while the game has exclusive fullscreen (only the OSD draws there), never when no hotkey is
bound (then the line would promise nothing). The summon hotkey is the one part A of the parity
builds shipped, so game mode reuses it instead of adding a second one. Pass-through (goal 2)
stays the answer to "it takes my clicks".
