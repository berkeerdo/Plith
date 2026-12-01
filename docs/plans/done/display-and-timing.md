# Display choice and timing settings Implementation Plan

> **Done, merged as `070601f` on 2026-12-01.** A ticked box means the step was taken, not that
> nothing deviated. Deviations, rulings and deferred minors are in `journal/2026-12.md`; the
> console record is `quality/2026-12-01-display-and-timing.md`. Task 7 Step 5 (a second
> monitor) stays open until one is connected.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The user picks the monitor for the island and the OSD, the collapse delay and the OSD
hold time; all three apply live and survive a restart.

**Architecture:** Pure choices, snapping and setting keys in `plith-core`; a new Windows crate
`plith-monitor` lists monitors and resolves a stored device path for both exes; protocol v3
carries `Prefs` to the UIAccess helper, which resolves the path itself.

**Tech Stack:** Rust 2024, `windows` 0.62.2 (`Win32_Devices_Display`: `GetDisplayConfigBufferSizes`,
`QueryDisplayConfig`, `DisplayConfigGetDeviceInfo`; check with context7 before use).

**Spec:** `docs/specs/2026-11-30-display-and-timing-design.md`, with its "Builder check
(2026-12-01)" section, which binds this plan. Facts with file:line:
`C:\Users\listl\AppData\Local\Temp\claude\0a0194b114ae9939\8b6ab842-85bc-4d18-b3d3-555b297deb25\scratchpad\display-builder-check.md`
(scratch copy; the spec section is the durable record).

## Global Constraints
- Limits: 500 source (non-blank), 150 entry, 800 test, 80 per function. `settings.rs` has 30
  lines of room, `plith/src/app.rs` 50: new code goes into submodules.
- Copy in eight languages (ADR 0015). Monitor names come from Windows: invariant case, as shown.
- Choices: Kapanma `0,4 / 1 / 2 / 5` s (default 0.4), Ekranda kalma `1,5 / 3 / 5` s (default 1.5),
  Ekran `Birincil ekran` (default, empty path) or a connected monitor.
- A gone monitor is never erased; the island and the OSD fall back to primary.
- No em dash anywhere. English code and docs; Turkish only in UI strings.
- Builds and full tests via `node ~/.claude/bin/heavy-run.mjs -- <cmd>`. Never move the mouse.
- Work in a worktree on `feature/display-timing`; commits there are asked once per task batch.

## Review Focus
1. **Helper restarted while a monitor is chosen** (supervisor relaunch): the OSD must come back on
   the chosen monitor with the chosen hold. Test: Task 3 `prefs_survive_a_reconnect`.
2. **Chosen monitor unplugged, then the app restarted**: the island starts on primary, the row
   still shows the name with `(bağlı değil)`, the file keeps the path. Test: Task 1
   `a_gone_monitor_keeps_its_path_and_falls_back`, Task 6 row test.
3. **Two monitors with the same friendly name**: both listed and distinguishable. Test: Task 1
   `same_names_are_numbered`.
4. **A hand-edited file value off the list** (`display.collapse_ms=700`): snaps, no warning loop,
   saved back snapped. Test: Task 1 `off_list_values_snap_on_read`.
5. **Collapse delay changed while a collapse is pending**: the pending timer keeps its old
   deadline or uses the new one, never fires twice. Test: Task 2
   `a_changed_delay_applies_to_the_next_leave`.

---

### Task 1: Core: keys, choices and the monitor choice

**Files:**
- Create: `crates/plith-core/src/settings/display.rs`, `crates/plith-core/src/settings/display/tests.rs`
- Create: `crates/plith-core/src/monitor_choice.rs`, `crates/plith-core/src/monitor_choice/tests.rs`
- Modify: `crates/plith-core/src/settings.rs` (field, default, `apply_prefixed` delegation,
  `serialize` line, `pub mod display;`: about 5 lines), `crates/plith-core/src/settings/change.rs`,
  `crates/plith-core/src/lib.rs`

**Interfaces:**
- Produces:
  - `enum CollapseDelay { #[default] Ms400, S1, S2, S5 }` with `ms(self) -> u32`,
    `secs(self) -> f64`, `nearest(ms: i64) -> Self`, `ALL: [Self; 4]`.
  - `enum OsdHold { #[default] Ms1500, S3, S5 }` with `ms(self) -> u16`, `nearest(ms: i64) -> Self`,
    `ALL: [Self; 3]`.
  - `struct DisplayPrefs { monitor_path: String, monitor_name: String, collapse: CollapseDelay, osd_hold: OsdHold }`
    (Default), field `Settings.display`.
  - Keys `display.monitor`, `display.monitor_name`, `display.collapse_ms`, `display.osd_hold_ms`,
    via `display::apply(&mut DisplayPrefs, key, value) -> Option<bool>` and
    `display::lines(&DisplayPrefs) -> String` (the `parity.rs` pattern). Off-list numbers snap
    and return `Some(true)`.
  - `SettingChange::Monitor { path: String, name: String }`, `SettingChange::Collapse(CollapseDelay)`,
    `SettingChange::OsdHold(OsdHold)`; `Effects` gains `display: bool`, `collapse: bool`,
    `osd_prefs: bool`. Monitor sets `display` and `osd_prefs`; OsdHold sets `osd_prefs`;
    Collapse sets `collapse`.
  - `monitor_choice.rs`: `struct MonitorEntry { path: String, name: String, primary: bool }`;
    `fn shown_names(entries: &[MonitorEntry]) -> Vec<String>` (empty name -> `Ekran n` style
    fallback passed in as a word; equal names get ` 2`, ` 3` in list order);
    `enum Resolved { Primary, Chosen(usize), Gone }` and
    `fn resolve(stored: &str, entries: &[MonitorEntry]) -> Resolved` (empty -> Primary; match by
    path, case-insensitive ASCII; none -> Gone).

- [x] **Step 1: Write the failing tests**: `delays_round_trip_through_the_file`,
  `off_list_values_snap_on_read` (nearest by distance, ties go up: collapse `700 -> S1`,
  `450 -> Ms400`, `-5 -> Ms400`; hold `2400 -> S3`, `99999 -> S5`), `defaults_write_no_display_lines_change`
  (a default `Settings` serializes the four keys with defaults), `a_gone_monitor_keeps_its_path_and_falls_back`
  (`resolve("\\\\?\\DISPLAY#X", &[])` is `Gone`, the path stays in `DisplayPrefs` after a
  round trip), `same_names_are_numbered` (`["DELL", "DELL", ""]` -> `["DELL", "DELL 2", "Ekran 3"]`),
  `each_change_reports_its_effect` (the three `SettingChange` variants give the flags above).
- [x] **Step 2:** Run `cargo test -p plith-core display` and `monitor_choice`: FAIL (missing items).
- [x] **Step 3:** Implement as in Interfaces.
- [x] **Step 4:** Run `cargo test -p plith-core`: PASS.
- [x] **Step 5:** `node scripts/structure-check.mjs`: 0 violations. Commit
  `feat(core): display and timing settings`.

### Task 2: Collapse delay from the setting

**Files:**
- Modify: `crates/plith-core/src/input.rs:117-150`, `crates/plith-core/src/input/tests.rs:125-144`
- Modify: `crates/plith/src/app/input.rs:7,14-17,145,167-186`

**Interfaces:**
- Consumes: `CollapseDelay::secs`, `Settings.display.collapse`.
- Produces: `CollapseTimer::remaining(&self, now_s: f64, delay_s: f64) -> Option<f64>`,
  `CollapseTimer::due(&self, now_s: f64, delay_s: f64) -> bool`; `COLLAPSE_DELAY_S` stays as the
  default; `App::collapse_ms(&self) -> u32` replaces `COLLAPSE_MS`.

- [x] **Step 1: Tests:** existing tests pass `COLLAPSE_DELAY_S`; new `a_five_second_delay_waits_five_seconds`
  (`leave(1.0)`, `due(5.9, 5.0)` false, `due(6.0, 5.0)` true, `remaining(3.0, 5.0) == Some(3.0)`)
  and `a_changed_delay_applies_to_the_next_leave` (in `plith/src/app/input` tests if a harness
  exists there, else core: the remaining time is computed from the delay passed at the tick, and
  a tick after `due` returns no second fire).
- [x] **Step 2:** FAIL (arity). **Step 3:** Implement; the timer arm and the re-arm both use
  `collapse_ms()`; fix the stale "0.4 s" comment at `:174`. The demo driver gets a verb `leave`
  that runs `on_leave` exactly as a pointer leave does (needed to time each delay without the mouse).
- [x] **Step 4:** `cargo test -p plith-core -p plith`: PASS. **Step 5:** Commit
  `feat(input): collapse delay from settings`.

### Task 3: Protocol v3 with `Prefs`

**Files:**
- Modify: `crates/plith-ipc/src/message.rs`, `crates/plith-ipc/src/message/tests.rs`,
  `crates/plith-ipc/src/client.rs` (connect at `:375-400`, `OsdLink`), `crates/plith-ipc/src/server.rs`
  (read buffer follows `MAX_MESSAGE`), `crates/plith-ipc/README.md`
- Create: `crates/plith-ipc/tests/prefs.rs` (`tests/pipe.rs` has 170 lines of room only)

**Interfaces:**
- Produces: `PROTOCOL_VERSION = 3`; `KIND_PREFS = 6`; `Message::Prefs { display: String, hold_ms: u16 }`;
  `MAX_PREFS_PATH = 255` bytes; `MAX_MESSAGE = 272`; wire: `P O 3 6 len path hold_lo hold_hi`;
  `EncodeError::PathTooLong`. `OsdLink::set_prefs(&self, display: String, hold_ms: u16) -> Result<(), EncodeError>`:
  stored in its own cell (not the latest-wins slot), written once now and again after every
  admitted `Hello`.

- [x] **Step 1: Tests:** `prefs_round_trips` (empty path and a 128-character path),
  `prefs_wire_bytes_are_exact`, `a_version_2_frame_is_rejected` (fatal), `a_256_byte_path_is_refused`
  (encode error), `a_level_after_prefs_does_not_drop_it` and `prefs_survive_a_reconnect`
  (integration, new file: server sees `Hello`, `Prefs`; drop the server, start a new one, it sees
  `Hello`, `Prefs` again). Re-read `tests/pipe.rs:424` for a hard-coded version byte.
- [x] **Step 2:** FAIL. **Step 3:** Implement. `describe` in `plith-osd/src/app.rs:192` and
  `OsdModel::apply` stop compiling: add a log-only arm now, behaviour in Task 5.
- [x] **Step 4:** `cargo test -p plith-ipc`: PASS; `cargo build --workspace` green.
- [x] **Step 5:** ADR `docs/decisions/0026-protocol-v3-and-monitor-identity.md`
  (Prefs, the 272 bound, device path as identity, v2 helpers refused, setup ships both).
  Commit `feat(ipc): protocol v3 with prefs`.

### Task 4: `plith-monitor` crate

**Files:**
- Create: `crates/plith-monitor/{Cargo.toml,README.md,src/lib.rs,src/list.rs,src/info.rs,examples/list_monitors.rs}`
- Modify: workspace `Cargo.toml` (`plith-monitor` in `[workspace.dependencies]`),
  `crates/plith-shell/src/monitor.rs` (moves out; `plith-shell/src/lib.rs:20` re-exports),
  `crates/plith-shell/Cargo.toml`, `crates/plith-osd/Cargo.toml`

**Interfaces:**
- Consumes: `plith_core::monitor_choice::{MonitorEntry, Resolved, resolve}`.
- Produces: `MonitorInfo` (moved unchanged, plus `device: String` the GDI name);
  `primary_monitor() -> MonitorInfo`; `monitor_info(hmon: isize) -> MonitorInfo`;
  `list() -> Vec<(MonitorEntry, String)>` (entry plus its GDI source name, from
  `QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS)`, target name and source name per path; a cloned
  pair lists the target once); `monitor_for(path: &str) -> (MonitorInfo, Resolved)` (primary on
  `Primary`, `Gone`, any API failure and in an RDP session); `is_remote_session()` moves too.

- [x] **Step 1: Tests:** pure seams only (the dedupe of cloned targets as a function over plain
  records; a UTF-16 name to `String` helper with an unterminated buffer). Windows calls are
  covered by the example run.
- [x] **Step 2-4:** FAIL, implement, PASS. Then run `cargo run -p plith-monitor --example list_monitors`
  on this PC: expect one entry, primary, GDI `\\.\DISPLAY2`, a `\\?\DISPLAY#...` path, 2560x1440.
  Paste the output into the task notes.
- [x] **Step 5:** `cargo clippy --workspace --all-targets -- -D warnings` (heavy-run). Commit
  `feat(monitor): monitor list and resolver`.

### Task 5: The island and the helper follow the choice

**Files:**
- Modify: `crates/plith/src/app.rs:108` (pre-read via a new `crates/plith/src/app/display_side.rs`),
  `crates/plith-shell/src/window/display.rs`, `crates/plith-shell/src/window/state.rs`,
  `crates/plith/src/app/state/live.rs:142-188`, `crates/plith/src/osd.rs`,
  `crates/plith-shell/src/sheet_window.rs:149` (current monitor), `crates/plith-core/src/display.rs:11` (doc)
- Modify: `crates/plith-osd/src/app.rs` (`relayout`, `Served`), `crates/plith-osd/src/band.rs`
  (`primary_monitor`, `refresh_hz` go; use `plith-monitor`), `crates/plith-osd/src/render.rs`
  (`Event::Relayout` carries hz, reopens the clock when it changes), `crates/plith-osd/src/model.rs`
  (+ tests)

**Interfaces:**
- Consumes: Tasks 1, 3, 4.
- Produces: `Shell::set_monitor_choice(&self, path: String)` (stores, posts `WM_APP_RELAYOUT`);
  `on_relayout` resolves through `monitor_for`; `OsdModel::set_hold(&mut self, ms: u16)` (snaps,
  does not re-arm a pending hide); the helper keeps the path in a shared cell and posts its own
  relayout on `Prefs` (`Served` gets the window handle as `isize`).
- Log lines: island `display: <name> (chosen|primary|gone, on primary)` on start and every
  resolve; helper `osd prefs: display <name or primary>, hold <ms>` and `osd hide after <ms> ms`.

- [x] **Step 1: Tests:** `set_hold_snaps_and_keeps_a_pending_hide` (model);
  `hold_three_seconds_hides_at_three` (model, `show` at 10.0 then `tick(12.9)` visible, `13.0`
  hidden); `start_reads_the_display_key_before_the_shell` (pure pre-read of a settings text).
- [x] **Step 2-4:** FAIL, implement, PASS (`cargo test --workspace` via heavy-run).
  `plith-osd/src/app.rs::run` stays under 80 lines (measure).
- [x] **Step 5:** Commit `feat(display): island and osd follow the choice`.

### Task 6: Settings rows and copy

**Files:**
- Create: `crates/plith-core/src/sheet/display_row.rs` (copy of `sheet/pin_row.rs`, row index 4 in General)
- Modify: `crates/plith-core/src/sheet/general.rs` (Kapanma choice row, index 5),
  `crates/plith-core/src/sheet/osd.rs` (Ekranda kalma, index 3), `crates/plith-core/src/sheet.rs:140`
  (`monitors: Vec<MonitorRow>`), `crates/plith/src/app/state/sheet.rs:388-404` (`monitor_rows()`),
  `crates/plith/src/app/state/shown.rs:24,39`, `crates/plith-core/src/lang/sheet.rs` (+ `ALL` length,
  `is_caption`), `lang/sheet/{tr,en,de,es,fr,it,pl,pt}.rs`, `lang/sheet/fit.rs`
- Refresh: `App::on_display_changed` refreshes the sheet so a plugged monitor appears.

**Interfaces:**
- Keys: `RowDisplay`, `SubDisplay`, `WordPrimaryDisplay`, `WordDisplayN` (the "Ekran" fallback
  word), `RowCollapse`, `SubCollapse`, `RowOsdHold`, `SubOsdHold`, `UnitSeconds`.
  Turkish: `Ekran` / `Ada ve OSD bu ekranda` / `Birincil ekran` / `Ekran` / `Kapanma` /
  `İmleç ayrılınca bekleme` / `Ekranda kalma` / `Değişiklikten sonra` / `sn`. Option labels:
  number with the language's decimal separator (`0,4` everywhere except en `0.4`) plus the unit.
- Gone entry: `<name> (<OutputAbsent>)`, as the pin row.

- [x] **Step 1: Tests:** row tests next to the pin row tests: `display_row_lists_primary_first`,
  `a_gone_monitor_shows_absent`, `collapse_row_selects_the_saved_delay`, `osd_hold_row_has_three`;
  the existing `every_sheet_text_in_every_language`, `turkish_copy_exact` (add the Turkish lines),
  `captions_are_upper`, and the fit budget cover the copy.
- [x] **Step 2-4:** FAIL, implement, PASS.
- [x] **Step 5:** Offscreen render of the General and Osd sections at 1x and 2x (the existing
  sheet render example); inspect: no clipping, the 6-row General ends above `SHEET_H`. Commit
  `feat(settings): display, collapse and hold rows`.

### Task 7: Verify, install, measure

- [x] **Step 1:** Full gates via heavy-run: `cargo test --workspace` (count from the run),
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`,
  `node scripts/structure-check.mjs`.
- [x] **Step 2:** Code review (`superpowers:requesting-code-review`), whole branch.
- [x] **Step 3:** The helper is v3 now: install both exes with the setup build (or
  `install-osd.ps1` under sudo), Berke's yes first. Check the log for `osd prefs:` after start.
- [x] **Step 4: Console, inside heavy-run** (`query session` shows `>console`): demo
  `leave` with each delay, time from the log (expected 0.4, 1, 2, 5 s, within 1 frame);
  change the volume with each hold, time `osd hide after` (1.5, 3, 5 s); a theme demo after a
  relayout, motion lines in the bar (240 fps, 0 to 1 hitches). Record in
  `docs/quality/2026-12-xx-display-and-timing.md`.
- [ ] **Step 5:** Owed until a second monitor is connected: the island and the OSD on it, unplug
  and replug, a move without a hitch. Write it in the record and STATUS.
- [x] **Step 6:** Ask Berke: merge, push, then 0.4.1 carries it with the Şerit tape.
