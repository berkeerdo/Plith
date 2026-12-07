# Brief in the Hidden look, and a switch for track and output briefs

Date: 2026-12-07. Status: approved approach (A), short design. Part 2 of the brief changes
(`plans/done/brief-changes.md`, ADR 0029).

## Intent
Berke rests in the Hidden look. At the console on 2026-12-07 he saw that briefs never show
there: volume still goes to the OSD seal, a track or output change shows nowhere. His words:
the brief "should work in Hidden too", volume included, with a fluid motion. He also asked for
a setting that decides whether track and output changes show a brief.

## Goals
- In the Hidden look a free island shows the brief: the 200 x 3 DIP sliver grows to `BRIEF`,
  shows the change for the hold (1500 ms), and shrinks back to the sliver.
- In the Hidden look a level shown by the island does not also show the seal (ADR 0029: one
  indicator per change). When the island is not free (open, suppressed, a hint, not settled),
  a level goes to the seal exactly as today.
- One setting, `brief_media` (on by default), in Settings > General (moved from Osd while building, see the plan): "PARÇA VE ÇIKIŞ DEĞİŞİMİNİ
  GÖSTER". Off: track and output changes are dropped in every look. Levels are not affected.
- The motion meets the bar: `brief in` and `brief out` from and to the sliver at 240 fps with
  0 to 1 hitches at the console.

## Non-goals
- No new motion kind or tuning (approach C), no slide or fade.
- No setting for level briefs, the hold time or the width (Berke's word on those is still
  owed from Task 7; the defaults stay).
- No change to the OSD process or its protocol.

## Approaches
- **A (picked):** remove the two Hidden gates. `BriefRouter` no longer treats the Hidden look as
  busy; `rest_shape_for(Hidden, hint: false, brief: true)` gives `BRIEF`; the pill builder draws
  the brief in Hidden. The sliver springs straight to `BRIEF` with the existing tuning, like the
  hint already grows the sliver to `REST`.
- B: sliver to `REST`, then to `BRIEF`. Two chained motions, slower, no gain.
- C: a Hidden-only drop-in motion (slide and fade). New motion kind and tuning; only worth it
  if A looks wrong at the console.

## Decided
- A hint still wins over a brief in every look (it is drawn at `REST`).
- A new ADR supersedes the Hidden clause of ADR 0029 rule 2 and adds the setting; the rest of
  0029 stands.
- `Stage` still treats "no idle model yet" as not free; only the Hidden look stops counting.

## Left to the builder
- Where the setting's row sits on the Osd page and its parse and save (follow the
  `osd_hold_ms` and `flyout` rows); German and English strings next to the Turkish one.
- Where the switch is applied: before `offer_brief` for `Brief::Track` and `Brief::Output`.
- Tests: router (Hidden is free), shape (Hidden with brief is `BRIEF`, with a hint `REST`),
  pill (Hidden draws the brief), setting (parse, default on, off drops track and output, keeps
  levels).
