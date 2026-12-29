# Rest Delay Setting Implementation Plan

> A ticked box means the step was taken, not that nothing deviated. Deviations, deliberate
> omissions and decisions are in STATUS / journal and `quality/2026-12-15-rest-delay-console.md`
> (Step 3 closed 2026-12-29 without real rests at 400 and 700: they moved to the console list).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The 200 ms the collapsed pill waits before taking the pointer (ADR 0032) becomes a
stepped setting: 100, 200, 400, 700 ms, default 200.

**Architecture:** A `RestDelay` enum beside `CollapseDelay` in `plith-core::settings::display`,
stored as `display.rest_ms`. `plith_core::gate::Gate` holds its rest time and the app hands it
the live setting before every reading. A row above Kapanma in the General section.

**Tech Stack:** Rust 2024, `plith-core` (pure, unit tested), `plith` (app).

**Spec:** `docs/specs/2026-12-15-rest-delay-setting-design.md`

## Global Constraints
- Steps exactly 100, 200, 400, 700 ms; default 200 ms; no 0 ms step.
- File key `display.rest_ms`; a missing key is 200; an off-list number snaps to the nearest
  step, a tie goes up; a non-number is a bad line (`Some(false)`), as `display.collapse_ms`.
- Labels through `seconds_label` (`0,1 SN`, `0,2 SN`, `0,4 SN`, `0,7 SN`; English `0.1 s`).
- Copy (all 8 in `Lang::ALL` order: en, tr, de, es, fr, pt, it, pl):
  - Row: "Click", "Tıklama", "Klicken", "Clic", "Clic", "Clique", "Clic", "Klik".
  - Sub: "Wait once the pointer rests", "İmleç durunca bekleme", "Wartezeit, wenn der Zeiger
    ruht", "Espera al detener el puntero", "Délai une fois le pointeur immobile", "Espera com o
    ponteiro parado", "Attesa a puntatore fermo", "Czekanie, gdy kursor stoi".
  - Non-ASCII as `\u{..}` escapes, like the rest of `lang/sheet/display.rs`.
- File limits: 500 source, 800 test, 80 per function; no `mod.rs`; no em dash anywhere.
- Builds and full test runs: `node ~/.claude/bin/heavy-run.mjs -- <cmd>`. Before merge every CI
  step: `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, tests,
  `node scripts/structure-check.mjs`, deps.

## Review Focus
- A settings file from 0.4.9 (no `display.rest_ms`) must load as 200 ms and write the key back
  on the next save. Test in Task 1.
- A hand-edited `display.rest_ms=150` must snap to 200 (tie goes up), `=0` to 100,
  `=99999` to 700. Test in Task 1.
- A change of the setting while the pointer is mid-rest must apply to that rest (the gate reads
  the value per reading, no restart needed). Test in Task 2.
- The demo's `rest on` and the app tests' `rest_on_pill` must still make the gate ready at 700
  ms (they used the constant). Test in Task 2.
- The General page must fit 560 px in all eight languages with the extra row. Test in Task 3.

---

### Task 1: The `RestDelay` model, file key and change

**Files:**
- Modify: `crates/plith-core/src/settings/display.rs`
- Modify: `crates/plith-core/src/settings/change.rs`
- Test: `crates/plith-core/src/settings/display/tests.rs`, `crates/plith-core/src/settings/change/tests.rs`

**Interfaces:**
- Produces: `pub enum RestDelay { Ms100, #[default] Ms200, Ms400, Ms700 }` with
  `pub const ALL: [Self; 4]`, `pub fn ms(self) -> u32`, `pub fn nearest(ms: i64) -> Self`
  (uses the file's existing `nearest` helper); `DisplayPrefs.rest: RestDelay`;
  `SettingChange::Rest(RestDelay)`; `Effects.rest: bool` (doc: "the rest delay changed; the
  gate reads it per reading, the value only needs saving").

- [x] **Step 1: Write the failing tests** in `display/tests.rs`:
  `rest_delay_defaults_to_200` (`DisplayPrefs::default().rest.ms() == 200`);
  `rest_delay_snaps_to_the_nearest_step` (`nearest(150)` is `Ms200`, `nearest(0)` is `Ms100`,
  `nearest(550)` is `Ms700`, `nearest(99_999)` is `Ms700`, each step's own `ms()` maps back to
  itself); `rest_ms_line_round_trips` (`apply(&mut d, "display.rest_ms", "400")` is
  `Some(true)` and `d.rest == Ms400`; `"x"` is `Some(false)`; `lines(&d)` contains
  `"display.rest_ms=400\n"`); `a_file_without_rest_ms_reads_200`. In `change/tests.rs`:
  `rest_change_sets_and_flags` (applying `Rest(Ms700)` sets it and `effects.rest`; applying it
  again leaves `effects.rest` false).
- [x] **Step 2: Run, expect compile failure**
  `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-core settings`
- [x] **Step 3: Implement** the enum, the field (default in `Default`), the `apply` arm, and
  `lines()` writing `display.rest_ms={}` after `display.collapse_ms` (update the "five display
  lines" doc to six); the `SettingChange` arm and `Effects.rest`. Fix any exhaustive match the
  compiler names (the sheet's `SettingChange` users).
- [x] **Step 4: Run, expect PASS** (same command).
- [x] **Step 5: Commit** `feat(core): rest delay setting model` (`c6afc5a3`)

### Task 2: The gate reads the setting; the log says how long the rest took

**Files:**
- Modify: `crates/plith-core/src/gate.rs`, `crates/plith/src/app/gate.rs`,
  `crates/plith/src/app/tests.rs` (`rest_on_pill`), `crates/plith-core/src/demo.rs`,
  `crates/plith/src/app/input.rs` (demo step)
- Test: `crates/plith-core/src/gate/tests.rs`, `crates/plith/src/app/gate/tests.rs`,
  `crates/plith-core/src/demo/tests.rs`

**Interfaces:**
- Consumes: `RestDelay`, `DisplayPrefs.rest` (Task 1).
- Produces: `Gate::set_rest_ms(&mut self, ms: u64)`, `Gate::rest_ms(&self) -> u64`
  (`Gate::new()` starts at `REST_MS`, which stays `200` as the default); `Gate::waited(&self,
  now_ms: u64) -> Option<u64>` (time since the current rest began, `None` without a rest);
  `DemoStep::RestDelay(u32)` parsed from `restdelay <ms>`.

- [x] **Step 1: Write the failing tests.** Core: `rest_time_follows_the_setter` (after
  `set_rest_ms(700)` a rest is `Through` at 699 ms and `Ready(Rest)` at 700; after
  `set_rest_ms(100)` ready at 100); `a_shorter_rest_applies_mid_rest` (rest begins at 0 with
  700, at 300 call `set_rest_ms(100)`, the reading at 300 is `Ready(Rest)`);
  `waited_counts_from_the_rest_start`. Demo: `restdelay_step_parses` (`"restdelay 400"` is
  `DemoStep::RestDelay(400)`; `"restdelay"` and `"restdelay x"` are errors). App:
  `rest_on_pill_opens_at_700` (settings `rest = Ms700`, `rest_on_pill`, click, island
  expands); `gate_ready_line_carries_the_wait` (the log line for `through -> ready (rest)`
  ends with ` after 200 ms` for a 200 ms rest).
- [x] **Step 2: Run, expect failures**
  `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-core gate demo` and
  `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith gate`
- [x] **Step 3: Implement.** `Gate` gets a `rest_ms: u64` field; `resting` compares with it.
  `App::feed_gate` calls `self.gate.gate.set_rest_ms(u64::from(self.settings.display.rest.ms()))`
  before `on_sample`, so no Effects plumbing is needed. `demo_rest` and `rest_on_pill` feed
  their second reading `rest_ms()` later, not `REST_MS`. `sync_gate` appends ` after {n} ms`
  (from `waited`) to the logged line when the new state is `Ready(Why::Rest)`. The demo step
  mirrors `delay`: parse `restdelay <ms>`, and in `input.rs` apply
  `SettingChange::Rest(RestDelay::nearest(i64::from(ms)))`.
- [x] **Step 4: Run, expect PASS** (both commands).
- [x] **Step 5: Commit** `feat(gate): rest time from the setting` (`9523a52e`)

### Task 3: The Tıklama row in the General section

**Files:**
- Modify: `crates/plith-core/src/lang/sheet.rs` (`RowRest`, `SubRest` after `SubCollapse`,
  and in the ALL list), `crates/plith-core/src/lang/sheet/display.rs` (copy, `is_display`),
  `crates/plith-core/src/lang/sheet/fit.rs` (labels, `100, 200, 700` added to the seconds
  list), `crates/plith-core/src/sheet/general.rs`
- Test: `crates/plith-core/src/sheet/tests.rs`, `crates/plith-core/src/lang/sheet/tests.rs`

**Interfaces:**
- Consumes: `RestDelay`, `SettingChange::Rest` (Task 1).
- Produces: `SheetText::RowRest`, `SheetText::SubRest`; row index `REST_ROW: u8 = 7` (built
  above Kapanma; a new number so `COLLAPSE_ROW` 5 and `MEDIA_ROW` 6 keep theirs; Tab follows
  the drawn order, arrows go by row id).

- [x] **Step 1: Write the failing tests.** `the_rest_row_is_in_every_language` (row label
  present, a target for `SettingChange::Rest(RestDelay::Ms400)`, in all 8 languages);
  `the_rest_row_marks_the_chosen_step` (with `rest = Ms700` the `0,7 SN` word is on);
  `the_general_page_fits_in_every_language` (every node and target rect of
  `Section::General` ends at or above `SHEET_H`, all 8 languages, like
  `games_tests.rs:70`); lang tests `tr(RowRest) == "Tıklama"`,
  `tr(SubRest) == "İmleç durunca bekleme"`.
- [x] **Step 2: Run, expect failures**
  `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-core sheet`
- [x] **Step 3: Implement** `rest_row` as the twin of `collapse_row`, called before it in
  `build`. If the fit test fails in a language, stop: the row moves to the Idle section
  (spec), report before doing it.
- [x] **Step 4: Run, expect PASS**, plus the existing fit tests (`cargo test -p plith-core
  fit`).
- [x] **Step 5: Commit** `feat(sheet): rest delay row` (`32f76dce`)

### Task 4: ADR, every CI step, console measurement

**Files:**
- Create: `docs/decisions/0038-rest-delay-is-a-setting.md`,
  `docs/quality/2026-12-DD-rest-delay-console.md`
- Modify: `docs/decisions/0032-*.md` (status line: "amended by 0038"), `docs/STATUS.md`

- [x] **Step 1: ADR 0038**: context (Berke 2026-12-15), decision (the steps, default, no 0
  step and why, the key, the gate reads it per reading), consequences (a 100 ms rest lets
  fewer stray clicks through; ADR 0032's consequences that name 200 ms now mean the chosen
  value). 0032 keeps its text, gets the amended note.
- [x] **Step 2: Every CI step locally** (fmt, clippy `-D warnings`, full tests through
  heavy-run, `node scripts/structure-check.mjs`, deps). All green.
- [x] **Step 3: Console runs** (motion half done 2026-12-15; by hand 200 and 100 done; 400, 700 and the reopen moved to the console list on 2026-12-29, Berke's call) (Berke present, `query session` shows console, Warp
  minimized): release build, four `gate` demo runs, each preceded by `restdelay 100|200|400|700`
  in a script copy. Bar: 240 fps, 0 to 1 hitches per motion. Then by hand per step: Berke
  rests on the pill a few times; the log's `ready (rest) after N ms` lines give rest start
  (pointer still within 4 DIP) to ready, expected step plus 0 to about 25 ms. Record both halves in the quality file, and the
  settings row seen working (click a step, it saves, reopen shows it).
- [x] **Step 4: STATUS**: rewrite "Next" (film mode, quiet dot), add the rest delay to "Now",
  ADR 0038 into recent decisions; plan moves to `plans/done/` with the honest banner.
- [x] **Step 5: Commit** `docs: rest delay setting, ADR 0038` (ask Berke first, then merge). (`46fb5807`, merged as PR #14 `172e37a2`)
