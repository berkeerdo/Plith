# Brief comps

`brief.html` renders the comps; `brief-1x.png` and `brief-2x.png` are its headless renders.
Gece materials at 1x DIP; the dashed outline is the resting pill (200 x 32) for scale.

Picked 2026-12-05: **300 x 32 DIP**, one width for every kind (volume, brightness, track,
output), so a volume brief that turns into a track brief does not grow a second time.
340 took too much of the top edge for a change that shows for about 1.5 s.

Layout per kind, 16 DIP side insets:
- Level (volume, brightness): 12 DIP glyph, label clipped to 96 DIP, bar, value right aligned
  in 56 DIP. Muted: faint bar and the muted word instead of the value.
- Track: lime play mark, title in ink, then a faint ` · ARTIST`, clipped as one line.
- Output: route glyph, the faint `VARSAYILAN ÇIKIŞ` label, then the device name, clipped.
