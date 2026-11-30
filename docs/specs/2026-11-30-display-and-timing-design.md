# Display choice and timing settings

Date: 2026-11-30. Status: proposals made in chat on 2026-11-30, Berke: "önerilerinle devam
edelim" (twice). Builder check owed before the plan. Asked by Berke the same day: "ekran
seçebilme olması lazım, hangisinde sunacağız" and "kaç saniyede kapanacağını vs belirleyen
şeyler ekleyebiliriz, ayarlar".

## Intent
A user with two or more monitors picks the one the island and the OSD live on; today both are
fixed to the primary monitor. And the two timings a user feels most, how long the open island
waits before it collapses and how long the OSD stays after a change, become settings instead
of constants.

## Today (measured in code, 2026-11-30)
- Island: `plith-shell/src/monitor.rs` `primary_monitor()` (`MONITOR_DEFAULTTOPRIMARY`), called
  at start (`plith/src/app.rs:108`) and on every relayout (`plith-shell/src/window/display.rs:58`).
  The relayout path already handles a monitor change: new rect, DPI, refresh rate, clock reopen
  (`Display::clock_changed`).
- OSD: `plith-osd` (UIAccess, separate process) places itself with its own
  `band::primary_monitor()` (`plith-osd/src/app.rs:48`, `:138` on a display change). It learns
  nothing about placement from the client; protocol v2 (`plith-ipc/src/message.rs`) carries
  `Hello`, `Level`, `Hide`, `Bye`, `Ping`.
- Collapse: `plith-core/src/input.rs:11` `COLLAPSE_DELAY_S = 0.4` after the pointer leaves;
  the app timer uses it as `COLLAPSE_MS` (`plith/src/app/input.rs:17`).
- OSD hold: `plith-osd/src/model.rs:12` `HOLD_S = 1.5`.
- WPF 0.3.3 had a monitor choice for the OSD only (`CustomPositionMonitorDeviceName`, the
  `\\.\DISPLAYn` name); the parity list left it out with the OSD position family.
- Settings: `plith-core/src/settings.rs` is at its limit; new keys go in a submodule, as part A
  of the parity builds did. The General section (`sheet/general.rs`) has four rows.

## Goals
1. **Display.** One setting, General section, row "Ekran": `Birincil ekran` (default, today's
   behaviour) or one connected monitor by its name. The island and the OSD both go there.
2. **Collapse delay.** General section, row "Kapanma": `0.4 sn` (default), `1 sn`, `2 sn`, `5 sn`.
3. **OSD hold.** Osd section, row "Ekranda kalma": `1.5 sn` (default), `3 sn`, `5 sn`.
4. All copy in the eight languages (ADR 0015), Turkish labels with the Turkish upper-case rule.

## Rules
- **Identity of a monitor.** Stored as the monitor's device path from `QueryDisplayConfig` /
  `DisplayConfigGetDeviceInfo` (`DISPLAYCONFIG_TARGET_DEVICE_NAME.monitorDevicePath`), shown by
  its `monitorFriendlyDeviceName` (fallback: "Ekran n"). Not the `\\.\DISPLAYn` GDI name, which
  renumbers after a reconnect or reboot. Resolved at use time to the GDI name and then the
  `HMONITOR` whose `szDevice` matches.
- **A chosen monitor that is gone** falls back to the primary until it returns, and the setting
  is kept, not erased (the same rule as the endpoint pin). The row shows the stored name with
  the word `BAĞLI DEĞİL`. A display change (`WM_DISPLAYCHANGE`, the existing relayout path)
  re-resolves, so plugging it back moves the island there without a restart.
- **The OSD follows the island.** The client sends the chosen device path to the helper; the
  helper resolves it itself with the same rules (it never trusts a rect from the client).
  Protocol v3 adds one message `Prefs { display: String, hold_ms: u16 }`, sent after `Hello` and
  on every change. A v2 helper refuses v3 (version byte), which is correct: the setup ships both
  exes together; a dev build after this change needs the setup (or `install-osd.ps1`) rerun.
- **Collapse delay** feeds `Collapse::remaining`/`due` and the app timer from the setting; the
  constant becomes the default. No change to how leave and enter are detected.
- **Choices are fixed lists**, not free numbers: a value read from the file that is not on the
  list snaps to the nearest choice.
- Live apply: every row takes effect at once (settings `Effects` flags), no restart.

## Non-goals
- Following the mouse or the foreground window to another monitor (needs polling or a hook;
  the game input path stays untouched).
- One island per monitor.
- A per-monitor position other than top centre.
- An open delay (the island opens on click; dwell is the island-in-context spec's subject).
- Importing WPF's `CustomPositionMonitorDeviceName` (a renumbering GDI name, OSD only).

## Anti-goals
- The island on a monitor the user cannot see after a change (gone monitor not falling back).
- The OSD on one monitor and the island on another.
- A setting erased because a monitor was unplugged for a day.
- A frame hitch from the move: the relayout path is measured today, it must stay 240 fps with
  0 to 1 hitches after a move.

## Acceptance
- Core: device path round trip, gone-monitor fallback choice, snapping of both delays, the
  `Prefs` encode and decode (incl. a v2 peer refused), unit tests.
- Measured on this PC's console: the island and the OSD on the second monitor (if one is
  connected; else owed), unplug and replug, each collapse delay timed from the log, each OSD
  hold timed from the helper's log. A `motion` line after a move inside the bar.
- `structure-check.mjs`, `clippy -D warnings`, fmt, full tests through `heavy-run.mjs`.

## Builder check (2026-12-01)
Every "Today" line matched the code. Corrections and decisions, which bind the plan:
- The collapse type is `CollapseTimer`; `remaining` and `due` take the delay as an argument.
- A gone monitor reads like the gone output pin: `<name> (bağlı değil)`, the same
  `OutputAbsent` word, not a new upper-case word.
- **Start order.** The monitor is read before settings load (`plith/src/app.rs:108` vs `:301`),
  so the start path pre-reads the display key; the island never starts on primary and jumps.
- **One resolver for both exes:** a new Windows crate `plith-monitor` (`MonitorInfo`,
  `primary_monitor`, the `QueryDisplayConfig` list and `monitor_for(path)`); `plith-shell`
  re-exports from it, `plith-osd` uses it. The pure choice (chosen, primary, gone; names
  numbered when two monitors share one) lives in `plith-core`.
- **Prefs on the wire.** A device path is up to 128 ASCII characters, over `MAX_LABEL` 64:
  `Prefs` gets its own 255-byte bound and `MAX_MESSAGE` grows from 144 to 272. `OsdLink` is
  latest-wins, so `Prefs` is not a slot message: the link keeps the last `Prefs` and writes it
  after every admitted `Hello`, so a restarted helper gets it back.
- **The OSD clock follows the monitor:** the helper reads the refresh rate of the resolved
  monitor, and its relayout carries the rate so the render thread reopens its clock.
- **The settings window opens on the island's current monitor**, not the start one.
- A settings change posts no `WM_DISPLAYCHANGE`: the island and the helper each post their own
  relayout after the change.
- Files store milliseconds: `display.collapse_ms` (400, 1000, 2000, 5000) and
  `display.osd_hold_ms` (1500, 3000, 5000); snapping on read is new (today only the WPF import
  snaps).
- Protocol v3 and the monitor identity get ADR 0026. Over RDP the list is empty and the
  resolver gives the primary.

## Left to the builder
File split inside the new modules, the log wording, the row order inside General, test layout.
