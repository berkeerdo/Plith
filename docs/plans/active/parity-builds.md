# Parity builds, part A (pin and hotkeys) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Windows output pin for the volume display and three global hotkeys (summon, brighter,
dimmer) with a brightness step, set in the settings window and imported from WPF `config.ini`.

**Architecture:** Pure combination and settings logic in `plith-core` (tested); `RegisterHotKey`
on the existing `Plith.Notch` window in `plith-shell`, surfacing `ShellEvent::Hotkey`; the app
routes presses to `expand()` / `collapse_now()` and `Services::set_brightness`, and passes the
pin to the endpoint service. Part B (output picker) gets its own plan after the console probe.

**Tech Stack:** Rust 2024, `windows` crate (workspace pin; check `RegisterHotKey`,
`UnregisterHotKey`, `GetKeyNameTextW`, `MapVirtualKeyW` with context7 before use).

**Spec:** `docs/specs/2026-11-29-parity-builds-design.md` (part A). Read it first.

## Global Constraints
- Code, comments, test names in English; UI strings in all eight languages (ADR 0015), Turkish
  upper-case rule for Turkish labels.
- No em dash anywhere. Limits: 500 source, 800 test, 80 per function, `src/foo.rs` +
  `src/foo/bar.rs`, never `mod.rs`.
- No Windows code in `plith-core`.
- Defaults: all three hotkeys unbound, `brightness_step=10`, `output_pin=` empty.
- Step choices exactly 5, 10, 20. Summon uses `MOD_NOREPEAT`; brighter and dimmer repeat.
- A combination needs at least one of Ctrl, Alt, Shift, Win plus one non-modifier key.
- Hotkey ids: 1 summon, 2 brighter, 3 dimmer.
- Never move the mouse from a script. Builds and full test runs through
  `node ~/.claude/bin/heavy-run.mjs -- <cmd>`; full suites prefer the office VM (skill
  `server-ofis`).
- Work on branch `feature/parity-builds` in a worktree; commits there need no ask (project
  rule), merge to main is asked.

## Sizes before the change (non-blank lines)
`plith-core/src/settings.rs` 461, `settings/change.rs` 112, `settings/wpf.rs` 75,
`sheet.rs` 241, `sheet/controls.rs` 403, `plith-shell/src/window.rs` 402,
`sheet_window/proc.rs` 352, `plith/src/app/state.rs` 322, `app/input.rs` 248,
`app/state/live.rs` 195, `plith/src/model.rs` 146. Each may grow only by its wiring lines (an
arm, a `mod`, a call); every body goes in the new files named below. `settings.rs` must end
under 480.

## Review Focus
1. Recording a combination that is already bound fires the hotkey instead of recording it:
   suspend must happen before the first key reaches the sheet (Task 7 test
   `arming_suspends_hotkeys`).
2. A pinned device unplugged then replugged: the pin must survive and re-attach, not be erased
   on the first snapshot without it (Task 5 test `pin_kept_while_device_absent`).
3. Holding the brighter key at 100 keeps writing 100: no write when the step leaves the level
   unchanged (Task 5 test `brighter_at_full_writes_nothing`).
4. A hand-edited `settings.ini` with `hotkey_summon=ctrl` or `hotkey_summon=q`: reported as a
   bad line, stays unbound, never registers a bare key (Task 2 test `bare_key_line_rejected`).
5. Alt combinations while recording open the system menu or menu mode (Alt+Space, F10): eaten
   only while armed (Task 8 manual check, step list).

---

### Task 1: Combination model

**Files:**
- Create: `crates/plith-core/src/hotkey.rs`, `crates/plith-core/src/hotkey/names.rs`
  (the key name table), `crates/plith-core/src/hotkey/tests.rs`
- Modify: `crates/plith-core/src/lib.rs` (one `pub mod hotkey;`)

**Interfaces:**
- Produces:
  - `pub struct Mods(u8)` with consts `ALT = 1, CTRL = 2, SHIFT = 4, WIN = 8` (the
    `RegisterHotKey` bits), `fn bits(self) -> u32`, `fn is_empty(self) -> bool`,
    `BitOr`.
  - `pub struct Hotkey { pub mods: Mods, pub vk: u16 }` (`Copy, Eq, Debug`).
  - `pub enum HotkeyId { Summon = 1, Brighter = 2, Dimmer = 3 }`, `HotkeyId::ALL`,
    `fn from_raw(i32) -> Option<HotkeyId>`.
  - `Hotkey::new(mods, vk) -> Option<Hotkey>` (refuses empty mods and modifier vks
    0x10-0x12, 0x5B, 0x5C, 0xA0-0xA5).
  - `Hotkey::parse(&str) -> Option<Hotkey>`; `Hotkey::to_text(self) -> String`
    (order `ctrl+alt+shift+win+key`, lower case).
  - `Hotkey::from_wpf(mods: u32, vk: i32) -> Option<Hotkey>`.
  - `Hotkey::fallback_label(self) -> String` (`Ctrl+Alt+B`, `Win+F9`, `Ctrl+Num +`).

- [x] **Step 1: Write the failing tests** in `hotkey/tests.rs`:
```rust
#[test] fn parse_round_trips() {
    for text in ["ctrl+alt+b", "win+shift+f9", "ctrl+num+", "alt+f24", "ctrl+7", "shift+up"] {
        assert_eq!(Hotkey::parse(text).unwrap().to_text(), text);
    }
}
#[test] fn parse_ignores_case_and_order() {
    assert_eq!(Hotkey::parse("ALT+Ctrl+B"), Hotkey::parse("ctrl+alt+b"));
}
#[test] fn parse_rejects_bare_and_modifier_only() {
    for text in ["b", "ctrl", "ctrl+shift", "ctrl+nosuchkey", "", "ctrl++"] {
        assert_eq!(Hotkey::parse(text), None, "{text}");
    }
}
#[test] fn from_wpf_maps_bits_and_vk() {
    let k = Hotkey::from_wpf(2 | 1, 0x42).unwrap();
    assert_eq!(k.to_text(), "ctrl+alt+b");
    assert_eq!(Hotkey::from_wpf(0, 0x42), None);
    assert_eq!(Hotkey::from_wpf(2, 0), None);
    assert_eq!(Hotkey::from_wpf(2, 300), None);
}
#[test] fn fallback_label_reads_like_windows() {
    assert_eq!(Hotkey::parse("ctrl+alt+b").unwrap().fallback_label(), "Ctrl+Alt+B");
    assert_eq!(Hotkey::parse("ctrl+num+").unwrap().fallback_label(), "Ctrl+Num +");
}
#[test] fn ids_round_trip() {
    for id in HotkeyId::ALL { assert_eq!(HotkeyId::from_raw(id as i32), Some(id)); }
    assert_eq!(HotkeyId::from_raw(0), None);
}
```
- [x] **Step 2: Run** `cargo test -p plith-core hotkey` and see it fail to compile.
- [x] **Step 3: Implement** in `hotkey.rs`; `names.rs` holds one `const KEYS: &[(u16, &str,
  &str)]` (vk, settings name, label) for A-Z, 0-9, F1-F24, arrows, Home/End/PgUp/PgDn,
  Insert/Delete, Space, numpad 0-9 and `num+ num- num* num/ num.`, `;`-style OEM keys as
  `oem1`..; `+` as a key name exists only as `num+` (the separator is `+`).
- [x] **Step 4: Run** `cargo test -p plith-core hotkey`: PASS.
- [x] **Step 5: Commit** `feat(core): hotkey combination model`.

### Task 2: Settings keys and changes

**Files:**
- Create: `crates/plith-core/src/settings/parity.rs`, `crates/plith-core/src/settings/parity/tests.rs`
- Modify: `settings.rs` (field `parity: Parity`, default, one delegating line in `apply`'s `_`
  arm, one `{}` in `serialize`, `pub mod parity;`), `settings/change.rs` (variants, arms,
  flags)

**Interfaces:**
- Consumes: `Hotkey`, `HotkeyId` (Task 1).
- Produces:
  - `pub enum BrightnessStep { Five, Ten, Twenty }` (default `Ten`), `fn percent(self) -> u8`,
    `fn nearest(percent: i32) -> BrightnessStep` (ties go up: 7 and 8 give Ten, 15 gives
    Twenty, 1 gives Five, 50 gives Twenty).
  - `pub struct Parity { pub pin_id: String, pub pin_name: String, pub summon:
    Option<Hotkey>, pub brighter: Option<Hotkey>, pub dimmer: Option<Hotkey>, pub step:
    BrightnessStep }` (`Default`), `fn hotkey(&self, HotkeyId) -> Option<Hotkey>`.
  - `pub(super) fn apply(p: &mut Parity, key: &str, value: &str) -> Option<bool>` (`None` for
    a key it does not own) for `output_pin`, `output_pin_name`, `hotkey_summon`,
    `hotkey_brighter`, `hotkey_dimmer`, `brightness_step` (`5`, `10`, `20`).
  - `pub(super) fn lines(p: &Parity) -> String` (six lines, fixed order, written after
    `theme` picks and before `update_check`).
  - `SettingChange::Pin { id: String, name: String }` (empty id: default),
    `SettingChange::Hotkey(HotkeyId, Option<Hotkey>)`, `SettingChange::Step(BrightnessStep)`.
  - `Effects { hotkeys: bool, pin: bool, .. }`. `Hotkey(id, Some(k))` where another id holds
    `k` clears that other id (spec: newer commit wins).

- [x] **Step 1: Write the failing tests** in `parity/tests.rs` and `change/tests.rs`:
  `defaults_are_unbound_and_ten` (parse of empty text gives `Parity::default()`, step 10);
  `round_trip_all_six_keys` (serialize then parse equals);
  `bare_key_line_rejected` (`hotkey_summon=q` is reported as a problem, `summon` stays
  `None`); `empty_value_unbinds` (`hotkey_dimmer=` gives `None`, no problem);
  `bad_step_rejected` (`brightness_step=7` is a problem, step stays Ten);
  `nearest_snaps` (the five values above);
  `hotkey_change_sets_flag` (`Effects::hotkeys` true, `pin` false);
  `same_combo_moves_to_newer_row` (bind summon `ctrl+alt+b`, then brighter the same: summon
  `None`, brighter `Some`); `pin_change_sets_flag`; `unchanged_value_sets_nothing`.
- [x] **Step 2: Run** `cargo test -p plith-core settings`: FAIL.
- [x] **Step 3: Implement** `parity.rs`, wire `settings.rs` and `change.rs`.
- [x] **Step 4: Run** `cargo test -p plith-core settings` and `node scripts/structure-check.mjs`:
  PASS, `settings.rs` under 480 non-blank.
- [x] **Step 5: Commit** `feat(core): pin and hotkey settings`.

### Task 3: WPF import

**Files:**
- Modify: `crates/plith-core/src/settings/wpf.rs`, `crates/plith-core/src/settings/wpf/tests.rs`

**Interfaces:**
- Consumes: `Hotkey::from_wpf`, `BrightnessStep::nearest`, `Parity`.
- Produces: `import` also reads `[Audio] MonitoredWindowsEndpointId` (to `pin_id`, `pin_name`
  stays empty), `[Osd] SummonHotkeyMods/SummonHotkeyKey`, `[Brightness]
  BrightnessUpHotkeyMods/Key`, `BrightnessDownHotkeyMods/Key`, `BrightnessStepPercent`. Each
  taken key adds 1 to `taken` (a pair counts once). If two imported combinations are equal,
  the later of summon, brighter, dimmer wins.

- [x] **Step 1: Failing tests:** `imports_pin_hotkeys_and_step` (a config with all of them:
  `pin_id` set, three combos, step 20 from `BrightnessStepPercent=25`, `taken` grows by 5);
  `zero_mods_stay_unbound`; `step_out_of_range_snaps` (`0` and `90` give Five and Twenty);
  `legacy_summon_enum_ignored` (`SummonHotkey=CtrlAltV` alone takes nothing; the WPF
  migration was a WPF concern).
- [x] **Step 2: Run** `cargo test -p plith-core wpf`: FAIL.
- [x] **Step 3: Implement**, keeping `wpf.rs` under 150 by putting the new section parsing in
  a helper `fn take_parity(..)` in the same file.
- [x] **Step 4: Run** `cargo test -p plith-core wpf`: PASS.
- [x] **Step 5: Commit** `feat(core): import pin and hotkeys from wpf`.

### Task 4: Shell registration

**Files:**
- Create: `crates/plith-shell/src/hotkeys.rs`, `crates/plith-shell/tests/hotkeys.rs`
- Modify: `crates/plith-shell/src/window.rs` (one `WM_HOTKEY if is_visual` arm),
  `crates/plith-shell/src/window/event.rs` (`ShellEvent::Hotkey(HotkeyId)`),
  `crates/plith-shell/src/lib.rs`

**Interfaces:**
- Consumes: `Hotkey`, `HotkeyId`.
- Produces:
  - `pub enum Bound { Ok, Unbound, Taken, Failed(u32) }`.
  - `pub struct Hotkeys { hwnd: HWND, last: [Option<Hotkey>; 3], suspended: bool }` with
    `fn new(hwnd) -> Self`, `fn apply(&mut self, set: [(HotkeyId, Option<Hotkey>); 3]) ->
    [(HotkeyId, Bound); 3]`, `fn suspend(&mut self)`, `fn resume(&mut self) -> [(HotkeyId,
    Bound); 3]`, `Drop` unregisters all.
  - `pub fn key_label(k: Hotkey) -> String`: `GetKeyNameTextW` per part, falling back to
    `Hotkey::fallback_label`.
  - The notch window handle is reachable for `Hotkeys::new` the way the tray reaches it
    (`Inner.visual`); expose `Shell::notch_hwnd()` if no accessor exists.

- [x] **Step 1: Failing integration test** in `tests/hotkeys.rs`, on its own message window:
  `register_then_taken_then_free` (first `Hotkeys` binds `ctrl+alt+shift+f24` as `Ok`; a second
  `Hotkeys` on another window gets `Taken` for the same combo; after the first drops, the second
  `resume()` gives `Ok`); `suspend_unregisters` (after `suspend`, a third instance can bind it);
  `none_is_unbound`. F24 with three modifiers is never pressed by a person.
- [x] **Step 2: Run** `cargo test -p plith-shell --test hotkeys`: FAIL.
- [x] **Step 3: Implement**; `apply` unregisters each id then registers it (`MOD_NOREPEAT`
  added for `Summon` only); 1409 maps to `Taken`. `WM_HOTKEY`: `HotkeyId::from_raw(wparam)`,
  emit `ShellEvent::Hotkey(id)`, return `Some(LRESULT(0))`.
- [x] **Step 4: Run** the test: PASS; `cargo clippy -p plith-shell -- -D warnings` clean.
- [x] **Step 5: Commit** `feat(shell): register global hotkeys`.

### Task 5: App wiring (pin, summon, brightness)

**Files:**
- Create: `crates/plith/src/app/hotkeys.rs`, `crates/plith/src/app/hotkeys/tests.rs`
- Modify: `app/state.rs` (one arm `ShellEvent::Hotkey(id) => self.on_hotkey(id)`, a field
  `hotkeys: Option<Hotkeys>` and `bound: [(HotkeyId, Bound); 3]`), `app/state/live.rs` (two
  flag checks calling `self.apply_hotkeys()` / `self.apply_pin()`), `services.rs` and
  `services/fixture.rs` (trait method `fn set_output_pin(&mut self, id: Option<String>)`
  calling `EndpointService::set_pin`; the fixture records it), the start path that creates
  services (pin set before `start()`), the start path after the notch window exists
  (`apply_hotkeys`).

**Interfaces:**
- Consumes: `Hotkeys`, `Bound`, `ShellEvent::Hotkey`, `Parity`, `step_level` (the app may
  reimplement the one-line saturating add in core if `plith-system` is not a dependency of the
  tested module).
- Produces: `App::on_hotkey(&mut self, id: HotkeyId)`, `App::apply_hotkeys(&mut self)`,
  `App::apply_pin(&mut self)`, `App::bound(&self) -> [(HotkeyId, Bound); 3]`,
  `App::suspend_hotkeys(&mut self)`, `App::resume_hotkeys(&mut self)`.
  Summon: suppressed (`scene.suppression` any of display_off, locked, fullscreen) does
  nothing; expanded calls `collapse_now()`; otherwise `expand()`. Brighter/Dimmer: level from
  `SystemFacts.brightness` (the `osd::reading` number), `step_level(level, ±step)`, write only
  when the result differs. Log lines: `hotkeys: summon=ctrl+alt+b ok brighter=- unbound
  dimmer=win+f9 taken`, `hotkey: summon`, `hotkey: brighter 40 -> 50`, once per run
  `hotkey: no brightness device`.

- [x] **Step 1: Failing tests** with the services fixture: `summon_opens_from_rest`,
  `summon_collapses_when_open`, `summon_ignored_while_fullscreen`,
  `brighter_steps_by_setting` (level 40, step 10: write 50), `dimmer_saturates_at_zero`
  (level 5, step 10: write 0), `brighter_at_full_writes_nothing`,
  `no_brightness_device_writes_nothing`, `pin_reaches_service_on_change` (fixture saw
  `Some(id)`, then `None` after `Pin { id: "" }`), `pin_kept_while_device_absent` (an endpoint
  snapshot without the pinned id leaves `settings.parity.pin_id` unchanged and sends no new
  `set_output_pin`).
- [x] **Step 2: Run** `cargo test -p plith app::hotkeys`: FAIL.
- [x] **Step 3: Implement** in `app/hotkeys.rs`.
- [x] **Step 4: Run** the tests: PASS; structure check clean (no wiring file over limit).
- [x] **Step 5: Commit** `feat(app): summon, brightness hotkeys and pin`.

### Task 6: Pin row in the Osd section

**Files:**
- Create: `crates/plith-core/src/sheet/pin_row.rs`, `crates/plith-core/src/sheet/pin_row/tests.rs`
- Modify: `sheet.rs` (`SheetFacts.outputs: Vec<OutputRow>`), `sheet/osd.rs` (call
  `pin_row::build` as row 2), `lang/sheet.rs` and the eight language files
  (`RowOutputPin`, `SubOutputPin`, `OutputDefault`, `OutputAbsent`), `plith/src/model.rs` or
  the sheet facts builder in `app/sheet_side.rs` (fill `outputs` from `EndpointFacts`)

**Interfaces:**
- Produces: `pub struct OutputRow { pub id: String, pub name: String }`;
  `pin_row::items(facts) -> Vec<(String, SettingChange)>`: first `OutputDefault` with
  `Pin { id: "", name: "" }`, then each output by name, then, when `pin_id` is set and not
  in `outputs`, `"{pin_name or OutputDefault} (OutputAbsent)"` selected.

- [x] **Step 1: Failing tests:** `default_first`, `outputs_listed_by_name`,
  `absent_pin_listed_and_selected` (name `Kulaklık`, gives `Kulaklık (bağlı değil)` in Turkish),
  `absent_pin_without_name` (imported pin: `Kayıtlı çıkış (bağlı değil)`), plus the existing
  `lang` fit test passing for the new strings in all eight languages.
- [x] **Step 2: Run** `cargo test -p plith-core sheet`: FAIL.
- [x] **Step 3: Implement** with the existing `dropdown` helper.
- [x] **Step 4: Run** `cargo test -p plith-core sheet` and `cargo test -p plith-core lang`: PASS.
- [x] **Step 5: Commit** `feat(sheet): output pin row`.

### Task 7: Kısayollar section and recorder control

**Files:**
- Create: `crates/plith-core/src/sheet/keys_section.rs`, `crates/plith-core/src/sheet/recorder.rs`,
  `crates/plith-core/src/sheet/recorder/tests.rs`
- Modify: `sheet.rs` (`Section::Keys` between `Osd` and `About`; `SheetView.recording:
  Option<HotkeyId>`; `SheetAction::Record(HotkeyId)`; `SheetFacts.bound: [(HotkeyId,
  BoundRow); 3]` where `pub enum BoundRow { Ok, Unbound, Taken, Failed }` lives in core),
  `sheet/keys.rs` (`SheetKey::Chord { mods: Mods, vk: u16 }`, routed to the recorder first
  while `recording` is set), the eight language files (`SectionKeys`, `RowSummon`,
  `RowBrighter`, `RowDimmer`, `RowStep`, `KeyUnbound`, `KeyPress`, `KeyTaken`, `KeyFailed`)

**Interfaces:**
- Consumes: `Hotkey`, `HotkeyId`, `Parity`, `SettingChange::Hotkey`, `SettingChange::Step`.
- Produces: `recorder::on_key(id: HotkeyId, key: &SheetKey) -> RecorderOutcome` with
  `enum RecorderOutcome { Commit(SettingChange), Clear(SettingChange), Cancel, Ignore }`;
  `KeyOutcome::Recording(bool)` telling the app to suspend (true) or resume (false). Labels in
  the section come from `SheetFacts.labels: [String; 3]` (filled by the app with
  `key_label`).

- [x] **Step 1: Failing tests:** `chord_with_mod_commits` (`Chord{CTRL|ALT, 0x42}` gives
  `Commit(Hotkey(Summon, Some(ctrl+alt+b)))`), `bare_key_ignored` (stays recording),
  `modifier_only_ignored`, `escape_cancels`, `delete_and_backspace_clear`,
  `arming_suspends_hotkeys` (`SheetAction::Record(Summon)` sets `recording` and the outcome
  carries `Recording(true)`), `commit_ends_recording` (`Recording(false)`),
  `focus_loss_cancels`, `taken_row_shows_status` (built page holds `KeyTaken` text for a
  `Taken` row), `step_choice_offers_three` (5, 10, 20, current marked).
- [x] **Step 2: Run** `cargo test -p plith-core sheet`: FAIL.
- [x] **Step 3: Implement**; the recorder row draws like a `button` row (label right-aligned,
  `KeyPress` while armed, status line under it); step uses `choice`.
- [x] **Step 4: Run** `cargo test -p plith-core`: PASS; `sheet.rs` and `controls.rs` within
  limits.
- [x] **Step 5: Commit** `feat(sheet): shortcuts section and recorder`.

### Task 8: Sheet window keys and app glue

**Files:**
- Modify: `crates/plith-shell/src/sheet_window/proc.rs` (route `WM_SYSKEYDOWN` and
  `WM_SYSCHAR`; body in a new `sheet_window/chord.rs`), `crates/plith/src/app/sheet_side.rs`
  (act on `KeyOutcome::Recording`, fill `bound` and `labels`)
- Create: `crates/plith-shell/src/sheet_window/chord.rs`

**Interfaces:**
- Consumes: `SheetKey::Chord`, `KeyOutcome::Recording`, `App::suspend_hotkeys`,
  `App::resume_hotkeys`, `App::bound`, `key_label`.
- Produces: while the sheet's recording flag is set (a `Cell<bool>` in the window state,
  set by the app through the existing sheet update path), every `WM_KEYDOWN` and
  `WM_SYSKEYDOWN` with a non-modifier vk emits `SheetKey::Chord` with the live
  `GetKeyState` of Ctrl, Alt, Shift, LWin/RWin, and `WM_SYSKEYDOWN` / `WM_SYSCHAR` return
  `Some(0)` (eaten). Esc, Delete and Backspace still come as their own `SheetKey`. When the
  flag is clear, `WM_SYSKEYDOWN` goes to `DefWindowProc` as today.

- [x] **Step 1: Failing test** in `chord.rs`: `map_chord` pure helper
  (`map_chord(vk, ctrl, alt, shift, win) -> Option<SheetKey>`): `0x42` with ctrl gives
  `Chord{CTRL, 0x42}`, `0x11` gives `None`, `0x1B` gives `Some(SheetKey::Escape)`.
- [x] **Step 2: Run** `cargo test -p plith-shell chord`: FAIL.
- [x] **Step 3: Implement** the helper, the proc arms and the app glue.
- [x] **Step 4: Run** `node ~/.claude/bin/heavy-run.mjs -- cargo test --workspace` (or the VM
  runner), `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`,
  `node scripts/structure-check.mjs`: all clean.
- [x] **Step 5: Commit** `feat(sheet): record hotkeys in the window`.

### Task 9: Measure on this PC and record

**Files:**
- Create: `docs/quality/2026-11-29-parity-builds-measured.md` (dated by the run day)
- Modify: `docs/STATUS.md`, `docs/quality/2026-11-29-parity-wpf-031.md` (verdicts to done)

- [x] **Step 1:** Release build through `heavy-run.mjs`; start with `Start-Process -Wait` (no
  mouse driving). Berke binds the rows by hand; the log must show `hotkeys: ...` with `ok`.
  (2026-11-29: rows bound through `settings.ini`, not by hand; record
  `quality/2026-11-29-parity-builds-measured.md`. Steps 2 and 3 are measured except the parts
  listed there as owed.)
- [x] **Step 2:** Summon: press opens, press closes; from Hidden look opens; with a fullscreen
  app nothing happens (log `hotkey: summon (suppressed)` with no scene change).
  (Fullscreen half 2026-11-30 with a borderless probe window, not a game.)
- [ ] **Step 3:** Recorder: arm summon and press its own combination: it records (no toggle);
  Alt+Space and F10 while armed open nothing; Esc cancels; Delete clears. For the
  taken status, bind a combination another app holds by editing `settings.ini` by hand (Plith
  closed), start Plith: the row shows `Başka bir uygulama kullanıyor`.
- [x] **Step 4:** Brightness: hold brighter; level climbs at key repeat and stops at 100 with
  no further writes in the log. Without a working WMI or DDC path here, record "unverified on
  hardware" and keep it in Open risks.
- [ ] **Step 5:** Pin a second output, switch the Windows default: the volume display stays on
  the pin; unplug the pinned device: it falls back, row shows `(bağlı değil)`; replug: back on
  the pin.
- [ ] **Step 6:** Record the results with log lines, update STATUS and the parity list; commit
  `docs: parity builds measured`.
