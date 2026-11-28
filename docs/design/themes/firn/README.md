# Firn theme art

Date: 2026-11-29 (bands re-cut at the comp's height the same day). Spec:
`specs/2026-11-26-theme-worlds-design.md` (sections 4 and 11). Sources: `firn/src/face.png` (the
snow face) and `firn/src/bands.png` (the same snow with three straight strata lines near the
bottom), both 1920x1264, Berke's picks of 2026-11-28. Script: `make-firn.ps1` (`pwsh -File
make-firn.ps1 -In docs/design/themes/firn/src -Out <new folder>`, under a minute, prints every
number below; helpers in `../cut-kit.ps1`). Output lives in `crates/plith-core/themes/firn/`.

Scale: 1 DIP = 3 source px, y scaled by 420 / 1264 like Halka, so the floor is 640x420 at 1x.
2x files are exactly twice the 1x size. The floor's anchor is (320, 33): its centre column sits on
the island's centre and its top on the island's top, so on the 620 wide island the floor shows
from x 10 to 630. Overlays are bottom anchored: x from the island centre, y from its bottom edge.

| File | Pixels 1x / 2x | DIP rect (x, y, w, h) | What |
|---|---|---|---|
| `floor-1x/2x.png` | 640x420 / 1280x840 | anchor (320, 33) | `face.png`, 8 bit palette PNG |
| `band-1-1x/2x.png` | 664x12 / 1328x24 | (-332, -38, 664, 12) bottom | Top stratum: its line 35 DIP above the bottom |
| `band-2-1x/2x.png` | 664x12 / 1328x24 | (-332, -25, 664, 12) bottom | Middle stratum: line 22 DIP above the bottom |
| `band-3-1x/2x.png` | 664x12 / 1328x24 | (-332, -12, 664, 12) bottom | Bottom stratum: line 9 DIP above the bottom |

Band order is top to bottom (`band-1` highest). Each band is its line in `bands.png` at the
source's own scale with a feathered alpha: 0 at 3 DIP above the line, 1 within 0.5 DIP of it,
back to 0 at 9 DIP below (the shaded ledge under each line). The snow around each band is
transparent, so the face shows through. The bands are mirror padded by 12 DIP on each side to 664
DIP (ruling B15): the 1.05 overshoot island (651 DIP) never shows an end. Overlays are straight
alpha (fully transparent pixels written black), cropped to alpha above 2/255 at 1x; the 2x crop is
the 1x box doubled.

## Decisions the sources forced
- **The strata live in a 40 DIP reserve.** Berke (2026-11-29) kept the comps' strip height and
  ruled that no text overlaps it; the pack sets `floor.reserve_bottom=40` (Task B5b), so pages keep
  all text, marks and controls at or above `height - 40`. In `bands.png` the lines sit at source
  rows 941.06, 1055.10 and 1173.02 (38 to 39 DIP apart, 77 DIP for the three); they keep their
  thickness and are moved together to 35, 22 and 9 DIP above the bottom (13 DIP apart), so the
  whole strip spans -38 to 0.
- **No edge files** (ruling B12): the strata ship as the three `layers` overlays.
- **The floor is a 256 colour palette PNG** (as Halka): mean quantization error 0.75 levels per
  channel at 1x, 0.77 at 2x.

## Measured (script output, 2026-11-29)
- Floor mean colour (1x, whole raster): `#D4E1F2` (the comp's `#D1DDEC` was a mean of the comp).
- **Text zone** `30,12,566,368`: Halka's x and top, bottom at 420 - 40 = 380. Because the floor's
  left edge sits 10 DIP left of the island, the script checks the union of the zone at floor x 30
  (what `pack_contrast.rs` reads) and at x 40 (where the text lands): floor px (30, 12) to (606,
  380) at 1x, (60, 24) to (1212, 760) at 2x.
- WCAG luminance in that zone: 1x min 0.6489 (`#C7D4E5`), max 0.9440, mean 0.7450; 2x min 0.5943
  (`#BFCCDC`), max 0.9843, mean 0.7457. The inks need at least 0.4709 (faint is the bound), so no
  toning was needed.
- Worst contrast per ink, 1x / 2x: ink `#0E1A2B` 11.63 / 10.73 (bar 7), muted `#34465E` 6.40 /
  5.90 (4.5), faint `#52647C` 4.02 / 3.71 (3), flow `#1C5D99` 4.55 / 4.19 (3).
- Seams (2x floor): first vs last column 4.72 levels, neighbouring columns 2.31 median (the snow's
  own grain); mean luminance left 5 % 0.7437, whole 0.7454, right 5 % 0.7475, so a mirror fold
  shows no step.
- Collapsed stops from `r2/firn-pill.jpg`: per-channel median of the pill body's top third
  (`#B9C7D6`) and bottom third (`#A7B8CA`); body = middle half in x, 15 to 85 % of the pill height.
- Sizes in bytes: floor 118,817 / 458,651; band-1 17,223 / 65,511; band-2 17,724 / 66,468; band-3
  17,784 / 68,897. **Embedded 831,075** (under 1 MB). **Decoded at 2x 4,683,264** RGBA bytes
  (under the 9 MB of ruling B14).

## Manifest lines for B6
```
floor.mean=#D4E1F2
floor.lum_min=0.5943
floor.lum_max=0.9843
floor.reserve_bottom=40
text_zone=30,12,566,368
floor.anchor=320,33
motion.open=layers
motion.overlays=band-1,band-2,band-3
overlay.band-1=bottom,-332,-38
overlay.band-2=bottom,-332,-25
overlay.band-3=bottom,-332,-12
collapsed.floor.color=#B9C7D6
collapsed.floor.color_high=#A7B8CA
```

## Known limits
- The layers motion drops each band 10 DIP into place, so in flight `band-1` starts at -48, 8 DIP
  above the reserve, for a moment.
- The shortest open page with the reserve is 126 DIP (the outputs view with no output: its text
  ends at 86); the composites check it and the 420 page.
