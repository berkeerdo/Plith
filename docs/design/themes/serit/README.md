# Şerit theme art

Date: 2026-11-29. Spec: `specs/2026-11-26-theme-worlds-design.md` (sections 4 and 11). Source:
`serit/src/tape.png` (the cream tape, 3744x1264), Berke's pick of 2026-11-28. Script:
`make-serit.ps1` (`pwsh -File make-serit.ps1 -In docs/design/themes/serit/src -Out <new
folder>`, under a minute, prints every number below; helpers in `../cut-kit.ps1`). Output lives
in `crates/plith-core/themes/serit/`.

Scale: 1 DIP = 3 source px, y scaled by 420 / 1264 like Halka. The floor is twice the island's
width for the feed slide: 1240 DIP. 2x files are exactly twice the 1x size.

| File | Pixels 1x / 2x | DIP rect | What |
|---|---|---|---|
| `floor-1x/2x.png` | 1240x420 / 2480x840 | anchor (310, 33) | `tape.png` cropped to 3720 px wide, 8 bit palette PNG |
| `edge-1x/2x.png` | 1260x40 / 2520x80 | bottom edge strip, `edge.height` 40 | the site's telegraph tape: feed and data holes on a band (added 2026-11-30) |

No overlays: `feed` drives none. The edge strip slides with the floor (`floor_dx`), so the holes
feed in with the tape. The anchor (310, 33) puts the tape's x 0 on the island's left
edge at rest (`floor_dx` 0, tape x 0 to 620 shows); at the feed's start (`floor_dx` -1, one
island width) tape x 620 to 1240 shows, and the slide runs the tape rightwards into place.

## Decisions the sources forced
- **Cropped, not scaled.** The model gave 3744 px; 1240 DIP x 3 = 3720. The script crops 12 px
  from each side (source x 12 to 3732), so the paper keeps the same grain size as the other packs.
- **The text zone is checked over the whole tape width.** The tape slides under the text, so
  the rows of the zone (y 12 to 380) are checked and would be toned at every column, not only
  under the rest window.
- **The floor is a 256 colour palette PNG** (as Halka): 0.58 / 0.64 levels mean error (1x / 2x).
  1x + 2x come to 892 KB, inside the 1 MB budget.

## Measured (script output, 2026-11-29)
- Floor mean colour (1x, whole raster): `#F8E6C6` (the comp's `#F8E9CC`).
- **Text zone** `30,12,566,368` (Kablo's, since 2026-11-30: it ends above the 40 DIP edge
  strip; it was Halka's `30,12,566,394` before the holes). Checked rows 12 to 380 over all
  columns: floor px (0, 12) to (1240, 380) at 1x, (0, 24) to (2480, 760) at 2x. The bounds and
  worst contrasts below did not change with the narrower zone (rerun 2026-11-30).
- WCAG luminance there: 1x min 0.7191 (`#EFDAB7`), max 0.8791, mean 0.8070; 2x min 0.6926
  (`#ECD6B5`), max 0.9013, mean 0.8064. The inks need at least 0.5266 (faint is the bound), so no
  toning was needed.
- Worst contrast per ink, 1x / 2x: ink `#1E1610` 13.06 / 12.61 (bar 7), muted `#574634` 6.60 /
  6.37 (4.5), faint `#7A6650` 4.00 / 3.86 (3). Flow is skipped: `punch` draws levels as holes in
  ink.
- **Seams.** No join inside the tape: the largest step between neighbouring columns is 1.47
  levels (2x, x 1114) against a 1.14 median (1.57 against 1.12 at 1x), so the slide crosses no
  seam. First vs last column: 2.70 levels at 2x (2.37 at 1x; 3.14 in the cropped source), about
  twice the neighbour median, the grain's own variation. Mean luminance left 5 % 0.8020, whole
  0.8064, right 5 % 0.8065: the left end is a shade darker (0.004), not a step a mirror fold shows.
- Collapsed stops from `r2/serit-pill.jpg`: per-channel median of the pill body's top third
  (`#F2E1C5`) and bottom third (`#EFDCBE`); body = middle half in x, 15 to 85 % of the pill height,
  so the punched holes in the middle third are left out.
- Sizes in bytes (first cut, floor only): floor 179,916 / 712,400. **Embedded 892,316** (under 1 MB). **Decoded at 2x
  8,332,800** RGBA bytes (under the 9 MB of ruling B14).
- **Bottom tape (2026-11-30, Berke: the site shows it, the app did not).** The first cut shipped
  no bottom art. A first fix copied the r2 comp's row of 16 DIP black holes; Berke: too big, the
  site is the reference. The strip is now the tape of plith-site `WorldStyles.astro`
  (`.p-serit i`) in DIP: a `#EFD9B2` band, hairlines at top (ink .18) and bottom (ink .12), feed
  holes r 1.6 at pitch 14 on the middle row (y 20, ink .55), data holes r 3.4 at pitch 28 (y 11)
  and 42 (y 29, ink .7), each solid to r and faded out by r + 0.8 as the site's gradient. Ink is
  `ink.primary` `#1E1610`. Centres at half a pitch and a 1260 DIP raster (a multiple of 84) keep
  every row symmetric about both ends, so the renderer's mirror and the feed slide never break a
  pitch. `edge.height=40`, `floor.reserve_bottom=48` (8 DIP of air above the band).
- Sizes with the strip: edge 1,310 / 4,441 bytes; embedded 898,067 (under 1 MB); decoded at 2x
  9,139,200 (under the 9 MB of ruling B14).

## Manifest lines for B6
```
floor.mean=#F8E6C6
floor.lum_min=0.6926
floor.lum_max=0.9013
text_zone=30,12,566,368
floor.anchor=310,33
motion.open=feed
collapsed.floor.color=#F2E1C5
collapsed.floor.color_high=#EFDCBE
```
(`motion.overlays` is left out: the parser reads a missing key as no overlays, which `feed` wants.)

## Known limits
- At the 1.05 overshoot the island is about 31 DIP wider than at rest (15.5 DIP each side); the
  renderer mirrors the tape past its left edge there.
