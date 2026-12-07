# Brief in the Hidden look Implementation Plan

> A ticked box means the step was taken, not that nothing deviated. Deviations, deliberate
> omissions and decisions are in STATUS / journal and `quality/2026-12-07-brief-hidden.md`
> (the setting row is in Settings > General, not on the Osd page).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Briefs show in the Hidden look (the sliver grows to `BRIEF` and back), and one
setting turns track and output briefs off.

**Architecture:** Pure rules change in `plith-core` (router, rest shape, pill); a new display
pref with its key, change, strings and Osd sheet row; the app feed reads the pref through the
idle model and drops track and output briefs when it is off.

**Tech Stack:** Rust 2024 workspace, `plith-core` (pure, unit tested), `plith` (app).

**Spec:** `docs/specs/2026-12-07-brief-in-hidden-design.md` (ADR 0029 for the routing rules).

## Global Constraints
- Hold 1500 ms (`BRIEF_HOLD_MS`), shapes `BRIEF` and `REST_HIDDEN` (200 x 3 DIP) unchanged; no
  new motion kind or tuning.
- A hint wins over a brief in every look (drawn at `REST`).
- Key `display.brief_media`, values `on` / `off`, default `on`; off drops `Brief::Track` and
  `Brief::Output` in every look; levels are never affected.
- When the island is not free (open, suppressed, hint, not settled, no idle model yet) a level
  goes to the seal as today.
- Limits: 500 source, 800 test, 80 per function; `settings.rs` (482) and `feed.rs` (471) must
  not grow: new code goes to `settings/display.rs`, `feed/brief.rs`.
- English code; Turkish only in UI strings; no em dash; Conventional Commits.
- Builds and tests through `node ~/.claude/bin/heavy-run.mjs -- <cmd>` (from a script file:
  the hook blocks `node ... -p` on the command line).

## Review Focus
1. A level in Hidden while the brief shows (held key): stays on the island, no seal, no second
   grow. Pinned in Task 3 (`hidden_held_key_keeps_one_brief`).
2. The first wake before the idle model exists: a level still goes to the seal, nothing grows.
   Pinned in Task 1 (`no_idle_model_sends_level_to_seal`).
3. Switching the look to Hidden while a brief shows: the brief ends, the rest is the sliver.
   Pinned in Task 3 (`switching_to_hidden_ends_the_brief`).
4. A hand-edited `display.brief_media=maybe`: rejected as a bad line, default stays on. Pinned
   in Task 2 (`brief_media_parses_on_off_and_rejects_others`).
5. Setting off while a track brief shows: the shown brief runs out normally; only new track
   and output changes drop. Pinned in Task 3 (`turning_media_briefs_off_keeps_the_shown_one`).

---

### Task 1: Core rules let the Hidden look show a brief

**Files:**
- Modify: `crates/plith-core/src/brief.rs` (`Stage`, `BriefRouter::route`)
- Modify: `crates/plith-core/src/pages/idle_pill.rs` (`idle_pill`, `rest_shape_for`)
- Test: `crates/plith-core/src/brief/tests.rs`, `crates/plith-core/src/pages/idle_pill/tests.rs`

**Interfaces:**
- Produces: `Stage { collapsed, suppressed, no_idle, hint, settled }`: the field `hidden_look`
  is renamed `no_idle` ("no idle model yet: the pill has nothing to grow from"); the router's
  free test uses `!stage.no_idle`. `rest_shape_for(IdleLook::Hidden, false, true) == BRIEF`.

- [x] **Step 1: Tests.** In `brief/tests.rs` replace `hidden_look_and_hint_go_to_seal` with
  `no_idle_model_and_hint_go_to_seal` (same body, `no_idle: true`). In `idle_pill/tests.rs`
  rename `brief_shape_for_every_look_but_hidden` to `brief_shape_for_every_look`, add
  `IdleLook::Hidden` to the loop, drop the `REST_HIDDEN` assert, and add
  `assert_eq!(rest_shape_for(IdleLook::Hidden, true, true), shapes::REST)`. Add
  `hidden_draws_the_brief`: `idle_pill(IdleLook::Hidden, &f)` with `f.brief = Some(level brief)`
  equals `brief_pill(..)` (size `(BRIEF.width, BRIEF.height)`, nodes not empty).
- [x] **Step 2:** Run `cargo test --package plith-core brief idle_pill`; expect the new and
  renamed tests to fail (compile error on `no_idle` first).
- [x] **Step 3:** Rename the field; drop the `look != IdleLook::Hidden` filters in `idle_pill`
  and the `brief` branch of `rest_shape_for` (Hidden with neither hint nor brief stays
  `REST_HIDDEN`). Update doc comments that say "but Hidden".
- [x] **Step 4:** Same tests pass; `cargo clippy --package plith-core -- -D warnings` clean.
- [x] **Step 5: Commit** `feat(core): the Hidden look shows the brief`.

### Task 2: The `display.brief_media` setting and its Osd row

> **Deviation (2026-12-07):** the row went to Settings > General under Kapanma (`sheet/general.rs`,
> row 6), not the Osd page. On Osd it pushed the games list from four entries to two
> (`osd_caps_games_at_four_plus_more` failed); Idle has no room with the weather on. Test:
> `general_has_the_brief_media_switch_under_kapanma`. `sheet/osd.rs` and `games_rows.rs` are unchanged.

**Files:**
- Modify: `crates/plith-core/src/settings/display.rs` (`DisplayPrefs`, `apply`, `lines`)
- Modify: `crates/plith-core/src/settings/change.rs` (`SettingChange`, `Effects`, apply)
- Modify: `crates/plith-core/src/lang/sheet.rs` (enum, `ALL` list),
  `lang/sheet/display.rs` (strings, `is_display`), `lang/sheet/fit.rs` (`display_places`)
- Modify: `crates/plith-core/src/sheet/osd.rs` (row), `sheet/games_rows.rs` (`FIRST_GAME_ROW`)
- Test: `settings/display/tests.rs`, `settings/change/tests.rs`, `lang/sheet/tests.rs`,
  the sheet tests that cover the Osd page

**Interfaces:**
- Produces: `DisplayPrefs::brief_media: bool` (default `true`: `DisplayPrefs` gets a hand-written
  `impl Default` instead of the derive), `SettingChange::BriefMedia(bool)`, `Effects::brief: bool`
  ("nothing to redo: the feed reads it from the settings it is handed"),
  `SheetText::RowBriefMedia`, `SheetText::SubBriefMedia`.

- [x] **Step 1: Tests.** `brief_media_parses_on_off_and_rejects_others`: `apply(d,
  "display.brief_media", "off")` gives `Some(true)` and `false`; `"on"` gives `true`;
  `"maybe"` gives `Some(false)` and leaves the value. `lines` ends with
  `display.brief_media=on\n` for the default. A change test: `BriefMedia(false)` sets the pref
  and `effects.brief`. String test: Turkish row `"Parça ve çıkış"`, sub
  `"Değişince adada göster"`. A sheet test: the Osd page has a toggle on row 4 whose click is
  `SettingChange::BriefMedia(!on)`, and the first game row is 5.
- [x] **Step 2:** Run them; expect failures.
- [x] **Step 3: Implement.** Strings in `Lang::ALL` order (English, Turkish, German, Spanish,
  French, Portuguese, Italian, Polish):
  row `Track and output`, `Parça ve çıkış`, `Titel und Ausgabe`, `Pista y salida`,
  `Piste et sortie`, `Faixa e saída`, `Brano e uscita`, `Utwór i wyjście`;
  sub `Show changes on the island`, `Değişince adada göster`, `Änderungen auf der Insel
  zeigen`, `Mostrar cambios en la isla`, `Afficher les changements sur l'île`, `Mostrar
  mudanças na ilha`, `Mostra le modifiche sull'isola`, `Pokazuj zmiany na wyspie` (write
  non-ASCII as `\u{..}` escapes like the file does). The row sits after the hold choice,
  always live (it does not depend on `s.osd`), toggle row index 4; `FIRST_GAME_ROW` becomes 5.
  Add both strings to the fit list so the width check covers them.
- [x] **Step 4:** Tests pass; `cargo test --package plith-core` green.
- [x] **Step 5: Commit** `feat(settings): a switch for track and output briefs`.

### Task 3: The feed follows the Hidden rules and the switch

**Files:**
- Modify: `crates/plith/src/app/idle_facts.rs` (`Idle::brief_media`)
- Modify: `crates/plith/src/app/feed/brief.rs` (`stage`, `offer_queued`)
- Test: `crates/plith/src/app/feed/brief/tests.rs`

**Interfaces:**
- Consumes: Task 1 `Stage::no_idle`; Task 2 `DisplayPrefs::brief_media`.
- Produces: `Idle::brief_media(&self) -> bool` (`self.settings.display.brief_media`).

- [x] **Step 1: Tests.** Replace `hidden_look_sends_levels_to_sink` with
  `hidden_look_shows_levels_on_the_island`: resting in Hidden, a volume change leaves the sink
  empty, `scene.rest == shapes::BRIEF`, `brief_of(&rig)` is the level; after
  `on_brief_tick` the rest is `REST_HIDDEN`. Add `hidden_held_key_keeps_one_brief` (two levels
  in a row: the sink stays empty, the rest is published once), `switching_to_hidden_ends_the_
  brief` (a brief in Karot, then `apply_settings` with Hidden: no brief, rest `REST_HIDDEN`),
  `media_briefs_off_drop_track_and_output` (pref off: a track change and an output change
  show nothing; a level still shows), `turning_media_briefs_off_keeps_the_shown_one` (a track
  brief shows, the pref turns off, the brief stays until `on_brief_tick`).
- [x] **Step 2:** Run `cargo test --package plith --bin plith app::feed`; expect failures.
- [x] **Step 3:** `stage` sets `no_idle: self.idle.is_none()`; `offer_queued` skips
  `Brief::Track` and `Brief::Output` when `self.idle` says `brief_media` is off (no idle model:
  they drop already).
- [x] **Step 4:** Tests pass.
- [x] **Step 5: Commit** `feat(feed): briefs in Hidden and the media switch`.

### Task 4: ADR, gates, console

**Files:**
- Create: `docs/decisions/0030-brief-in-the-hidden-look.md`,
  `docs/quality/2026-12-07-brief-hidden.md`
- Modify: `docs/STATUS.md`, this plan (ticks; move to `plans/done/` at the end)

- [x] **Step 1: ADR 0030:** supersedes the "look is not hidden" clause of ADR 0029 rule 2 and
  adds the media switch; mark 0029 "rule 2 amended by 0030".
- [x] **Step 2: Every CI step** (fmt, clippy `-D warnings`, the workspace suite, structure
  check, deps check and its test). Expected all green, tests above 2312.
- [x] **Step 3: Console run** (`query session`, Warp minimized, release build):
  `plith.exe --fixture banana --idle-look hidden --demo brief --exit-after-demo`. Expected:
  three `brief in` and three `brief out`, each 240 fps with 0 to 1 hitches, `retargets 0`.
- [x] **Step 4: By hand, with Berke** in his Hidden look: volume (held), mute, next track,
  output switch; the switch off and on in Settings > General; record what he says.
- [x] **Step 5: Ask Berke** before merging to `main`; record the run; close both brief plans
  with the honest banner.
