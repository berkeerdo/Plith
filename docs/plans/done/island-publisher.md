# Island State Publisher Implementation Plan

> A ticked box means the step was taken, not that nothing deviated.
> Deviations, deliberate omissions and decisions are in STATUS / journal.
> Done 2026-12-14: merged as `8df39711` (PR #13). Not done: the console check of lock,
> exclusive fullscreen and a runtime theme switch, and the 240 Hz motion run (the console run had
> the monitor asleep, 60 Hz); see `quality/2026-12-14-island-publisher.md`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plith publishes its island state (place, phase, situation, world, accent) in a per-user
shared mapping with a change event, for desktop-shell's bar.

**Architecture:** `plith-core::island_state` holds the value type, the 28-word wire format, the
seqlock and the derive rules (pure, tested). `plith-shell::island_publisher` owns the Win32
mapping and event. `plith`'s `App` derives the state after every shell event and writes only on
a change; `Closing` writes the exit state.

**Tech Stack:** Rust 2024, `windows` crate (workspace pin), `std::sync::atomic`.

**Spec:** `docs/specs/2026-12-13-island-state-publisher-design.md` (its decisions 1 to 14 and
the derive table are the contract). ADR 0033, 0036.

## Global Constraints
- Names: `Local\Plith.Island.<sid>` and `Local\Plith.Island.<sid>.Changed`; event auto-reset.
- `layout = 1`. Wire format: 28 `u32` words (112 bytes), offsets in Task 1; `seq` is word 1.
- Writes only on the UI thread, never per painted frame; the render thread is not touched.
- DACL: `plith_ipc::security::pipe_sddl(&sid)`; owner check against `current_user_sid()`.
- Files within limits (500 source, 80 per function), `foo.rs` + `foo/bar.rs`, no `mod.rs`.
- Every build and full test run: `node ~/.claude/bin/heavy-run.mjs -- <cmd>`, started with
  `CreateNoWindow` from the tool shell (no visible console while Berke may be gaming).
- No em dash anywhere; English code and docs; Conventional Commits, subject max 50 chars,
  message via `git commit -F <file>`; ask before commits to `main`, push and merge.
- Never move the mouse from a script; motion runs only in a console session, Warp minimized.

## Review Focus
1. Crash mid-write leaves `seq` odd; the next Plith must adopt and even it (Task 1 test
   `publish_after_odd_seq_makes_it_even`, Task 3 test `adopts_existing_mapping`).
2. Pointer samples arrive fast while the gate samples; they must not write (Task 4 test
   `pointer_events_do_not_write`).
3. A theme id of exactly 32 bytes must survive; a longer one never reaches the struct
   (`ThemeId` caps at 32) (Task 1 test `theme_id_of_32_bytes_round_trips`).
4. Lock while a game is in front: phase `Hidden`, situation `Away` (Task 1 test
   `suppression_beats_game`).
5. A reader on a different `layout` gets a clear refusal, not garbage (Task 1 test
   `read_refuses_other_layout`).

---

### Task 1: `plith-core::island_state`

**Files:**
- Create: `crates/plith-core/src/island_state.rs` (types, derive, rest rect),
  `crates/plith-core/src/island_state/wire.rs` (encode, decode, seqlock),
  `crates/plith-core/src/island_state/tests.rs`
- Modify: `crates/plith-core/src/lib.rs` (add `pub mod island_state;`)

**Interfaces:**
- Produces:
  - `pub const LAYOUT: u32 = 1; pub const WORDS: usize = 28; pub const BYTES: usize = 112;`
  - `pub const MAPPING_PREFIX: &str = "Local\\Plith.Island."; pub const EVENT_SUFFIX: &str = ".Changed";`
  - `pub fn mapping_name(sid: &str) -> String`, `pub fn event_name(sid: &str) -> String`
  - `#[repr(u8)] pub enum Phase { Collapsed = 0, Brief = 1, Expanded = 2, Hidden = 3 }`
  - `#[repr(u8)] pub enum SituationCode { Normal = 0, Game = 1, GameExclusive = 2, Fullscreen = 3, Away = 4 }`
    (unknown byte decodes to `Normal` / `Collapsed`)
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct IslandState { pub pid: u32, pub phase: Phase, pub situation: SituationCode, pub create_time: u64, pub hwnd: u64, pub monitor: u64, pub monitor_rect: [i32; 4], pub rest_rect: [i32; 4], pub theme_id: [u8; 32], pub accent_wanted: Rgb, pub flow_collapsed: Rgb }`
    (rects are left, top, right, bottom)
  - `pub struct Facts<'a> { pub pid: u32, pub create_time: u64, pub hwnd: u64, pub display: &'a Display, pub look: IdleLook, pub scene: &'a Scene, pub situation: &'a Situation, pub theme: &'a ResolvedTheme }`
  - `pub fn derive(f: &Facts) -> IslandState`
  - `pub fn exit_state(last: &IslandState) -> IslandState` (situation `Away`, `hwnd = 0`, rest kept)
  - `pub fn rest_rect_px(layout: &SurfaceLayout, shape: IslandShape) -> [i32; 4]`
  - `pub fn theme_id_bytes(id: &ThemeId) -> [u8; 32]`
  - wire: `pub fn encode(s: &IslandState) -> [u32; WORDS]` (word 1 left 0),
    `pub fn decode(w: &[u32; WORDS]) -> Option<IslandState>` (`None` unless word 0 == `LAYOUT`),
    `pub fn publish(words: &[AtomicU32; WORDS], s: &IslandState)`,
    `pub enum Read { State(IslandState), Busy, OtherLayout(u32), Empty }`,
    `pub fn read(words: &[AtomicU32; WORDS]) -> Read`
- Consumes: Task 2's `Display::monitor_rect: RectPx` and `ResolvedTheme::wanted_accent: Rgb`.
  **Run Task 2 before this task**; the numbers follow the reading order, not the build order.

Word offsets: 0 `layout`, 1 `seq`, 2 `pid`, 3 `phase | situation << 8` (upper 16 bits zero),
4-5 `create_time` (low, high), 6-7 `hwnd`, 8-9 `monitor`, 10-13 `monitor_rect`, 14-17
`rest_rect` (each `i32` as `u32` bits), 18-25 `theme_id` (little-endian bytes), 26
`accent_wanted` (`r | g << 8 | b << 16`), 27 `flow_collapsed` (same).

Seqlock (the algorithm the signatures do not fix):
```text
publish: s = seq.load(Relaxed); if s odd { s += 1 }
         seq.store(s + 1, Relaxed); fence(Release)
         store words 0 and 2..28 Relaxed; seq.store(s + 2, Release)
read:    up to 64 tries: s1 = seq.load(Acquire); odd -> next try
         copy words Relaxed; fence(Acquire); s2 = seq.load(Relaxed)
         s1 == s2 -> word 0 == 0 ? Empty : word 0 != LAYOUT ? OtherLayout : State
         after 64 tries -> Busy
```

Derive: the spec's derive table, first row wins. "suppression away" = `scene.suppression.locked
|| scene.suppression.display_off` (situation `Away`, phase `Hidden`); presence away =
`scene.suppression.away` (phase `Hidden`); expanded = `scene.expanded`; brief =
`shapes::plain(scene.rest) == shapes::BRIEF`. `rest_rect` = `rest_rect_px(&display.layout,
shapes::plain(rest_shape_for(look, false, false, false)))`. `theme_id` from `theme.drawn` (the
world actually drawn; an unknown id draws Gece). `flow_collapsed` = `theme.collapsed.flow`.

- [x] **Step 1: Write the failing tests** in `island_state/tests.rs`:
  `encode_decode_round_trips` (a full state with every field non-zero),
  `layout_is_word_zero_and_seq_word_one` (`encode(..)[0] == 1`, `[1] == 0`),
  `theme_id_of_32_bytes_round_trips` (id `"a"` repeated 32),
  `read_refuses_other_layout` (word 0 = 2 -> `Read::OtherLayout(2)`), `read_empty_mapping`
  (all zero -> `Read::Empty`), `publish_bumps_seq_by_two` (0 -> 2 -> 4),
  `publish_after_odd_seq_makes_it_even` (seq 5 -> 8), `read_while_odd_is_busy` (seq 3 -> `Busy`),
  `no_torn_reads_under_race` (one writer thread publishes 20 000 states whose every field is the
  same counter value; four readers assert each `State` has all fields equal),
  `suppression_beats_game` (locked + `Game{exclusive:true}` + expanded -> `Hidden`, `Away`),
  `presence_away_is_hidden_with_game` (`suppression.away` + game -> `Hidden`, `Game`),
  `expanded_beats_brief`, `brief_when_rest_is_brief_ready` (`rest = BRIEF_READY` -> `Brief`),
  `hint_is_collapsed`, `other_fullscreen_is_fullscreen`,
  `hidden_look_rest_is_sliver` (look `Hidden`, scale 1.5, surface x 100: `rest_rect` height 5,
  width 300), `rest_ignores_ready_and_brief` (rest stays the `REST` rect while `scene.rest` is
  `BRIEF_READY`), `exit_state_is_away_with_zero_hwnd`.
- [x] **Step 2: Run them, expect compile failures**
  Run: `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-core island_state`
- [x] **Step 3: Implement** the interfaces above in `island_state.rs` and `island_state/wire.rs`.
- [x] **Step 4: Run, expect all pass**, same command; then `cargo clippy -p plith-core -- -D warnings`.
- [x] **Step 5: Commit** `feat(core): island state wire format`

### Task 2: `Display.monitor_rect` and `ResolvedTheme.wanted_accent`

**Files:**
- Modify: `crates/plith-core/src/display.rs` (field `pub monitor_rect: RectPx`, documented as
  the island monitor's full rect in physical pixels), every `Display { .. }` literal (16 today,
  `rg "Display \{" crates`), `crates/plith-shell/src/window/display.rs` `relayout_to` (fill it
  from `MonitorInfo.rect`), the start values in `crates/plith/src/app.rs:112-120`.
- Modify: `crates/plith-core/src/theme/registry.rs` (`ResolvedTheme` gains
  `pub wanted_accent: Rgb`, set from `wanted_accent(pack, picks).0` in `resolve`).
- Test: `crates/plith-core/src/theme/registry/tests*` (existing file), display tests in place.

**Interfaces:**
- Produces: `Display::monitor_rect: RectPx`; `ResolvedTheme::wanted_accent: Rgb`.
- A changed monitor rect alone (same monitor, same hz) is a display change but not a
  `clock_changed`; `clock_changed` stays as it is.

- [x] **Step 1: Write the failing tests:** `wanted_accent_is_the_pick` (adjustable pack, pick
  `#3366ff` -> `wanted_accent == Rgb([0x33,0x66,0xff])`), `wanted_accent_is_pack_flow_without_pick`,
  `monitor_rect_change_is_not_a_clock_change`.
- [x] **Step 2: Run, expect failure:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-core`
- [x] **Step 3: Implement** the two fields and fill them at every construction site.
- [x] **Step 4: Run the workspace tests**, expect pass:
  `node ~/.claude/bin/heavy-run.mjs -- cargo test --workspace`; clippy workspace clean.
- [x] **Step 5: Commit** `feat(core): monitor rect and wanted accent`

### Task 3: `plith-shell::island_publisher` and `island_peek`

**Files:**
- Create: `crates/plith-shell/src/island_publisher.rs`, `crates/plith-shell/src/island_publisher/tests.rs`,
  `crates/plith-shell/examples/island_peek.rs`
- Modify: `crates/plith-shell/src/lib.rs` (export), `crates/plith-shell/src/process.rs`
  (`pub fn creation_time() -> u64`, `GetProcessTimes` on the current process, FILETIME as u64),
  `crates/plith-shell/Cargo.toml` (dep `plith-ipc`; features `Win32_Security`,
  `Win32_Security_Authorization`)

**Interfaces:**
- Consumes: Task 1 `mapping_name`, `event_name`, `publish`, `read`, `WORDS`, `BYTES`.
- Produces:
  - `pub struct IslandPublisher` (owns the mapping handle, the view, the event; `Drop` unmaps
    and closes; not `Send` needed).
  - `pub enum PublishError { Squatted, Os(String) }`
  - `pub fn IslandPublisher::create() -> Result<Self, PublishError>` (names from
    `current_user_sid()`), `pub fn IslandPublisher::create_named(mapping: &str, event: &str) -> Result<Self, PublishError>` (tests),
    `pub fn write(&self, s: &IslandState)` (seqlock publish, then `SetEvent`).
- `create_named`: `CreateFileMappingW(INVALID_HANDLE_VALUE, &sa, PAGE_READWRITE, 0, BYTES, name)`;
  on `ERROR_ALREADY_EXISTS` read the owner with `GetSecurityInfo(.., SE_KERNEL_OBJECT,
  OWNER_SECURITY_INFORMATION, ..)` and compare to the current user SID (`EqualSid`); another
  owner or `ERROR_ACCESS_DENIED` -> `Squatted`. `MapViewOfFile(FILE_MAP_ALL_ACCESS)`, cast to
  `&[AtomicU32; WORDS]` (page aligned). `CreateEventW(&sa, false, false, event)`.
- `island_peek` (example): args none; opens the current user's mapping with
  `OpenFileMappingW(FILE_MAP_READ)`, polls every 50 ms, prints one line when `seq` moved
  (phase, situation, pid, hwnd, rects, theme id, both colours as hex), opens `pid` with
  `SYNCHRONIZE` and prints `exited` when it signals and `create_time` matches. It never waits on
  the event (spec decision 11).

- [x] **Step 1: Write the failing tests** (Windows, unique names with the test name and
  process id): `write_then_read_back` (create, write a state, open a second view by
  `OpenFileMappingW`, `read` gives the same state), `write_signals_the_event` (`OpenEventW` +
  `WaitForSingleObject(.., 0) == WAIT_OBJECT_0` after a write), `adopts_existing_mapping`
  (create, set word 1 to 7 by hand, drop nothing, `create_named` again with the same names ->
  `Ok`, a write leaves seq 10), `creation_time_is_nonzero_and_stable`.
- [x] **Step 2: Run, expect failure:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-shell island_publisher`
- [x] **Step 3: Implement** the module, the helper and the example.
- [x] **Step 4: Run, expect pass;** `cargo build -p plith-shell --examples`; clippy clean.
- [x] **Step 5: Commit** `feat(shell): island state publisher`

### Task 4: Wire the publisher into `App`

**Files:**
- Create: `crates/plith/src/app/island_publish.rs` (trait, host, `publish_island`),
  `crates/plith/src/app/island_publish/tests.rs`
- Modify: `crates/plith/src/app/state.rs` (field, call at the end of `on_event`, `Closing` arm
  writes the exit state before `close_render`), `crates/plith/src/app.rs` (create the publisher
  after the window exists, attach it, first publish; on `PublishError` log one line
  `island publisher: off (<reason>)` and run on), and the feed or idle facts accessor for the
  current `IdleLook` if none exists.

**Interfaces:**
- Consumes: Task 1 `derive`, `exit_state`, `Facts`; Task 3 `IslandPublisher`, `creation_time`.
- Produces: `pub trait IslandSink { fn write(&self, s: &IslandState); }` (impl for
  `IslandPublisher`), `pub(super) struct IslandPublish { sink: Option<Box<dyn IslandSink>>, last: Option<IslandState>, pid: u32, create_time: u64, hwnd: u64 }`,
  `App::attach_island(&mut self, sink: impl IslandSink + 'static, hwnd: u64)`,
  `App::publish_island(&mut self)` (derive from `mailbox.latest().scene`, the app's `Display`,
  the current look, `situation.current(..)`, the resolved theme; write only when `!= last`),
  `App::publish_exit(&mut self)`.

- [x] **Step 1: Write the failing tests** with a fake sink that records writes:
  `first_publish_writes_once`, `same_state_does_not_write_again`,
  `pointer_events_do_not_write` (100 `ShellEvent::Pointer` samples -> no new write),
  `expand_writes_expanded_then_collapse_writes_collapsed`, `lock_writes_hidden_away`,
  `theme_switch_writes_new_theme_id`, `display_change_writes_new_rest_rect`,
  `closing_writes_away_with_zero_hwnd`, `no_sink_is_a_no_op`.
- [x] **Step 2: Run, expect failure:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith island_publish`
- [x] **Step 3: Implement.**
- [x] **Step 4: Run the workspace tests and clippy, expect pass.**
- [x] **Step 5: Commit** `feat(app): publish island state`

### Task 5: ADR, console check, CI steps

**Files:**
- Create: `docs/decisions/0037-island-state-contract-details.md` (amends 0033 and 0036: the
  `Fullscreen` value, `Hidden` phase versus the Hidden look, rest rect without brief and cue,
  restart adoption, one event waiter, `theme_id` is the drawn world, `layout` 1 includes 0036),
  `docs/quality/2026-12-13-island-publisher.md` (the console record)
- Modify: `docs/STATUS.md` (rewrite "Now"), this plan's boxes.

- [x] **Step 1: Write ADR 0037** from the spec's decisions 1, 2, 3, 10, 11 and the drawn id.
- [ ] **Step 2: Console check** (`query session` shows the console; Warp minimized): build
  release, start `plith.exe` and `cargo run -p plith-shell --example island_peek --release`.
  Record a line for each: start (`Collapsed`, `Normal`, theme id, rest rect 200 x 32 DIP times
  scale), expand and collapse by hand, a volume key brief (`Brief` then `Collapsed`), the
  Hidden look (rest height 3 x scale), a world switch, an accent pick, a real game or a
  fullscreen app (`Hidden`, `Game` or `Fullscreen`; demo runs publish only under `.Probe`), lock and unlock (`Hidden`, `Away`), quit from the tray (`Away`,
  hwnd 0, then `exited`), start again and kill it from Task Manager (`exited` without `Away`).
  Expected: every line matches the derive table; no line repeats while nothing changes.
- [ ] **Step 3: Motion run** of the demo at the console (it publishes under `.Probe`, so the
  publisher cost is paid): 240 fps at 240 Hz, 0 to 1 hitches,
  frame counts equal to `main`'s last record.
- [x] **Step 4: Every CI step locally:** `cargo fmt --all --check`, `cargo clippy --workspace
  -- -D warnings`, `cargo test --workspace`, `node scripts/structure-check.mjs`, the deps check
  CI runs; all through `heavy-run.mjs`.
- [x] **Step 5: Commit** `docs: island publisher check and ADR 0037`

### Task 6: Merge and tell desktop-shell (Berke's word on push, PR and merge)

- [x] **Step 1:** push the branch, open the PR, CI green, merge on Berke's word.
- [ ] **Step 2:** message `dshell-bar` with the merge commit, the names, `layout = 1`, the
  derive table location and ADR 0037; update its memory note `desktop-shell-depends-on-plith`.
- [ ] **Step 3:** plan to `plans/done/` with the honest banner; STATUS rewritten; 0.4.9 release
  run is a separate step on Berke's word.
