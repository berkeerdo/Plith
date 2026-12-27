# One volume look: the helper draws the island's brief

Date: 2026-12-26. Status: approach approved by Berke; calls marked below. Decision: ADR 0041.
Plan: `plans/active/one-volume-look.md`.

## Intent
Berke: "In a film there is a different volume UI, in a game a different one. Make all of them
like the normal one, the current one. Smooth." Today a level change shows in three forms: the
island's brief on the desktop (in Hidden the sliver grows into it, ADR 0030), the slim seal over
a film (200 x 22, ADR 0039) and the full R6 seal over a game (300 x 40 with a device name, drawn
by the UIAccess helper, ADR 0002). Three looks for one gesture read as three products.

## Goals
1. A volume, mute or brightness change looks the same over the desktop, a film and a game: the
   island's brief (`shapes::BRIEF`, 300 x 32, radius 16; `brief_pill` nodes; the pill's colours).
2. Same place: top centre of the chosen monitor, flush with its top, on the island's centre pixel.
3. Same motion as the Hidden look: a line grows into the brief on the island's springs
   (`IslandMotion`, tuning `brisk`), holds, shrinks back.
4. The bar holds: 240 fps at 240 Hz, 0 to 1 hitches; every grow and shrink writes a `motion` line.

## Non-goals
- Routing: ADR 0029 to 0031 stay (one indicator per change, the seal hold rule).
- The pause brief (ADR 0040), track and output briefs: unchanged, island only.
- No new channel, no theme packs in the helper, no new setting. The helper keeps
  `display.osd_hold` (default 1500 ms, equal to `BRIEF_HOLD_MS`).

## Approach (approved)
- The helper stops drawing its own seal. It builds the list with
  `plith_core::pages::idle_pill::brief_pill(&Brief::Level(level), lang)` and paints it with
  `plith_render::Painter`, the island's own painter, on a shape from
  `plith_core::island::IslandMotion`. Nothing is copied: one layout, one painter.
- The shape rests at `SEAL_REST` (200 x 0, radius 0). A level grows it to `BRIEF`; the hold
  sends it back; the window hides once it settles. A level during the shrink grows it again from
  the shape on screen (as ADR 0031 for the island). A held key swaps the list without a new grow.
- The window is 320 x 40 DIP (the brief plus the width spring's overshoot), its pixel width even,
  so its centre is the island surface's centre pixel.
- Colours: `Prefs` carries the pill palette (9 roles as RGBA8: floor, floor high and border as
  the island draws them, the inks from the collapsed face) and the punch flag. A material world
  sends its collapsed face: a collapsed material island is the pill only.
- Protocol v5: `Level` loses `slim`, `Prefs` gains the look. An installed v4 helper refuses a v5
  client, so the helper is installed again (`install-osd.ps1` under sudo, Berke's yes).

## Rejected
- Only films use the island, games keep the seal: games would still look different, which is
  the complaint.
- A copy of the brief layout and palette inside the helper: two copies drift apart.
- The helper solves the island state mapping (ADR 0033, 0036) itself: that means parsing theme
  packs in a UIAccess process, which widens what it parses (ADR 0002).
- A separate `Look` message kind: `Prefs` is already resent after every reconnect.
- A window opacity fade: growing from zero height needs none.

## Calls (mine; Berke may correct)
1. **The device name stays.** The island brief shows it too (`level_nodes` draws `level.label`
   in a 96 DIP slot), so identical contents keep it.
2. The helper grows from zero height, not from the 3 DIP sliver: over a game no sliver exists,
   so a 3 DIP line would pop in and out. It passes through the sliver's shape on the way.
3. Brightness and mute are the island's level brief kinds: brightness has the display glyph, the
   monitor name and the flow bar; mute has the faint glyph, faint track and muted word.
4. No language on the wire: level nodes read only the label and the muted word, which `Level`
   already carries localized. A test pins that the level list is the same in all 8 languages.
5. The bar jumps per step as on the island; the seal's level spring goes.
6. Over an open island (busy, so the route is the seal) the brief draws over its top centre, as
   the seal did.
7. Log names stay `osd-show` (grow) and `osd-hide` (shrink), so older logs compare.

## What this supersedes
- ADR 0039, the slim seal (200 x 22, no device name) and the v4 `slim` flag. The rest of 0039
  stands.
- The R6 seal form (`plans/active/osd-r6.md`; `plith-osd/src/paint.rs`, `paint/form.rs`). R6's
  other duties stay: band window, monitor choice, hold, prewarm, device loss rebuild, exit rules.
- ADR 0029's wording stays; "the OSD seal" now names the helper's brief.

## Risks
- The helper links the whole render painter; it already links `plith-render`. Watch `draw_ms`
  in its `motion` lines.
- `band::top_centre` does not make the width even today; without that the helper sits half a
  pixel off the island at some scales.
- A zero height shape is degenerate for `island_outline`; a render test pins that it draws nothing.
