# Status

Updated 2026-12-01. Rewritten, not appended; old content goes to `journal/`.

## Now
- R0 to R3, R5, R7 languages, theme switch, settings window, identity r3 and the app icon are
  merged; history in `journal/2026-11.md`. R4, R6 and R7a are merged with console runs left.
  R7 part 2 (setup, update check, WPF import; ADR 0021) merged as `3a9cb89` on 2026-11-26.
- **Installed on this PC from the setup** (2026-11-26 00:21, build `40A12AC9...`): Plith runs
  from `C:\Program Files\Plith`, the old WPF install is gone. Eight real runs and three bugs
  fixed: `quality/2026-11-25-setup-first-run.md`.
- A dev `plith.exe` from `target\` now trusts the installed helper from the setup build; after a
  protocol change rerun the setup (or `install-osd.ps1` under sudo, Berke's yes).
- Label rule (Berke 2026-11-16): Turkish UI strings upper-case with Turkish rules; names from
  Windows or Voicemeeter with invariant rules ("DISPLAY", never "DİSPLAY").
- Engine: frame latency 2 (ADR 0008), tune `brisk`. R3 direction Ray Paneli (ADR 0007).
- **Theme worlds done** (ADR 0022, 0023; Gece, Halka, Firn, Kablo, Şerit as data packs),
  merged `a1621ad` 2026-11-29; details moved to `journal/2026-12.md`.
- Theme worlds console 2026-11-29 and its open checks: `journal/2026-12.md` (moved from here).
- Open: Berke's word on the matte collapsed Halka pill (`make-halka.ps1` writes dropped files).
- **Şerit tape merged** `41c8426` (2026-12-01), console 54 of 54 in the bar
  (`quality/2026-11-30-serit-tape-motion.md`).
- **Display and timing merged** `070601f` (2026-12-01, plan `plans/done/display-and-timing.md`):
  Ekran puts the island and the OSD on a chosen monitor (device path; primary when gone or over
  RDP), Kapanma 0.4/1/2/5 s, Ekranda kalma 1.5/3/5 s; protocol v3 `Prefs` (ADR 0026), crate
  `plith-monitor`. 2044 tests, clippy, opus review (Important fixed). Console: every delay and
  hold within 13 ms, 240 fps, 0 hitches (`quality/2026-12-01-display-and-timing.md`). Installed
  here from the branch setup. Owed: a second monitor. Rulings and minors: `journal/2026-12.md`.
- **0.4.2 published** 2026-12-03 (`282c1fa`, tag `v0.4.2`, release Latest, signed setup, CI
  green): game mode, hotkey hint, game list, island at the monitor top. 0.4.1 (2026-12-01)
  carried Şerit plus display and timing. In-app update 0.4.0 to 0.4.2 measured here, 6 s from
  install to the new island (`quality/2026-12-03-in-app-update.md`); this PC runs 0.4.2.
- **Game mode merged** `66bdf90` (2026-12-02, plan `plans/done/game-mode.md`, ADR 0027): in a
  game the island hides, clicks never open it, Ctrl+Alt+N summons it (refused in exclusive),
  the hint "AÇMAK İÇİN <keys>" shows for 3 s on every entry into a game and lets clicks through;
  a game list (game key, Settings > Osd). Console: `quality/2026-12-02-game-mode.md`. Rules
  changed at the console (every-entry hint, cover check, another monitor keeps the island) and
  every ruling: `journal/2026-12.md`. Owed: the game key and Osd list, the OSD seal in a game,
  a windowed and a second game, a second monitor. Follow-up: a sign when summon is refused in
  exclusive (OSD note, protocol change).
- **Island at the monitor top merged** (2026-12-03, ADR 0028): the island sits at rcMonitor.top,
  over top bars (Muelle's menu bar, a top taskbar); a keep-on-top guard every 100 ms re-raises
  it over unowned, non-transparent windows that touch the monitor top, with a fight brake
  (30 s doubling to 300 s). Berke checked with Muelle: above the bar, shelf drag and the snap
  bar fine. Owed: Magnifier or another higher-band window (brake path) on screen.
- **Order:** part B picker next.
- Builds and runs from the tool shell start under one hidden console (`Start-Process -WindowStyle
  Hidden`, then `WaitForExit`): the shell has no console, each child opened a window over games.
- **Parity builds** (ADR 0024): endpoint pinning (with the `config.ini` import), the R4b
  output picker, brightness hotkeys with a step, a summon hotkey. Spec approved 2026-11-29:
  `specs/2026-11-29-parity-builds-design.md` (Voicemeeter bus pin dropped). Part A (pin,
  hotkeys, step, Keys section) is **merged as `365ed9c`** and pushed (1992 tests at `a466a7e`). Task 9 console run 2026-11-29 (`quality/2026-11-29-parity-builds-measured.md`):
  hotkeys, taken, summon (also from Hidden, 240 fps, 0 hitches) and brightness measured; owed by
  hand: recorder edge keys (armed own combo, Alt+Space, F10, Esc, Delete; recording, the taken
  row text and fullscreen suppress measured 2026-11-30), taken row text, pin (Step 5).
  Follow-up: the settings card hover preview.
- **0.4.0 release (ADR 0025, Berke 2026-11-30): ships without the picker**, the owed console
  checks move after it. Gates: 1992 tests and clippy on `86ee610`; signed setup; the update from
  WPF 0.3.3 in Windows Sandbox (`quality/2026-11-30-sandbox-update-test.md`), which found and
  fixed two release blockers: every exe imported `VCRUNTIME140.dll` (static CRT now,
  `.cargo/config.toml`) and the elevated-start hand-over to medium failed on every PC
  (`IDispatch` first, `medium.rs`). Signing key backed up in 1Password `Projects`. CHANGELOG
  0.4.0 is the release body. Then 0.4.1 tests the in-app update.
- **Part B (output picker): probe PASS** 2026-11-30 over RDP with sound "On remote PC" (real
  outputs, Set S_OK, read-back matches): branch `worktree-agent-afd1c836624792461` (`9291a35`
  plus the record `7d6e9a7`, `quality/2026-11-30-r4b-probe-pass.md`), based on `86ee610`, 18
  commits behind main on 2026-12-01, not pushed. Next: plan, rows, error states, review, a real route switch.
- **Island in context** (`specs/2026-11-29-island-in-context-design.md`): brief changes, click
  pass-through (new ADR narrowing 0004), film and game modes, quiet dot, the game hotkey hint.
- **Idea (Berke 2026-11-24), not started:** Hidden idle look, hover slides down an info strip.
- **Owed on the console, Berke present** (any day): the relayout check (plan
  `display-relayout.md` Task 5: resolution and scale, RDP to console switch, resize over RDP,
  display-off hide); the settings console session (plan `r7-settings.md` Task 12, Task 11
  Step 1: gear click, every row live, German and back, city and a real fetch, OSD off and on,
  click-to-window delay, caret); identity r3 Task 5 Step 2 (title bar and taskbar icon). Known
  open: the quick page Playing preview title can vanish during its one-shot scroll; preview
  text is about 5 px at 1x.
- Still owed on screen, another day: weather on to `OKUMA`; osd Task 9 over a game (`--flyout
  hide`); 20 s ambient on the audio and media page (pages Task 18 Step 3) and the square-top look
  (Task 7a Step 5); audio-clarity Task 8 box; an Explorer restart with the tray icon; the tray
  icon look. Later: the guarded route write session.
- Console how-to: `query session` first; start release `plith.exe`, close it with `WM_CLOSE` to `Plith.Notch`.

## Open risks
- Update from WPF: the elevated-start relaunch (C2) is measured (Sandbox and this PC); still
  unmeasured are N1 (a compatibility "Run as administrator" flag), the UAC owner window, a
  standard user and the final build over a fresh 0.3.3.
- Setup links: tests expand 8.3 temp paths; production `register` / `uninstall` link-target
  compares are unchecked for a user with a short profile path.
- Halka: art decodes on the UI thread at start, on a theme switch and on a scale-class change
  (unmeasured); `gece-base.png` render fixture passes on CI's WARP today but is exact to 2 levels.
- Setup, unmeasured: a standard (non-admin) user (the UIAccess helper's level; the client trusts
  only a server strictly above it, so it may fail closed); the elevated-start relaunch (C2) and
  the UAC owner window; the update path past the check (download, signature, update screen,
  restart) until a newer release exists.
- Setup trust: the self-signed certificate goes into LocalMachine Root, so its private key can
  sign anything this PC (and every user's) will trust. It lives only in this PC's CurrentUser
  store; losing or leaking it is the risk. A real code-signing certificate replaces it before a
  wide release.
- Setup, parked before public release: N1 a "Run as administrator" compatibility flag on the
  setup makes the medium relaunch loop (fix: a marker argument); N2 SmartScreen blocking the
  relaunch fails silently (log only); N3 harmless. Deferred review minors:
  `quality/2026-11-26-r7-installer-deferred-minors.md`.
- Relayout unmeasured on a real display change (vblank wait on an output RDP removed, rebuild on
  the RDP to console switch, the flash of a rebuild). Review minors in
  `quality/2026-11-22-display-relayout-final-review.md`.
- First OSD show of a run: 1 hitch with present 11.6 ms after the prewarm (2026-11-19); root
  cause measured with osd Task 9.
- Not measured: what reaches the display at latency 2; the game cost of anything.
- Brightness flyout suppression (G5) is unverified and may hide Quick Settings while its slider
  moves: keep it off until measured on a laptop.
- A normal run wakes about 3 times a second on background threads (OSD supervisor, link worker);
  give-up lasts the whole session. Minors: `quality/2026-11-17-osd-wiring-final-review.md`.
- Residuals, low: pipe name squattable by another user (random `--pipe` per launch is the fix);
  a junction swapped on the log folder can leave an empty file.
- Collapse full 812 ms against Oyenza's 658 ms; one collapse hitch (8.3 ms) in most manual runs.
- Services contract for `crates/plith`: `start()` blocks, call it off the UI thread; subscribe
  first, then `snapshot()`; `set_waker` posts one WM_APP message.
- Unverified on hardware: Voicemeeter (not installed here), WMI brightness, a second monitor.
- R7a unverified: the Windows location path (IP via `ipapi.co` may be the real path), `lang=auto`
  when UI language and region differ, a real weather fetch through the app.
- Old branches: about 17 local branches (with `feature/serit-edge`) are merged; go on Berke's word.

## Recent decisions
- ADR 0026 Protocol v3 carries `Prefs`; a monitor is known by its device path
- ADR 0025 0.4.0 ships without the output picker and before the console list is done
- ADR 0024 Parity with WPF is a signed-off list, and WPF leaves before 0.4.0 ships
- ADR 0022 Themes are material worlds in data packs (supersedes 0007)
- ADR 0021 Plith installs with its own setup and an elevated worker
