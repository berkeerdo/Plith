# Firn theme art

Date: 2026-11-29. Spec: `specs/2026-11-26-theme-worlds-design.md` (sections 4 and 11). Sources:
`firn/src/face.png` (the snow face) and `firn/src/bands.png` (the same snow with three straight
strata lines near the bottom), both 1920x1264, Berke's picks of 2026-11-28. Script:
`make-firn.ps1` (`pwsh -File make-firn.ps1 -In docs/design/themes/firn/src -Out <new folder>`,
under a minute, prints every number below; helpers in `../cut-kit.ps1`). Output lives in
`crates/plith-core/themes/firn/`.

Scale: 1 DIP = 3 source px, y scaled by 420 / 1264 like Halka, so the floor is 640x420 at 1x.
2x files are exactly twice the 1x size. The floor's anchor is (320, 33): its centre column sits on
the island's centre and its top on the island's top, so on the 620 wide island the floor shows
from x 10 to 630. Overlays are bottom anchored: x from the island centre, y from its bottom edge.

| File | Pixels 1x / 2x | DIP rect (x, y, w, h) | What |
|---|---|---|---|
| `floor-1x/2x.png` | 640x420 / 1280x840 | anchor (320, 33) | `face.png`, 8 bit palette PNG |
| `band-1-1x/2x.png` | 640x5 / 1280x10 | (-320, -14, 640, 5) bottom | Top stratum: its line 12 DIP above the bottom |
| `band-2-1x/2x.png` | 640x5 / 1280x10 | (-320, -10, 640, 5) bottom | Middle stratum: line 8 DIP above the bottom |
| `band-3-1x/2x.png` | 640x5 / 1280x10 | (-320, -6, 640, 5) bottom | Bottom stratum: line 4 DIP above the bottom |

Band order is top to bottom (`band-1` highest). Each band is its line in `bands.png` with a
feathered alpha: 0 at 2 DIP above the line, 1 within 0.4 DIP of it, back to 0 at 3.3 DIP below
(the ledge under the line keeps a little of its shade). The snow around each line is transparent,
so the face shows through. Overlays are straight alpha, cropped to alpha above 2/255 at 1x; the
2x crop is the 1x box doubled.

## Decisions the sources forced
- **The bands are packed into 14 DIP.** In `bands.png` the lines sit at source rows 941.06,
  1055.10 and 1173.02 (38 to 39 DIP apart), far taller than the bottom art may be. Ruling B11:
  the text zone ends 14 DIP above the island's bottom (the audio footer label, `height -
  FOOTER_UP - 10 + 12` with `FOOTER_UP` 16, on every audio page from the shortest, 150, to the
  tallest, 420). So the lines keep their own scale and thickness and are moved together to 12, 8
  and 4 DIP above the bottom; `band-1` starts exactly at the gap's top (-14).
- **No edge files** (ruling B12): the strata ship as the three `layers` overlays.
- **The floor is a 256 colour palette PNG** (as Halka): mean quantization error 0.75 levels per
  channel at 1x, 0.77 at 2x.

## Measured (script output, 2026-11-29)
- Floor mean colour (1x, whole raster): `#D4E1F2` (the comp's `#D1DDEC` was a mean of the comp).
- **Text zone** `30,12,566,394` (Halka's, same pages). Because the floor's left edge sits 10 DIP
  left of the island, the script checks the union of the zone at floor x 30 (what
  `pack_contrast.rs` reads) and at x 40 (where the text really lands): floor px (30, 12) to (606,
  406) at 1x, (60, 24) to (1212, 812) at 2x.
- WCAG luminance in that zone: 1x min 0.6489 (`#C7D4E5`), max 0.9440, mean 0.7449; 2x min 0.5943
  (`#BFCCDC`), max 0.9843, mean 0.7455. The inks need at least 0.4709 (faint is the bound), so no
  toning was needed.
- Worst contrast per ink, 1x / 2x: ink `#0E1A2B` 11.63 / 10.73 (bar 7), muted `#34465E` 6.40 /
  5.90 (4.5), faint `#52647C` 4.02 / 3.71 (3), flow `#1C5D99` 4.55 / 4.19 (3).
- Seams (2x floor): first vs last column 4.72 levels, neighbouring columns 2.31 median (the snow's
  own grain); mean luminance left 5 % 0.7437, whole 0.7454, right 5 % 0.7475, so a mirror fold
  shows no step.
- Collapsed stops from `r2/firn-pill.jpg`: per-channel median of the pill body's top third
  (`#B9C7D6`) and bottom third (`#A7B8CA`); body = middle half in x, 15 to 85 % of the pill height.
- Sizes in bytes: floor 118,817 / 458,651; band-1 7,823 / 30,628; band-2 8,016 / 31,160; band-3
  8,061 / 32,210. **Embedded 695,366** (under 1 MB). **Decoded at 2x 4,454,400** RGBA bytes:
  over the 3 MB target, because the 1280x840 floor alone decodes to 4,300,800 (so does Halka's).

## Manifest lines for B6
```
floor.mean=#D4E1F2
floor.lum_min=0.5943
floor.lum_max=0.9843
text_zone=30,12,566,394
floor.anchor=320,33
motion.open=layers
motion.overlays=band-1,band-2,band-3
overlay.band-1=bottom,-320,-14
overlay.band-2=bottom,-320,-10
overlay.band-3=bottom,-320,-6
collapsed.floor.color=#B9C7D6
collapsed.floor.color_high=#A7B8CA
```

## Known limits
- At 1x a line is under 1 DIP thick and the three sit 4 DIP apart: they read as fine grey strata,
  clearer at 2x. The layers motion drops each band 10 DIP into place, so in flight a band passes
  over the text zone's bottom for a moment.
- The overshoot (1.05) makes the largest island about 11 DIP wider than the floor: the renderer
  mirrors the floor past its edges, and the bands, 640 DIP wide, end 5 DIP short of each side
  there (the island's rounded corners hide most of it).
