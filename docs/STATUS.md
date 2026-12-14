# Status

Updated 2026-12-14. Rewritten, not appended; old content goes to `journal/`.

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
- Older merges (theme worlds, Şerit tape, display and timing, 0.4.3, game mode, island at the
  monitor top) and their owed checks: `journal/2026-12.md`, "Moved from STATUS on 2026-12-09".
  Owed from them: Berke's word on the matte collapsed Halka pill, the game key and Osd list, a
  second monitor, Magnifier over the island, the output picker's two console checks.
- **Click pass-through built** (branch `feature/click-pass-through`, ADR 0032, plan
  `plans/done/click-pass-through.md`, record `quality/2026-12-09-click-pass-through.md`; not
  merged, push and PR are Berke's word): the collapsed island lets clicks through until the
  pointer rested 200 ms on it (Ctrl opens at once); a ready pill grows a small cue. Drag (file
  to the shelf) only when the left button was already down as the pointer came on; a press
  begun on the pill stays through. Berke by hand at the console: Ctrl and rest open, file drag
  to the shelf, tab under the pill, title bar drag all work. Console run of the `gate` demo: 21
  of 22 motions at the bar (one `ready out` after a collapse had 3 hitches in one run). Bug
  found by hand and fixed (`256919d3`): the demo channel was attached on every launch and kept
  the sampler off, now pinned by a test. Limits: touch and pen pass through; the first 200 ms;
  a very fast drag begun under 100 ms before the pill stays through.
- **Owed by hand for click pass-through:** a text selection across the pill, over a brief, in
  the Hidden look, a click right after a collapse, how content sits in the ready shape. Parked
  minors from the final review (`.superpowers/sdd/click-pass-through/final-review-report.md`):
  `demo_rest` ignores `gate_wants`; idle-check runs sample the pointer; log volume of
  `gate: sampling` lines; unnamed `FakeWindow` fields; slop boundary test at exactly 4.0.
- **0.4.7 published** 2026-12-08 (`8e31fb40`, tag `v0.4.7`, Latest, signed setup, CI green),
  an hour after 0.4.6 (`780b657b`, the briefs): in 0.4.6 a level that came while the brief
  shrank back went to the seal and stayed there (Berke: volume up fine, volume down the old
  look). Fixed in PR #10 (`5752e483`, ADR 0031). This PC runs the signed 0.4.7 from `target\`;
  installed is 0.4.5, the in-app update is Berke's to run. 0.4.5: journal.
  **Rule:** a change to window or message code is started on this PC before it ships; CI cannot
  see a window procedure panic. **Rule (2026-12-08):** a demo also presses between motions.
- **Briefs** (PR #6, #9, #10; ADR 0029, 0030, 0031; plans in `plans/done/`): a volume, mute,
  track or output change grows the idle pill into one brief (300 x 32 DIP, 1.5 s after the
  last change), in every look; `display.brief_media` (Settings > General) turns track and output
  briefs off. `quality/2026-12-07-brief-hidden.md`. Not by hand: brightness, a brief over a game.
- Kernel token leak (journal): 163,350 `Toke` on 2026-12-08, 33 h after the reboot (7330), about
  1.3 a second; trouble began near 615k, so reboot every 3 to 4 days. Driver unknown.
- **Click pass-through merged** 2026-12-11 (PR #11, `8e0103c9`, ADR 0032); released in 0.4.8.
- **desktop-shell asks** (its ADR 0002 to 0004, 0009): ADR 0033 island state publisher (0036
  adds the theme and accent), ADR 0034 kit staging (0035: stage 1 is a shared `FramePacer`, not
  a shared loop). All accepted by desktop-shell; stage 1 and the publisher are merged.
- **Kit stage 1 merged** 2026-12-13 (PR #12, `a9bbda5f`, ADR 0035, plan
  `plans/done/frame-pacer.md`); released in 0.4.8. `plith_render::FramePacer` is public and the
  island loop runs on it, no behaviour change. Console run `quality/2026-12-11-frame-pacer.md`:
  26 of 26 motions at 240.0 fps, 0 hitches, frame counts equal to `main`. Owed: the volume key
  brief on a build with it (next release run). Parked minors: errors are `String`, `Clocks` is
  `pub(crate)`.
- **0.4.8 published** 2026-12-13 (`f8606752`, tag `v0.4.8`, Latest): click pass-through and the
  frame pacer. Gates: CI green, all three exes `Valid`, setup SHA-256 `455CAAAE...80BD5` (same
  digest on GitHub). The signed `plith.exe` started here (OSD link, gate sampling on); its brief
  demo exited 3 (`skipped: user busy`, Dia full screen) and no volume key came in 5 minutes.
  Owed by hand on 0.4.8: a volume key brief, the click pass-through checks above.
- **Island state publisher merged** 2026-12-14 (PR #13, `8df39711`, ADR 0033, 0036, 0037,
  plan `plans/done/island-publisher.md`, record `quality/2026-12-14-island-publisher.md`):
  `Local\Plith.Island.<sid>` + `.Changed`, layout 1; only the guarded instance uses the live
  names, demo/idle-check/fixture runs publish under `.Probe`. State check by `island_peek`
  matches the derive table. Motion A/B at the console equal to `main` but at 60 Hz (monitor
  asleep). **Owed before 0.4.9:** the 240 Hz motion run, lock and unlock, exclusive fullscreen,
  a runtime theme switch. Parked: `island_peek` seq race (dev tool), two probe runs share a
  mapping, `Registry::resolve` per event.
- **Now:** nothing in flight.
- **Next:** 0.4.9 release run (after the owed checks), film mode, the quiet dot (order Berke's). Berke updates to 0.4.8 in
  the app. Idea: update check at start.
- Builds and runs from the tool shell start with `CreateNoWindow` (`ProcessStartInfo`, no `pwsh
  -File` wrapper): `Start-Process -WindowStyle Hidden` still opened Windows Terminal windows.
  Motion runs: minimize Warp first (54% of the GPU spoiled a run on both builds, 2026-12-03).
- Parity builds (ADR 0024) Part A and B merged and shipped; owed checks by hand (recorder edge
  keys, taken row text, pin, picker resize motion, G733 unplug) in `journal/2026-12.md`.
- **Island in context**, left: film mode, quiet dot.
- **Ideas, not started:** Hidden look, hover slides down an info strip (2026-11-24); a click on
  the media art brings the playing source to the front (2026-12-08; a window, not a tab).
- **Owed on the console, Berke present** (any day): the relayout check (plan
  `display-relayout.md` Task 5: resolution and scale, RDP to console switch, resize over RDP,
  display-off hide); the settings console session (plan `r7-settings.md` Task 12, Task 11
  Step 1: gear click, every row live, German and back, city and a real fetch, OSD off and on,
  click-to-window delay, caret); identity r3 Task 5 Step 2 (title bar and taskbar icon). Known
  open: the quick page Playing preview title can vanish during its one-shot scroll; preview
  text is about 5 px at 1x.
- Still owed on screen, another day: the OSD seal over a game by hand (ROADMAP idea); weather on to `OKUMA`; osd Task 9 over a game (`--flyout
  hide`); 20 s ambient on the audio and media page (pages Task 18 Step 3) and the square-top look
  (Task 7a Step 5); audio-clarity Task 8 box; an Explorer restart with the tray icon; the tray
  icon look.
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
- Old branches: 7 merged worktrees and their branches removed 2026-12-08; about 13 merged local
  branches and 2 worktrees (`theme-packs`, `plith-notch-loft`) remain; go on Berke's word.

## Recent decisions
- ADR 0037 Island state contract details
- ADR 0036 The island state carries the theme world and the accent
- ADR 0035 Kit stage 1 shares the frame pacer, not the render loop
- ADR 0034 The motion and render code becomes a shared kit, in three stages
- ADR 0033 Plith publishes its island state for a top bar below it
