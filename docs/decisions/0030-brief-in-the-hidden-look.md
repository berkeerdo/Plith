# 0030 The brief in the Hidden look, and a switch for media briefs

Date: 2026-12-07. Status: accepted. Spec: `specs/2026-12-07-brief-in-hidden-design.md`.
Amends rule 2 of ADR 0029; the rest of 0029 stands.

**Context:** ADR 0029 counted the Hidden look as a busy island, so in Hidden a level went to the
OSD seal and a track or output change showed nowhere. Berke rests in Hidden and asked for the
brief there too, volume included, with the same fluid motion, and for a setting that decides
whether track and output changes show at all.

**Decision:**
- Rule 2 of 0029 drops "the look is not hidden". The island is free when it is collapsed, not
  suppressed, an idle model exists, no hint is up, and it has settled (or already shows a brief).
  In Hidden the 200 x 3 sliver springs straight to `BRIEF` with the existing tuning and back.
  `Stage.hidden_look` is renamed `no_idle`: only a missing idle model blocks the island now.
- A hint still wins over a brief in every look (it is drawn at `REST`).
- A new setting `display.brief_media` (`on` / `off`, default `on`) drops `Brief::Track` and
  `Brief::Output` in every look when off. Levels are never affected. A dropped output change
  still opens the 300 ms settle window, so the new device's own volume stays silent.
- The switch lives in Settings > General under Kapanma, not on the Osd page: on Osd it cut the
  games list from four entries to two. The brief is the island's, so the row stays live with the
  OSD off.

**Consequences:** In Hidden a level shows one indicator, the island, when it is free; the seal
shows only when the island is busy, as in every other look. A Hidden user who wants no island
motion for media turns the switch off; levels still grow the sliver.
