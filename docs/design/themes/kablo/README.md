# Kablo theme art

Date: 2026-11-29 (wires re-cut at the comp's height the same day). Spec:
`specs/2026-11-26-theme-worlds-design.md` (sections 4 and 11). Sources: `kablo/src/face.png`
(gutta-percha), `kablo/src/taut.png` (straight copper core and twisted steel armour along the
bottom) and `kablo/src/slack.png` (the same cable in a shallow wave), all 1920x1264, Berke's picks
of 2026-11-28. Script: `make-kablo.ps1` (`pwsh -File make-kablo.ps1 -In
docs/design/themes/kablo/src -Out <new folder>`, under a minute, prints every number below;
helpers in `../cut-kit.ps1`). Output lives in `crates/plith-core/themes/kablo/`.

Scale: 1 DIP = 3 source px, y scaled by 420 / 1264 like Halka, so the floor is 640x420 at 1x.
2x files are exactly twice the 1x size. The floor's anchor is (320, 33): its centre column on the
island's centre, its top on the island's top. Overlays are bottom anchored: x from the island
centre, y from its bottom edge.

| File | Pixels 1x / 2x | DIP rect (x, y, w, h) | What |
|---|---|---|---|
| `floor-1x/2x.png` | 640x420 / 1280x840 | anchor (320, 33) | `face.png`, 8 bit palette PNG |
| `wire-slack-1x/2x.png` | 664x38 / 1328x76 | (-332, -38, 664, 38) bottom | The cable of `slack.png`, 30 DIP thick, in a 7 DIP wave |
| `wire-taut-1x/2x.png` | 664x33 / 1328x66 | (-332, -35, 664, 33) bottom | The cable of `taut.png`, 30 DIP thick, straight |

Both wires are centred 18.5 DIP above the bottom edge, so the tension crossfade (slack out, taut
in) keeps the cable in place and only the wave goes. Straight alpha (fully transparent pixels
written black); 1x is the 2x canvas halved (alpha weighted 2x2 boxes), cropped to alpha above
2/255; the 2x crop is the 1x box doubled. Both are 664 DIP wide (ruling B15), so the 1.05
overshoot island (651 DIP) never shows an end.

## How the cable is cut
1. Per column, the cable is the run of rows that differ from the face colour (median of rows 200
   to 900: `#291912` in `taut.png`, `#281710` in `slack.png`) by more than 45 levels in a channel;
   its top and bottom are median smoothed over 7 columns, its centre over 81. `taut.png`: 92 px
   thick, centre row 1215.6 to 1216.4 (straight; its armour runs into the image's bottom row).
   `slack.png`: 67 px thick, centre rows 1113.5 to 1175.1 (a 61.6 px wave).
2. Each column is shifted so the centre is straight, alpha 1 between the column's own edges with
   1.5 px ramps (the contact shadow under the slack cable stays behind).
3. The twist's period is the best column correlation past the first dip: 46 px (taut), 45 px
   (slack). A run of whole periods (1868 px = 41 periods, seam correlation 0.952; 1880 px = 42,
   0.922) is repeated with a half period fade at each seam, long enough for 664 DIP after scaling.
   The padding past the floor's 640 DIP is this same twist running on, not a mirror (a mirrored
   helix would turn round).
4. Scaled with its aspect kept until the cable is 30 DIP thick (60 px at 2x: x 0.6522 of the
   source for taut, 0.8955 for slack; both still a reduction from source pixels).
5. The slack cable is bent back along its own centreline from `slack.png`, scaled to 7 DIP peak
   to peak across the floor's 640 DIP (one wave, as the pick) and mirrored into the 12 DIP padding.

## Decisions the sources forced
- **The cable keeps the comp's height inside a 40 DIP reserve.** Berke (2026-11-29) kept the
  comps' strip height (the comp's cable is about 33 DIP) and ruled that no text overlaps it; the
  pack sets `floor.reserve_bottom=40` (Task B5b). Taut is 31 DIP thick in its pick and slack 22
  DIP with a 21 DIP wave, so both are brought to 30 DIP and the wave to 7 DIP: slack spans -38 to
  0, taut -35 to -2.
- **No edge files** (ruling B12): the cable ships as the two `tension` overlays.
- **The floor is a 256 colour palette PNG** (as Halka): 0.60 / 0.65 levels mean error (1x / 2x).

## Measured (script output, 2026-11-29)
- Floor mean colour (1x, whole raster): `#2A1810` (the comp's `#2A1A14`).
- **Text zone** `30,12,566,368`: Halka's x and top, bottom at 420 - 40 = 380. The script checks
  the union of the zone at floor x 30 (what `pack_contrast.rs` reads) and x 40 (where text lands,
  the floor starting 10 DIP left of the island): floor px (30, 12) to (606, 380) at 1x, (60, 24)
  to (1212, 760) at 2x.
- WCAG luminance there: 1x min 0.0098, max 0.0228 (`#39251C`), mean 0.0118; 2x min 0.0068, max
  0.0371 (`#45322A`), mean 0.0119. The light inks allow at most 0.0503 (faint is the bound), so no
  toning was needed.
- Worst contrast per ink, 1x / 2x: ink `#F3E6DA` 11.78 / 9.84 (bar 7), muted `#C4AE9E` 6.80 /
  5.68 (4.5), faint `#9C8574` 4.14 / 3.45 (3), flow `#E0874A` 5.31 / 4.44 (3).
- Seams (2x floor): first vs last column 2.98 levels, neighbouring columns 1.68 median; mean
  luminance left 5 % 0.0120, whole 0.0119, right 5 % 0.0121: no step at a mirror fold.
- Collapsed stops from `r2/kablo-pill.jpg`: per-channel median of the pill body's top third
  (`#281D18`) and bottom third (`#1B110D`); body = middle half in x, 15 to 85 % of the pill height
  (inside the rope border, the copper line in the middle third is left out). The comp's pill is
  lit from above, so `color` (top) is the lighter stop here.
- Sizes in bytes: floor 88,455 / 379,908; wire-slack 65,466 / 245,085; wire-taut 60,465 /
  207,538. **Embedded 1,046,917** (under 1 MB by 1,659 bytes). **Decoded at 2x 5,055,104** RGBA
  bytes (under the 9 MB of ruling B14).

## Manifest lines for B6
```
floor.mean=#2A1810
floor.lum_min=0.0068
floor.lum_max=0.0371
floor.reserve_bottom=40
text_zone=30,12,566,368
floor.anchor=320,33
motion.open=tension
motion.overlays=wire-slack,wire-taut
overlay.wire-slack=bottom,-332,-38
overlay.wire-taut=bottom,-332,-35
collapsed.floor.color=#281D18
collapsed.floor.color_high=#1B110D
```

## Known limits
- The embedded size is 1.6 KB under the 1 MB budget: a thicker cable or a deeper wave would pass
  it unless the wires are palette encoded.
- The tiled cable repeats every 1868 / 1880 source px (about 609 / 842 DIP at this scale, so at
  most one seam shows); the seams fade over half a period.
- The shortest open page with the reserve is 126 DIP (the outputs view with no output); the
  composites check it and the 420 page.
