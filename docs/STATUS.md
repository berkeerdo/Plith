# Status

Updated 2026-11-29. Rewritten, not appended; old content goes to `journal/`.

## Now
- R0 to R3, R5, R7 languages, theme switch, settings window, identity r3 and the app icon are
  merged; history in `journal/2026-11.md`. R4, R6 and R7a are merged with console runs left.
- **R7 part 2 merged as `3a9cb89`** (2026-11-26; setup, update check, WPF import; ADR 0021,
  plan `plans/active/r7-installer.md`). Detail moved to `journal/2026-11.md`.
- **Installed on this PC from the setup** (2026-11-26 00:21, build `40A12AC9...`): Plith runs
  from `C:\Program Files\Plith`, the old WPF install is gone. Eight real runs and three bugs
  fixed: `quality/2026-11-25-setup-first-run.md`.
- A dev `plith.exe` from `target\` now trusts the installed helper from the setup build; after a
  protocol change rerun the setup (or `install-osd.ps1` under sudo, Berke's yes).
- Label rule (Berke 2026-11-16): Turkish UI strings upper-case with Turkish rules; names from
  Windows or Voicemeeter with invariant rules ("DISPLAY", never "DİSPLAY").
- Engine: frame latency 2 (ADR 0008), tune `brisk`. R3 direction Ray Paneli (ADR 0007).
- **Theme worlds done** (spec `specs/2026-11-26-theme-worlds-design.md`, ADR 0022, ADR 0023):
  Gece, Halka, Firn, Kablo, Şerit ship as data packs; text contrast per pixel (ink 7, muted
  4.5, faint and flow 3); 1 MB embedded, 9 MB decoded at 2x per pack. Plan 3 (`plans/done/
  theme-worlds-r3.md`): part A merged `c03d77d`, **part B merged `a1621ad`** and pushed
  (2026-11-29). New pack keys: `floor.anchor`, `edge.height`, `overlay.<name>`,
  `floor.reserve_bottom` (Firn and Kablo 40: text stays clear of the bottom strip). Signatures
  layers, tension, feed; Şerit draws flow as punched holes. Checks at merge: 1906 tests, clippy
  all targets, fmt, structure, deps, release build. Rulings B1 to B16 and the review record in
  `journal/2026-11.md`.
- **Console 2026-11-29** (`quality/2026-11-29-theme-worlds-motion.md`): every world inside the
  bar (240 fps, 0 to 1 hitches) except one Şerit collapse with 2 (present stall, not repeated in
  a rerun); idle 1 wake per 60 s. Not done, Berke moved on: live switch between worlds while
  open, Kablo collapsed pill with a scrolling title, Firn reopen mid-collapse, his look at the
  openings (nothing tuned). Comps r2 rasters in `docs/design/themes/r2/`; strip art scripts in
  `docs/design/themes/<id>/make-<id>.ps1`.
- Berke's word on the matte collapsed Halka pill is open; `make-halka.ps1` still writes the
  dropped pill files.
- **Parity signed off, WPF removed** (2026-11-29, ADR 0024, list
  `quality/2026-11-29-parity-wpf-031.md`): `src/`, `tests/`, `Plith.slnx`, 29 WPF scripts and
  `tools/` left; `docs/wpf` is `docs/archive/wpf`; WPF code lives at tags `v0.3.1` to `v0.3.3`
  (last public release 0.3.3, fixes only after 0.3.1). Branch `feature/shelf-one-surface`
  deleted, its tip kept as tag `archive/shelf-one-surface`.
- **Next: parity builds** (ADR 0024): endpoint pinning (with the `config.ini` import), the R4b
  output picker, brightness hotkeys with a step, a summon hotkey. Spec approved 2026-11-29:
  `specs/2026-11-29-parity-builds-design.md` (Voicemeeter bus pin dropped). Part A (pin,
  hotkeys, step, Keys section) is **merged as `365ed9c`** and pushed (1992 tests at `a466a7e`). Task 9 console run 2026-11-29 (`quality/2026-11-29-parity-builds-measured.md`):
  hotkeys, taken, summon (also from Hidden, 240 fps, 0 hitches) and brightness measured; owed by
  hand: recorder edge keys (armed own combo, Alt+Space, F10, Esc, Delete; recording, the taken
  row text and fullscreen suppress measured 2026-11-30), taken row text, pin (Step 5). Part B (output
  picker) waits on its probe. Then the console gate and public 0.4.0 (0.4.1 tests the update).
  Follow-up: the settings card hover preview.
- **Then: the island in context** (spec `specs/2026-11-29-island-in-context-design.md`,
  approved 2026-11-29): brief changes in the idle pill, click pass-through without dwell (a new
  ADR narrowing 0004), film and game modes with a per-game hotkey and list, quiet dot. Part 1
  (brief changes) gets the first plan. It now also owns two WPF features: show on track change
  (part 1) and hide during fullscreen video (film mode). Berke may move it ahead of the builds.
- **New idea (Berke 2026-11-24), not started:** in the Hidden idle look, hover slides down a
  small strip with info; every idle look gets a choice of what its details show. Brainstorm first.
- **R4b output picker: parked** on branch `worktree-agent-afd1c836624792461`, commit
  `b4dca35` (until 2026-11-29 it was uncommitted in that worktree only; based on old main
  `183590d`, rebase before use): probe Set to `Remote Audio` gave `E_INVALIDARG` over RDP; rerun
  with real outputs on the console before any UI work.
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
- Console how-to: `query session` first; release `plith.exe` is a GUI exe, so start it with
  `Start-Process -Wait`; close it with `WM_CLOSE` to class `Plith.Notch` (clean `exit 0`).

## Open risks
- Update from WPF 0.3.1: its updater downloads `Plith-Setup-*` and starts it elevated
  (`runas`), so every old user enters the setup's unmeasured elevated-start relaunch (C2, N1).
  Test it once (install 0.3.1, press update) before the first release.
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
- Old branches: `feature/notch-in-loft` is merged (worktree `C:\Projects\plith-notch-loft`
  outside the repo); about 16 more local branches are fully merged and can go on Berke's word.

## Recent decisions
- ADR 0022 Themes are material worlds in data packs (supersedes 0007)
- ADR 0021 Plith installs with its own setup and an elevated worker
- ADR 0020 The settings window marks the selected section in the theme's flow colour
- ADR 0019 The app icon is a lime speaker-fabric tile with a black source
- ADR 0018 A file drag over the island opens the shelf
