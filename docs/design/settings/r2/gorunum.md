# Görünüm layout (settings r2)

Picked by Berke 2026-11-27 from the mock (artifact `UQpu8w5MWVvn9diUWpZUjs`, version 2):
card option A and a dimmed Zemin row on material packs. All numbers are DIP in the 760 x 560
window; the content column runs from x 204 to 732 (528 wide).

## Cards
- One row of five, gap 8, card width (528 - 4 x 8) / 5 = 99.2, content-driven height.
- Card: 1 DIP `Border` stroke, radius 8, padding 6 (bottom 8). Selected: `Ink` stroke and
  `FloorHigh` fill. Margin below the row: 14.
- Thumbnail: the pack's whole open floor in miniature, 87.2 wide at aspect 1240 : 694 (48.8
  high), bottom corners radius 9 (the island's corner at card scale), top corners square. A
  material pack scales its `floor-1x` (or `floor-2x` from scale 1.5) to fit the width and crops
  the height from the top; a `color` pack fills its two stops top to bottom. No pill on top.
- Then gap 7, the name in mono 10.5 with 0.06 em tracking (`Muted`, selected `Ink`), gap 7,
  the blurb in 11 at line height 1.35 in `Faint`, at most two lines; a longer blurb wraps to a
  third line rather than shortening.

## Vurgu and Zemin rows
- Row 56 high with a top rule, label left (14), sub line under it (12.5 `Muted`).
- Right side, gap 6: the pack default square, a 1 x 18 `Border` separator, the swatches, then
  boxed words WINDOWS (Vurgu only), ÖZEL and SIFIRLA (only while a pick is set).
- Square 18, radius 4, a 1 DIP inner line at 12% white. The current pick gets a 1.5 DIP `Ink`
  ring 4 DIP outside the square, radius 6.
- Words: mono 10.5, 0.06 em tracking, `Track` border, radius 5, padding 4 x 7. ÖZEL is filled
  (`Ink` fill, `Floor` text) while the pick is a custom colour. SIFIRLA text is `Ink`.
- When the solve moved the colour, the sub line is replaced by the shift line in `Faint` 12
  ("Okunsun diye biraz açıldı" / "koyulaştı" / "Bu renk okunmuyor, tema rengi kullanılıyor").
- **Zemin on a pack without `floor.adjustable`:** the row stays, label in `Muted`, no controls,
  sub line "Bu temanın zemini malzemenin kendisi, değişmez" (Berke's pick over spec 5.1's
  "only when"). A pack without `flow.adjustable` shows Vurgu the same way with "Bu temada
  işaretin rengi malzemenin kendisi" (Şerit).

## Özel field
- Opens directly under its row, with a top rule, padding 12 top and 14 bottom; it pushes the rows
  below it down. Two columns, gap 18.
- Left column, gap 8: the S/L square 200 x 100 (saturation left to right, lightness top to
  bottom), then the hue strip 200 x 12. Knob on the square: 10 DIP circle, 2 DIP white ring
  with a 1 DIP black outline. Knob on the strip: 4 x 16 white bar with a black outline.
- Right column, gap 8: the hex box 120 x 28 (`Ink` border, radius 6, a 14 DIP chip of the
  current colour, then mono 12 text), the hint in 12 `Muted` ("Gri kalan kısım bu zeminde
  okunmaz, oradan seçilen renk okunur hale getirilir. Sürükledikçe ada hemen değişir."), the
  keys line in mono 10 `Faint` ("ENTER UYGULA · ESC GERİ AL").
- Greying: a square pixel failing 3:1 against the active pack's backdrop is blended 70% toward
  `#2B2824`.

## Fit
Cards, Vurgu, the open field and Zemin together end at about y 460 for Gece; nothing scrolls.
