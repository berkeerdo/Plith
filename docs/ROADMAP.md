# Roadmap: Plith in Rust

Design: `specs/2026-11-14-rust-rewrite-design.md`. WPF history: `archive/wpf/ROADMAP.md` (WPF removed 2026-11-29, ADR 0024).
Status: `✅ done, actual` / `🔄 in progress` / `⬜ next` / `⬜ waiting on <x>`.

| Phase | Scope | Owner | Estimate | Status |
|---|---|---|---|---|
| R0 Setup | Docs layout, ADRs, design doc, workspace, lints, structure check, CI | master | 1 session | ✅ done, 1 session (CI green on 0155a6d) |
| R1 Engine slice | Empty island, spring morph, frame clock, hit testing, motion log, demo driver; measured on console at 240 Hz | lane `engine` | 4 to 6 sessions | ✅ done, 1 lane session (merged 1aabe4a; ADR 0003 to 0006) |
| R2 Services | `plith-audio`, `plith-media`, `plith-system`, headless, each with a hardware probe | lane `services` | 3 to 5 sessions | ✅ done, 1 lane session (merged 4b50e83; Voicemeeter and WMI unverified on hardware) |
| R1b Engine under load | Missed vblanks while a game runs behind, collapse and page durations, topmost IME skip | lane `engine` | 1 to 2 sessions | ✅ done, 1 lane session + console run (merged e20201c; ADR 0008) |
| R3 Visual direction | Resting pill, tab bar, four pages, type, icons (praxvon-direction, impeccable) | master + Berke | 2 sessions | ✅ done, 1 session (Ray Paneli, ADR 0007, mock in `design/r3/`) |
| R4 Pages | Tab bar, audio, media, system on the engine | lane `pages` | 4 sessions | 🔄 code merged (b6bd801, 1 lane session + 1 merge fix round; ADR 0010 to 0012); console run left |
| R4b Media output picker | Per-app output routing (undocumented IAudioPolicyConfig); R4 shows the route read-only | master + subagents | 1 session | 🔄 merged `c016d4d` 2026-12-03, shipped in 0.4.3 (part B of the parity builds, plan `plans/done/output-picker.md`); console left: its resize motion with Warp minimized, the G733 unplug |
| R5 Shelf | In-process OLE drag in and out | master + subagents | 2 sessions | 🔄 code merged (e3aa5da, part of 1 session; ADR 0018); on screen left |
| Theme switch | Görünüm section, four palettes live | master + subagents | not estimated | ✅ merged 104e904, seen on screen by Berke 2026-11-24 |
| R6 OSD helper | UIAccess band window, pipe, signing, flyout hardening | lane `osd` | 2 to 3 sessions | 🔄 code merged (4aca03e, 1 lane session + 2 review rounds; ADR 0009); console run over a game left |
| R7a Karot idle look | Pill looks, welcome view, settings and play files, tr/en table, weather service | master + subagents | not estimated | 🔄 code merged (3ee8b05, 2 sessions incl. direction pass; ADR 0014); console run left |
| R7 languages | Eight languages from one table, OSD muted word over the pipe | master + subagents | not estimated | ✅ done (merged 3a281c2; ADR 0015; console 2026-11-18) |
| Console fix round | Home mark, speaker glyph, title scroll, ruler drag, OSD prewarm (from the 2026-11-18 console) | master + subagents | not estimated | ✅ done, 2 sessions incl. console check (merged 397e7d9; ADR 0016) |
| R7 Settings window | Genel, Boşta, OSD, Hakkında window; quick page behind a gear; live apply and atomic save | master + subagents | not estimated | 🔄 code merged (c7e693a, 1 session: brainstorm, spec, plan, 10 tasks, final review; ADR 0017); console run left |
| R7 Parity | Settings, tray, installer, parity check against WPF 0.3.1, WPF removed | master + subagents | 3 sessions | 🔄 part 1 merged (ae94753: tray, version, autostart); part 2 merged (3a9cb89: setup, uninstall, config.ini import, update check; 2 sessions incl. 8 real runs, 3 bugs found there; ADR 0021); parity list signed off and WPF removed 2026-11-29 (ADR 0024, `quality/2026-11-29-parity-wpf-031.md`, 1 session); parity builds part A (pinning, brightness and summon hotkeys) merged `365ed9c`, part B (output picker) merged `c016d4d`, shipped in 0.4.0 and 0.4.3; left: the console gate (recorder edge keys, taken row text, pin) |
| Theme worlds and settings r2 | Every theme a material world (Halka, Firn, Kablo, Şerit, plain Gece; York, Sodyum, Kağıt retired), themes as data packs, settings r2 with a visual theme section (Berke 2026-11-26) | master + subagents | not estimated | ✅ plans 1 and 2 merged `3b868f6` (2026-11-26, one day each); plan 3 part A (settings r2) merged `c03d77d` (2026-11-28, two days); part B (Firn, Kablo, Şerit) merged `a1621ad`, measured on the console 2026-11-29 (two days, incl. Higgsfield art and task B5b outside the plan: the bottom reserve key) |
| Island in A Halka | The installer's material, themes and motion in the island (Berke 2026-11-25); the first theme world built | master + subagents | not estimated | ✅ merged `3b868f6`, tuned `f6cccfe`, measured on the console 2026-11-26 and 27 (three days; plus a fix round outside the plan: the pill raster replaced by a gradient on the island's outline) |
| Island in context | Brief changes in the idle pill (volume, track, output), clicks pass through unless the pointer rested, film and game modes with a per-game list, quiet dot (Berke 2026-11-29) | master + subagents | not estimated | ⬜ partly: game mode and the hotkey hint ✅ merged `66bdf90` 2026-12-02 (2 days, plan `plans/done/game-mode.md`); brief changes ✅ PR #6 2026-12-07 (3 days) and brief in Hidden ✅ PR #9 2026-12-08 (1 day, plans in `plans/done/`), shipped in 0.4.6; click pass-through ✅ built 2026-12-09 (ADR 0032, plan `plans/done/click-pass-through.md`, 1 day), merged PR #11 2026-12-11; film mode and one volume look ✅ PR #15 2026-12-27 (ADR 0039 to 0041, 12 days, plans in `plans/done/`), not released; left: quiet dot; spec `specs/2026-11-29-island-in-context-design.md` |

## Settled scope (2026-11-14)
- Inside exclusive fullscreen games only the OSD shows (ADR 0002).
- The accent picker is dropped; four fixed colour themes instead (ADR 0007). Weather came back
  with the idle look, off by default (ADR 0014, Berke 2026-11-17).

## Ideas, not planned (Berke 2026-11-26)
- A marketplace with a theme designer and plugins, later. Theme worlds are therefore built as
  data packs (palette, material rasters, motion parameters), so a designer and a store can sit
  on top without engine changes.
- Windows notifications shown in the island. Reading them needs `UserNotificationListener`,
  which needs package identity (a sparse package for the unpackaged exe) and the user's consent;
  Windows still shows its own toast beside it. Hiding it has no official API; proposed route
  (Berke agreed 2026-11-26): per-app "show banners" off while the notification centre keeps
  them, set by Plith per app the user picks (undocumented registry value, measure on this PC
  first). Do Not Disturb is the global fallback the user turns on. Berke 2026-12-05 prefers
  the user-driven form: Plith shows notifications at the top, and tells the user where to turn off
  Windows' own banners (a link to `ms-settings:notifications`), so Plith only reads and writes
  nothing undocumented. Research before any brainstorm.
- The OSD seal drawn like the brief (Berke 2026-12-09). In a game the island is hidden, so a
  volume change still shows the older seal, not the brief of 0.4.6. The seal in `plith-osd`
  would take the brief's shape and motion, which also works in exclusive fullscreen. Rejected:
  showing the island over a game for the brief (breaks "in a game the island hides", no use in
  exclusive). First look at the seal over a game by hand, which is still owed.
