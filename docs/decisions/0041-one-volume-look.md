# 0041 One volume look: the helper draws the island's brief

Date: 2026-12-26. Status: accepted (Berke). Spec: `specs/2026-12-26-one-volume-look-design.md`.

## Context
A level change showed in three forms: the island's brief on the desktop (ADR 0030), the slim
seal over a film (ADR 0039) and the full R6 seal over a game, drawn by the UIAccess helper
(ADR 0002). Berke: "In a film there is a different volume UI, in a game a different one. Make all
of them like the normal one. Smooth."

## Decision
- The helper draws exactly the island's brief: the same list (`brief_pill`), the same painter
  (`plith_render::Painter`), the same shape (`BRIEF`) at the island's centre pixel, the island's
  springs (`IslandMotion`, brisk). It grows from `SEAL_REST` (the Hidden sliver with no height),
  holds, and shrinks back.
- Protocol v5: `Level` loses `slim`; `Prefs` carries the pill look (9 colour roles as RGBA8 and
  the punch flag). The app sends it on every theme change and after every reconnect.
- Routing is unchanged (ADR 0029 to 0031). The device name stays, as the island brief has it.

## Rejected
- Only films use the island and games keep the seal: games would still look different.
- A copy of the brief layout and palette in the helper: two copies drift apart.
- The helper reads theme packs itself: a UIAccess process should parse as little as it can.

## Consequences
- The slim seal (ADR 0039) and the R6 seal form are gone; the helper's other duties stay.
- A v4 helper refuses a v5 app: the helper is installed again (sudo, Berke's yes). Version 4
  existed only on the film mode branch; no release carried it, so a release goes from 3 to 5.
- The helper links the whole render painter; its `motion` lines watch `draw_ms`.
