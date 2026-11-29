# 0023 Packs may reserve a bottom strip, and the decoded budget is 9 MB

Date: 2026-11-29. Status: accepted (Rulings B13 and B14 of the theme worlds plan, part B).
Amends 0022 and `specs/2026-11-26-theme-worlds-design.md` (the key table and the raster budget).

**Context:** Berke picked the comp-height strips for Firn and Kablo (the bottom art is part of
the island, not a thin edge) and wants page text kept clear of them. The spec had no key for
that, and capped a pack at 3 MB decoded at 2x. Halka already decodes 4.3 MB and holds 240 fps;
Şerit's floor is twice the island's width (the feed slides it under the text) and decodes to
8.3 MB at 2x.

**Decision:**
- New manifest key `floor.reserve_bottom=<DIP>`: 0 to under 120, default 0. Page text, marks
  and hit targets stay above the island's height minus the reserve. Pages lift clear of it
  generically (every node and target is measured); audio shrinks its pitch. Firn and Kablo use
  40; Halka, Şerit and Gece use none.
- The decoded budget is **9 MB at 2x per pack**. The embedded budget stays 1 MB.

**Consequences:**
- The figure guards memory, not frame time: the art is decoded once per scale and drawn from
  GPU bitmaps, so a larger floor costs resident memory only. 9 MB leaves Şerit room and still
  refuses a floor that would need a lower resolution to fit the old figure.
- A pack author reads the key table in the spec, not a ledger, and does not cut Şerit's floor
  down to fit 3 MB.
- The contrast bar still applies per pixel to the text zone wherever it lands, including the
  columns a sliding floor passes under the text.
