# Game mode and the hotkey hint Implementation Plan

> A ticked box means the step was taken, not that nothing deviated. Deviations, deliberate
> omissions and decisions are in STATUS / journal and `quality/2026-12-02-game-mode.md`.
> Task 7 Step 4 ran the suite locally, not on the office VM (the crates are Windows-only).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** In a game the island really gets out of the way (no frame on top, no click taken),
the summon hotkey can still open it, every entry into a game from a non-game names that hotkey
on the pill for a few seconds, and a per-game list (hotkey plus Settings > Osd) marks processes as games.

**Architecture:** A pure `Situation` (desktop, game, other fullscreen) is classified in
`plith-core` from raw signals the shell reports (fullscreen flag, notification state, foreground
exe, its monitor, Windows' known-games list, the per-game list). A pure `Presence` state machine
turns the situation plus hotkey and timer events into what the island does (shown, hint,
summoned, away). The app applies it: `Away` hides the window and stops the topmost raise, and
the existing `Suppression` gates keep working because the app, not the shell, now owns
`Suppression.away` (renamed from `fullscreen`). Spec approach A, narrowed to games; film mode
and brief changes are later parts.

**Tech Stack:** Rust 2024, `windows` crate (Win32 process, registry, window styles), existing
`plith-core` / `plith-shell` / `plith` crates.

**Spec:** `docs/specs/2026-11-29-island-in-context-design.md` (goal 4, "Calls made after the
builder check", Addendum 2026-11-30). Code map used to write this plan:
measured 2026-12-01, summarized in "Today in code" below.

## Today in code (measured 2026-12-01)
- `ABN_FULLSCREENAPP` sets `Suppression.fullscreen` (`plith-shell/src/suppress.rs:118`). The
  window is **not hidden**: the render thread stops painting (`engine.rs:150`), the last frame
  stays, the click region stays, and `topmost.rs:132` still raises the island on every
  foreground change. A click there still reaches `route_click` (no suppression check) and
  expands an island nobody sees. This is the "it covers the top and takes my clicks" bug.
- `summon()` returns early while suppressed (`plith/src/app/hotkeys.rs:128`).
- `user_busy()` (QUNS) is polled only for probing runs and the updater.
- No foreground exe name, no list setting, no list row, no transient pill text exist.
- `HotkeyId` arrays are sized 3 in about ten places; `settings.rs` is 511 lines (do not grow).

## Global Constraints
- Motion bar: 240 fps at 240 Hz, 0 to 1 hitches per motion, measured on the console only.
- Pure logic (situation, presence, hint, game list) lives in `plith-core` with tests; Windows
  signals stay in `plith-shell`. The UI thread never draws.
- Limits: 500 source lines, 80 per function, 800 test; `foo.rs` + `foo/bar.rs`, never `mod.rs`.
  New code goes in new files where the target is above 430 lines (`settings.rs`, `feed.rs`,
  `app.rs`, `window.rs`, `state/sheet.rs`).
- Every new string in the eight languages (En, Tr, De, Es, Fr, Pt, It, Pl); own copy upper case
  with `lang::upper` rules (Turkish i -> İ); no German ß in copy.
- Anti-goal: no hitch or missed vblank in a game from anything added; over exclusive
  fullscreen only `plith-osd` draws.
- Anti-goal: the island never grabs a click meant for the window below.
- Never move the mouse from a script; motions come from the demo driver.
- Builds and full test runs through `node ~/.claude/bin/heavy-run.mjs -- <cmd>`, started under
  one hidden console (STATUS). No em dash anywhere.
- When detection is unsure the answer is "other fullscreen", never game (spec).

## Calls made for this plan (mine, Berke may correct)
- **Any fullscreen hides the island for real** (window hidden, no raise), not only games. That
  is what the spec says today's behaviour is; the code only pretended. Summon works there too.
- **Game detection** (provisional, fixed by Task 3's measurement): game when the foreground exe
  is on the per-game list, or the notification state is `QUNS_RUNNING_D3D_FULL_SCREEN`, or the
  window is fullscreen and its exe is in Windows' own known-games list
  (`HKCU\System\GameConfigStore\Children\*\MatchedExeFullPath`, what Game Bar recognises). A
  listed game counts even windowed. Only a game on the island's monitor counts, and nothing on another monitor hides the island
  (changed 2026-12-02 at the console: another monitor keeps the island).
- **The fullscreen flag is `ABN_FULLSCREENAPP` only** (changed 2026-12-02 at the console):
  `QUNS_BUSY` and `QUNS_PRESENTATION_MODE` feed nothing in `classify`; only `QUNS_RUNNING_D3D_FULL_SCREEN`
  does. The flag is monitor-wide, so the foreground must also cover its monitor (visible
  bounds contain the monitor rect and it is not an ordinary maximized window). That check gates
  only an exe that is neither known nor listed: a known or listed game under the flag stays a
  game. A foreground that cannot be read or has no window is unsure and counts as covering.
- **Hint copy** is a template with `{keys}`; Turkish is Berke's own words "AÇMAK İÇİN {keys}".
  Shown 3 s, centred on the 200 x 32 rest pill whatever the idle look, and click-through.
  Skipped (logged) when the line would be wider than 184 DIP.
- **Game hotkey** (`HotkeyId::Game`, setting `hotkey_game`, unbound by default like the
  others) toggles the foreground exe on the list. The result shows on the pill line for 3 s
  ("{name} OYUN" / "{name} OYUN DEĞİL") unless the game is in exclusive fullscreen (log only).
- **Out of this plan:** the microphone or Voicemeeter mute meter on the OSD (needs a new
  protocol meter, own plan), film mode, brief changes, pass-through on the desktop, quiet dot.

## Review Focus
1. Alt-tab out of a borderless game and back: the island returns on the desktop, and the hint
   is shown again on every return from a non-game (Task 4 tests
   `every_entry_from_the_desktop_hints`, `every_entry_from_another_window_hints`); game to
   game gives none.
2. The game exits or loses focus while the hint is up: the hint ends at once, no timer later
   flips a desktop island to away (Task 4 `situation_change_cancels_hint`).
3. Summon bound but `Taken` or `Failed`: no hint promising it (Task 4
   `no_hint_without_working_summon`).
4. A volume key held in a game: the OSD seal still shows every level; game mode never mutes
   the OSD feed (Task 6 `away_island_still_feeds_osd`).
5. Game or any fullscreen window on the other monitor than the island: the island stays shown
   (Task 2 `game_on_other_monitor_is_desktop`; changed 2026-12-02 at the console: another
   monitor keeps the island). Owed by hand until a second monitor exists.

---

### Task 1: Situation classifier and game list in core

**Files:**
- Create: `crates/plith-core/src/situation.rs`, `crates/plith-core/src/situation/tests.rs`
- Create: `crates/plith-core/src/settings/games.rs`, `crates/plith-core/src/settings/games/tests.rs`
- Modify: `crates/plith-core/src/lib.rs` (module), `crates/plith-core/src/settings.rs` (one
  field `games: Games`, one call each in `apply_prefixed` and `serialize`, `KEYS` gains
  `games`; move one existing helper out to a submodule so the file ends at or under 500)
- Create: `docs/decisions/0027-situation-decides-presence.md`

**Interfaces:**
- Produces:
  - `pub enum Quns { Clear, D3dFullscreen, Busy, Presentation, Failed }`
  - `pub struct Signals { pub fullscreen: bool, pub quns: Quns, pub exe: Option<String>, pub same_monitor: bool, pub known_game: bool, pub listed: bool }` (`Default` = desktop)
  - `pub enum Situation { Desktop, Game { exe: String, exclusive: bool }, OtherFullscreen }`
  - `pub fn classify(s: &Signals) -> Situation`
  - `pub struct Games` with `contains(&self, exe: &str) -> bool` (ASCII case-insensitive),
    `toggle(&mut self, exe: &str) -> bool` (true = now listed), `remove(&mut self, exe: &str)`,
    `iter(&self) -> impl Iterator<Item = &str>` (sorted), `games::apply(&mut Games, key, value) -> Option<bool>`, `games::lines(&Games) -> String`
  - Setting line: `games=a.exe|b.exe` (lower-cased, sorted, `|` separated; empty = none).

- [x] **Step 1: Write the failing tests** in `situation/tests.rs`:
  `desktop_by_default` (`Signals::default()` -> `Desktop`); `exclusive_d3d_is_game_exclusive`
  (`quns: D3dFullscreen, exe: Some("cs2.exe")` -> `Game { exe: "cs2.exe", exclusive: true }`);
  `known_game_fullscreen_is_game` (`fullscreen, known_game, same_monitor` -> `Game {.., exclusive: false}`);
  `known_game_windowed_is_desktop`; `listed_windowed_is_game`; `browser_f11_is_other`
  (`fullscreen, quns: Busy, known_game: false` -> `OtherFullscreen`);
  `failed_query_is_never_game` (`quns: Failed, fullscreen` -> `OtherFullscreen`);
  `game_on_other_monitor_is_desktop` (`listed, same_monitor: false, fullscreen: false` -> `Desktop`);
  `no_exe_is_never_game`.
  In `games/tests.rs`: `round_trip` (`apply` of `games=B.exe|a.exe` then `lines` gives
  `games=a.exe|b.exe\n`), `contains_ignores_case`, `toggle_adds_then_removes`,
  `rejects_bad_names` (empty, contains `=`, `\n` or `|` are dropped), `empty_line_means_none`.
- [x] **Step 2: Run** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-core situation games`; expected FAIL (unresolved).
- [x] **Step 3: Implement** `classify` and `Games`. Rule: `!same_monitor` -> desktop whatever
  else is set (changed 2026-12-02 at the console: another monitor keeps the island); no exe ->
  desktop unless `fullscreen` (then other); `listed` -> game; `D3dFullscreen` -> game exclusive;
  `fullscreen && known_game` -> game; `fullscreen` -> other; else desktop. Wire `games` into
  `Settings`.
- [x] **Step 4: Run** the same command; expected PASS. Then `node scripts/structure-check.mjs`; expected no new debt (`settings.rs` <= 500).
- [x] **Step 5: Write ADR 0027** (context: suppression did not hide; decision: core
  `Situation` + `Presence`, app owns `Suppression.away`, any fullscreen hides the window;
  narrows nothing in ADR 0004 yet).
- [x] **Step 6: Commit** `feat(core): situation classifier and game list`.

### Task 2: Foreground and fullscreen signals from the shell

**Files:**
- Create: `crates/plith-shell/src/foreground.rs` (+ `foreground/tests.rs` for pure helpers)
- Create: `crates/plith-shell/src/known_games.rs`
- Modify: `crates/plith-shell/src/suppress.rs` (fullscreen leaves `Suppression`),
  `crates/plith-shell/src/topmost.rs` (on_foreground also reports the foreground),
  `crates/plith-shell/src/window/event.rs`, `crates/plith-shell/Cargo.toml` (features
  `Win32_System_Threading`, `Win32_System_Registry` if missing), `crates/plith-core/src/scene.rs`
  (rename `Suppression.fullscreen` to `away`, update every reader listed in "Today in code")

**Interfaces:**
- Consumes: `Quns` from Task 1.
- Produces:
  - `ShellEvent::Fullscreen(bool)` (raw `ABN_FULLSCREENAPP`; no longer folded into `Suppression`)
  - `ShellEvent::Foreground(ForegroundFacts)` with `pub struct ForegroundFacts { pub exe: Option<String>, pub same_monitor: bool, pub quns: Quns }`, emitted from the existing `EVENT_SYSTEM_FOREGROUND` hook and once after each `Fullscreen` flip (no polling)
  - `pub fn exe_name(pid: u32) -> Option<String>` (base name, lower case;
    `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` + `QueryFullProcessImageNameW`)
  - `pub fn quns_now() -> Quns` (wraps `SHQueryUserNotificationState`; `user_busy()` keeps its signature and calls it)
  - `pub struct KnownGames` with `load() -> KnownGames` (reads `MatchedExeFullPath` values under
    `HKCU\System\GameConfigStore\Children`, keeps lower-case base names) and `contains(&self, exe: &str) -> bool`; loaded once at start and again when a game toggle or a `Fullscreen(true)` names an exe it does not hold
  - `Shell::foreground_now(&self) -> ForegroundFacts` for the hotkey handler

- [x] **Step 1: Failing tests** for pure parts: `base_name_from_full_path`
  (`C:\Games\CS2\cs2.EXE` -> `cs2.exe`), `known_games_parse_ignores_empty_values`
  (feed a `Vec<String>` of paths to `KnownGames::from_paths`).
- [x] **Step 2: Run** `cargo test -p plith-shell foreground known_games`; expected FAIL.
- [x] **Step 3: Implement.** Plith's own process and `explorer.exe` with class
  `Progman`/`WorkerW` report `exe: None`. `same_monitor` = `MonitorFromWindow(foreground)` equals
  the island window's monitor.
- [x] **Step 4: Run** the tests, then `cargo clippy --workspace --all-targets -- -D warnings`; expected PASS / clean. The rename compiles everywhere.
- [x] **Step 5: Commit** `feat(shell): foreground and fullscreen signals`.

### Task 3: Measure detection on this PC (gate before any UI)

Watch-only; Berke plays, nothing moves the mouse. Console session (`query session` first).

**Files:**
- Modify: `crates/plith/src/app/state.rs` (handle both new events: build `Signals`, log)
- Create: `crates/plith/src/app/situation.rs` (`App::on_signals`, keeps the last `Signals`)
- Create: `docs/quality/2026-12-XX-game-detection.md`

**Interfaces:**
- Consumes: Task 1 `classify`, Task 2 events.
- Produces: `App::on_signals(&mut self)`; log line on every change of the classified result:
  `situation: <desktop|game|other> exe=<name|-> quns=<state> flag=<b> covers=<b> fullscreen=<b> known=<b> listed=<b> monitor=<same|other>`.

- [x] **Step 1:** Implement the handler (no behaviour change yet: `away` stays what raw
  fullscreen was, so today's behaviour holds). Build release.
- [x] **Step 2: Berke runs, Plith from the release build:** (2026-12-02: one borderless game that also went exclusive, F11, videos; a second game and a windowed game not run) two of his games in borderless,
  one in exclusive fullscreen (if any offers it), a browser in F11, a fullscreen video, a
  windowed game. Read the `situation:` lines.
- [x] **Step 3: Record** in the quality file: per case the expected and logged situation. If a
  game is misclassified, change the rule in `classify` (with a test for that case) before Task 4.
  If `known` is false for his games, ask Berke whether the list alone is enough.
- [x] **Step 4: Commit** `feat(app): log the situation` plus the record.

### Task 4: Presence state machine with the hint in core

**Files:**
- Create: `crates/plith-core/src/presence.rs`, `crates/plith-core/src/presence/tests.rs`

**Interfaces:**
- Consumes: `Situation`.
- Produces:
  - `pub const HINT_MS: u32 = 3000;`
  - `pub enum Hint { Open, Added(String), Removed(String) }`
  - `pub enum Island { Shown, Hint(Hint), Summoned, Away }`
  - `pub struct Presence` with `new() -> Self`,
    `on_situation(&mut self, s: &Situation, can_hint: bool) -> Island`,
    `on_summon(&mut self) -> bool` (false = refused: exclusive game), `on_collapsed(&mut self) -> Island`,
    `on_toggled(&mut self, exe: &str, listed: bool) -> Island`, `on_hint_timeout(&mut self) -> Island`,
    `island(&self) -> &Island`, `wants_hint_timer(&self) -> bool`.
  - `pub fn hint_fits(text: &str) -> bool` (`chars * 7.6 <= 184.0`, the pill's text box).

- [x] **Step 1: Failing tests:** `desktop_is_shown`; `other_fullscreen_is_away`;
  `first_game_hints_then_away` (game, `can_hint` -> `Hint(Open)`, `on_hint_timeout` -> `Away`);
  `every_entry_from_the_desktop_hints` and `every_entry_from_another_window_hints` (game a ->
  desktop or other -> game a -> `Hint(Open)` again);
  `game_to_another_game_does_not_hint`; `exclusive_game_never_hints`;
  `no_hint_without_working_summon` (`can_hint: false` -> `Away`);
  `situation_change_cancels_hint` (hint, then desktop -> `Shown`, `wants_hint_timer` false);
  `summon_in_game_then_collapse_is_away`; `summon_refused_in_exclusive`;
  `summon_on_desktop_is_noop_true`; `toggle_shows_added_then_away`;
  `toggle_in_exclusive_stays_away`; `hint_fits_ctrl_alt_n_turkish`
  (`"AÇMAK İÇİN CTRL+ALT+N"` fits), `hint_too_long_is_refused`
  (`"AÇMAK İÇİN CTRL+ALT+SHIFT+PAGE DOWN"` does not).
- [x] **Step 2: Run** `cargo test -p plith-core presence`; expected FAIL.
- [x] **Step 3: Implement.** The hint shows on every entry into a non-exclusive game from a non-game window, the desktop or another window (changed 2026-12-02 at the console: on every entry into the game from a non-game window; the per-run hinted set is gone). A game after another game gives none.
- [x] **Step 4: Run**; expected PASS.
- [x] **Step 5: Commit** `feat(core): presence with the game hint`.

### Task 5: Away hides the window; summon in game

**Files:**
- Create: `crates/plith-shell/src/away.rs` (`Shell::set_away`, `Shell::set_click_through`)
- Modify: `crates/plith-shell/src/topmost.rs` (no raise while away), `crates/plith/src/app/situation.rs`
  (apply `Island`), `crates/plith/src/app/hotkeys.rs` (`summon` asks `Presence`),
  `crates/plith/src/app/input.rs` (collapse reports `on_collapsed`)

**Interfaces:**
- Consumes: Task 4 `Presence`, `Island`.
- Produces: `Shell::set_away(&self, away: bool)` (hide with `SW_HIDE`; show again only after the
  render thread presented a frame for the new scene: reuse the start path's show-after-first-frame
  in `run.rs`; if it is not generation-aware, add `RenderEvent::Presented(generation)` and show
  on it), `Shell::set_click_through(&self, on: bool)` (`WS_EX_TRANSPARENT`; add `WS_EX_LAYERED`
  only if Step 4 shows the press does not pass), `App::apply_island(&mut self, island: &Island)`
  which sets `Suppression.away` = `matches!(island, Away)` and calls the two shell setters.

- [x] **Step 1: Failing test** in `plith/src/app/tests.rs` with the fake shell: `away_hides_and_stops_feed`
  (other fullscreen -> fake `set_away(true)`, scene `away`); `summon_while_away_shows_open`;
  `collapse_after_summon_goes_away`; `click_while_away_never_expands`.
- [x] **Step 2: Run** `cargo test -p plith app::tests`; expected FAIL.
- [x] **Step 3: Implement.** `summon()` drops its suppression gate for `away` only (lock and
  display off still block) and asks `Presence::on_summon`.
- [x] **Step 4: Run** tests and clippy; expected PASS / clean. Commit `feat(app): away hides the island, summon in game`.

### Task 6: The hint line on the pill, eight languages

**Files:**
- Modify: `crates/plith-core/src/lang.rs` (`Text::OpenWith`, `Text::GameOn`, `Text::GameOff`;
  `Text::ALL` grows; add `pub fn fill(text: &str, key: &str, value: &str) -> String` if `lang`
  has none), `lang/{en,tr,de,es,fr,pt,it,pl}.rs`, `lang/fit.rs` (`pill_places`, budget `Dip(184.0)`)
- Create: `crates/plith-core/src/pages/idle_pill/hint.rs` (draw one centred line)
- Modify: `crates/plith-core/src/pages/idle_pill.rs` (`IdleFacts.hint: Option<String>`; when
  `Some`, draw the hint whatever the look; `rest_shape` returns `REST` while a hint shows),
  `crates/plith/src/app/idle_facts.rs`, `crates/plith/src/app/feed/` (new `HINT_TIMER` id in a
  new `feed/hint.rs`), `crates/plith/src/app/feed/osd.rs` (no change in logic; test only)

**Interfaces:**
- Consumes: `Island::Hint(Hint)`, `HINT_MS`, `plith_shell::hotkeys::key_label`, `lang::upper`.
- Produces: copy (`{keys}` / `{name}`), stored upper case:

| | OpenWith | GameOn | GameOff |
|---|---|---|---|
| En | OPEN WITH {keys} | {name} IS A GAME | {name} IS NOT A GAME |
| Tr | AÇMAK İÇİN {keys} | {name} OYUN | {name} OYUN DEĞİL |
| De | ÖFFNEN MIT {keys} | {name} IST EIN SPIEL | {name} IST KEIN SPIEL |
| Es | ABRIR CON {keys} | {name} ES UN JUEGO | {name} NO ES UN JUEGO |
| Fr | OUVRIR AVEC {keys} | {name} EST UN JEU | {name} N'EST PAS UN JEU |
| Pt | ABRIR COM {keys} | {name} É UM JOGO | {name} NÃO É UM JOGO |
| It | APRI CON {keys} | {name} È UN GIOCO | {name} NON È UN GIOCO |
| Pl | OTWÓRZ: {keys} | {name} TO GRA | {name} TO NIE GRA |

  `{name}` is the exe without `.exe`, upper-cased; a game name longer than fits is cut with
  `…` by the existing fit helper, never wrapped.

- [x] **Step 1: Failing tests:** `every_language_has_every_string` and
  `own_copy_is_upper_case` cover the new texts once added to `ALL`; new
  `idle_pill/tests.rs::hint_replaces_look_and_uses_rest` (Hidden look + hint -> `REST` shape, one
  text node); `feed` test `hint_timer_clears_line`; `away_island_still_feeds_osd` (away scene,
  a volume change still reaches the sink).
- [x] **Step 2: Run** `cargo test -p plith-core lang idle_pill` and `cargo test -p plith feed`; expected FAIL.
- [x] **Step 3: Implement.** The app builds the line: `fill(text(OpenWith, lang), "keys", &upper(&key_label(k), lang))`, only when summon is `Bound::Ok`, and passes `can_hint = hint_fits(&line)`.
- [x] **Step 4: Run** the tests plus `cargo test -p plith-render --test fit`; expected PASS.
- [x] **Step 5: Commit** `feat(pill): game hint line`.

### Task 7: Game hotkey and the list in Settings > Osd

**Files:**
- Modify: `crates/plith-core/src/hotkey.rs` (`HotkeyId::Game = 4`; replace every `[_; 3]`
  sized by ids with `[_; HotkeyId::COUNT]`, `pub const COUNT: usize = 4`), the ten places named
  in "Today in code", `settings/parity.rs` (`hotkey_game`), `settings/change.rs`
  (`SettingChange::GameToggle(String)`, `SettingChange::GameRemove(String)`),
  `sheet/keys_section.rs` (fourth row), `lang/sheet.rs` + a new chunk `lang/sheet/games.rs`
- Create: `crates/plith-core/src/sheet/games_rows.rs` (rows under the hold row: one per listed
  exe with a remove button, at most 4 shown then "+N"; empty state line)
- Modify: `crates/plith-core/src/sheet/osd.rs` (call `games_rows::build`), `crates/plith/src/app/hotkeys.rs`
  (`Game` arm: `foreground_now().exe`, `SettingChange::GameToggle`, then `Presence::on_toggled`)

**Interfaces:**
- Consumes: `Games`, `Shell::foreground_now`, `Presence::on_toggled`.
- Produces: `SheetText::{RowGames, SubGames, WordRemove, LineNoGames, RowGameKey, SubGameKey}`:

| | RowGames | SubGames | WordRemove | LineNoGames | RowGameKey | SubGameKey |
|---|---|---|---|---|---|---|
| En | Games | The island stays away in these | Remove | No games yet. Press the game key in a game. | Game key | Marks the app in front as a game |
| Tr | Oyunlar | Ada bunlarda görünmez | Kaldır | Henüz oyun yok. Oyundayken oyun tuşuna bas. | Oyun tuşu | Öndeki uygulamayı oyun yapar |
| De | Spiele | Die Insel bleibt hier weg | Entfernen | Noch keine Spiele. Im Spiel die Spieltaste drücken. | Spieltaste | Markiert die App im Vordergrund als Spiel |
| Es | Juegos | La isla se aparta en estos | Quitar | Aún no hay juegos. Pulsa la tecla de juego en uno. | Tecla de juego | Marca la app en primer plano como juego |
| Fr | Jeux | L'île s'efface dans ceux-ci | Retirer | Aucun jeu. Appuie sur la touche jeu en jeu. | Touche jeu | Marque l'app au premier plan comme jeu |
| Pt | Jogos | A ilha sai do caminho nestes | Remover | Nenhum jogo ainda. Use a tecla de jogo num jogo. | Tecla de jogo | Marca o app em primeiro plano como jogo |
| It | Giochi | L'isola si fa da parte in questi | Rimuovi | Nessun gioco. Premi il tasto gioco in un gioco. | Tasto gioco | Segna l'app in primo piano come gioco |
| Pl | Gry | Wyspa znika w tych grach | Usuń | Brak gier. Naciśnij klawisz gry w grze. | Klawisz gry | Oznacza aplikację na wierzchu jako grę |

  (Sheet strings follow the sheet's own case rules; captions are upper-cased by style.)

- [x] **Step 1: Failing tests:** `hotkey/tests.rs::game_id_round_trips`; `parity/tests.rs::hotkey_game_round_trip`;
  `change/tests.rs::game_toggle_and_remove`; `sheet/tests.rs::osd_lists_games_with_remove`,
  `osd_shows_empty_games_line`, `osd_caps_games_at_four_plus_more`; `keys_section` test for the
  fourth row; `lang/sheet/tests.rs` fit and coverage pick up the new ids.
- [x] **Step 2: Run** `cargo test -p plith-core`; expected FAIL.
- [x] **Step 3: Implement**; the Osd `build` stays under 80 lines (rows in `games_rows.rs`).
  The `Game` hotkey with `exe: None` (desktop, Plith, shell) does nothing and logs `hotkey: game (no app)`.
- [x] **Step 4: Run** full suite on the office VM (skill `server-ofis`, "Test runner") and clippy locally; expected all PASS, clean.
- [x] **Step 5: Commit** `feat(settings): game list and game key`.

### Task 8: Demo steps and the console measurement

**Files:**
- Modify: `crates/plith-core/src/demo.rs` (+ tests): steps `fullscreen on|off`,
  `foreground <exe>|none`, `quns clear|d3d|busy`; builtin `game` =
  `foreground demo.exe; fullscreen on; wait 4000; summon; wait 1500; collapse; wait 1500; fullscreen off; repeat 3`
  (add `summon` if no step reaches it). The demo fakes `known_game` for `demo.exe`.
- Modify: `crates/plith/src/app/input.rs` (`apply_demo_steps` arms feed the same `on_signals` path)
- Create: `docs/quality/2026-12-XX-game-mode.md`

- [x] **Step 1: Failing tests** `parse_fullscreen_foreground_quns` and `builtin_game_parses`; run, FAIL; implement; PASS; commit `feat(demo): game mode steps`.
- [x] **Step 2: Console run** (`--demo game`, release, `query session` shows console): every
  hint and summon motion 240 fps, 0 to 1 hitches; log shows the hint on every entry into `demo.exe` from a non-game window (changed 2026-12-02 at the console).
- [ ] **Step 3: Berke by hand, in his games:** (partly measured 2026-12-02: borderless, hint, click-through, summon, exclusive; the game key, the Osd list and the OSD seal in a game are owed, see `quality/2026-12-02-game-mode.md`) the island is gone in borderless (no frame, a
  click at the top reaches the game); the hint shows on every entry into the game from a non-game window (changed 2026-12-02 at the console) with his summon combination and takes
  no click; summon opens over the game and collapse leaves; the game key adds and removes with
  the line; Settings > Osd lists and removes; volume keys still show the OSD seal; exclusive
  fullscreen shows only the OSD and no hint.
- [x] **Step 4: Record** both halves in the quality file; STATUS, ROADMAP, journal; opus review
  of the branch (`superpowers:requesting-code-review`); ask Berke before merge.
