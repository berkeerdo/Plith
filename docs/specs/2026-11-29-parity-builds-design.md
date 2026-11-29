# Parity builds: endpoint pin, output picker, hotkeys

Date: 2026-11-29. Status: approved by Berke 2026-11-29 ("önerilerinle devam"); builder check done (six
points, all settled in the text). Brainstorm in the parity builds session; Berke
handed the how to the proposals ("önerilerinle devam edelim"). Scope source: ADR 0024 and
`quality/2026-11-29-parity-wpf-031.md`.

## Intent
0.4.0 replaces WPF 0.3.x on every user's PC through the update. A 0.3.x user who relied on one of
these four features must not lose it on update: the endpoint the volume display follows, the
media output picker, brightness hotkeys with a step (the only brightness control on a desktop
with an external monitor) and a summon hotkey. This is parity, not new design: match what WPF
did where it still makes sense in the Rust island, and say so where it does not.

## Today (measured in code, 2026-11-29)
- Pin: `plith-audio/src/endpoints/pin.rs` `resolve_target` and `EndpointService::set_pin`
  (`endpoints/service.rs:399`) work; only an example calls `set_pin`. The app lists active
  endpoints as `EndpointFacts {id, name, kind}` (`plith/src/model.rs:50`).
- Voicemeeter: the volume display follows only the Windows endpoint
  (`plith-core/src/osd.rs:64`); nothing in Rust follows a Voicemeeter bus.
- Brightness: `BrightnessService::set_percent(u8)` (absolute, all displays, coalesced),
  `step_level` (`plith-system/src/brightness/step.rs`, unused). A level change by anyone already
  reaches the OSD helper through `feed_osd` (`plith/src/app/feed/osd.rs:27`).
- Hotkeys: no `RegisterHotKey` and no `WM_HOTKEY` anywhere. The UI window proc is
  `plith-shell/src/window.rs` `dispatch`; `ShellEvent` is handled in `plith/src/app/state.rs`.
  The only keyboard hook is the volume-key `WH_KEYBOARD_LL` (flyout suppression).
- Expand: `App::expand()` (`plith/src/app/input.rs:47`) is the click's own entry point.
- Settings window: sections `General, Look, Idle, Osd, About` (`plith-core/src/sheet.rs:60`),
  each a `build` function placing `Page` helpers (`toggle`, `choice`, `dropdown`, `button`,
  `field`). Keys reach the sheet as `WM_KEYDOWN` and `WM_CHAR` only (`sheet_window/proc.rs`);
  `WM_SYSKEYDOWN` (any Alt combination, F10) is not handled.
- Settings file: add a key in `Settings`, `apply`, `serialize`, a `SettingChange` and an
  `Effects` flag (`plith-core/src/settings/change.rs`); live apply runs through
  `app/state/live.rs` `apply_settings`. `settings.rs` is at 494 of 500 lines, so new keys go in
  a submodule.
- WPF import (`plith/src/settings_file.rs:75`) runs only when `settings.ini` does not exist.
- WPF 0.3.3 (`git show v0.3.3:src/Plith/...`): `[Audio] MonitoredWindowsEndpointId`,
  `MonitoredBusIndex`; `[Osd] SummonHotkeyMods/Key` (no repeat); `[Brightness]
  BrightnessStepPercent` (default 10, 1 to 50), `BrightnessUp/DownHotkeyMods/Key` (repeat while
  held). Mods use the `RegisterHotKey` bits (Alt 1, Ctrl 2, Shift 4, Win 8); 0 means unbound.

## Goals
1. **Endpoint pin.** One setting: the Windows output the volume display and the volume
   reading follow. "Varsayılan çıkış" (follow the Windows default) or one active endpoint. A pin
   whose device is gone falls back to the default until it returns (`resolve_target` already
   does this) and is kept, not erased.
2. **Summon hotkey.** One combination, unbound by default. A press toggles the island: collapsed
   opens it on the opening page through `expand()`, open (any page, the shelf) collapses it. No
   repeat while held.
3. **Brightness hotkeys.** Brighter and dimmer, each a combination, unbound by default. A press
   moves every display by the step from the current level (`step_level`, `set_percent`); holding
   repeats at the keyboard repeat rate. The change shows the way any brightness change shows
   today (the OSD path), nothing new is drawn.
4. **Brightness step.** A choice of %5, %10, %20; default %10.
5. **Import.** On a first run with a `config.ini`, the import also takes the pin endpoint id,
   the three combinations and the step (snapped to the nearest of 5, 10, 20).
6. **Output picker (R4b).** The media page lets the playing app's sound go to a chosen output,
   if and only if the console probe passes (part B).

## Non-goals
- **Voicemeeter bus pin: dropped.** Rust's display never follows a Voicemeeter bus, so a bus pin
  would first need a Voicemeeter-following display, which is a new feature, unmeasurable here
  (Voicemeeter is not installed). Recorded in the parity list as dropped with this reason.
- No second import pass for a PC that already has `settings.ini` (Berke's): he sets the new rows
  by hand once.
- No default bindings, no per-display step, no hotkeys beyond these three.
- No change to the volume keys or the flyout suppression.

## Anti-goals
- A hotkey that swallows a combination Berke uses in a game or another app without him binding
  it. Hence unbound by default.
- A recorder that leaves a hotkey firing while it records (pressing the old summon combination
  must record it, not toggle the island).
- A failed registration that looks bound. A taken combination must say so in the row.
- Any work on the input path of a running game: no new hook, no polling.

## Approaches
For the hotkey module (the only real choice of how):
- **A) `RegisterHotKey` on the `Plith.Notch` window (picked).** `WM_HOTKEY` gets an arm in shell
  `dispatch` and becomes `ShellEvent::Hotkey(HotkeyId)`. No new thread; Windows reports a taken
  combination (1409, `ERROR_HOTKEY_ALREADY_REGISTERED`); repeat or `MOD_NOREPEAT` comes free.
- B) Extend the volume `WH_KEYBOARD_LL` hook. It would catch a combination another app holds,
  but every key stroke would pass through our code and the hook timeout risk grows in games.
- C) A message-only window on its own thread. Survives a stalled UI thread, but the UI thread
  never draws and does not stall; it adds cross-thread posting for nothing.

## Design, part A: pin and hotkeys
**Combination model (`plith-core`, pure, tested).** `Hotkey { mods: Mods, vk: u16 }` with
`Mods` bits matching `RegisterHotKey`. Settings text form is readable and stable:
`ctrl+alt+b`, `win+shift+f9`, `ctrl+num+`; parse is case-insensitive and rejects a combination
with no modifier, a modifier-only key or an unknown key name; an empty value means unbound.
`from_wpf(mods: u32, vk: i32) -> Option<Hotkey>` for the import. A display label for the row
uses the key names Windows prints (`GetKeyNameText` is the shell's job; core holds the fallback
table for letters, digits, F1 to F24, arrows, numpad).

**Settings keys** (in `settings/hotkeys.rs` and `settings/pin.rs`, not in `settings.rs`):
`output_pin=<endpoint id>` (empty: default), `output_pin_name=<friendly name>` (written when
pinned from the row, so a gone device still has a name), `hotkey_summon=`, `hotkey_brighter=`,
`hotkey_dimmer=`, `brightness_step=10`. Each gets its `SettingChange`; one `Effects::hotkeys`
flag re-registers all three, `Effects::pin` calls `set_pin`. The pin is passed to the endpoint
service before `start()` (a pre-start `set_pin` is already stored and honoured,
`service.rs:303`); hotkeys register once the notch window exists.

**Registration (`plith-shell`).** A `hotkeys` module owns three fixed ids (1 summon, 2 brighter,
3 dimmer) on the notch window: `apply(&[(HotkeyId, Option<Hotkey>)]) -> Vec<(HotkeyId,
Bound)>` where `Bound` is `Ok`, `Taken` (1409) or `Failed(code)`. It unregisters then registers
each id; summon uses `MOD_NOREPEAT`. Results are logged one line per id, kept in app state
and handed to the sheet in its facts (a new field next to the endpoint list), the way every
other live value reaches it. `suspend()` unregisters all, `resume()` re-applies the last set.

**App.** `ShellEvent::Hotkey(id)`: summon toggles (`expand()` or the existing collapse path);
brighter and dimmer take the level the brightness display shows (`plith-core/src/osd.rs`
`reading`, the same number the ruler moves), `step_level(level, ±step)`, `Write::Brightness`,
which sets every display to that level, as the ruler already does. With no brightness device
the press does nothing and logs once.

Summon in other states: Hidden idle look and an idle fade open as from rest; while the island is
suppressed (fullscreen app, display off, locked session) the press does nothing, since over a
fullscreen app only the helper may draw (ADR 0002); the settings window being open does not
matter; while a recorder is armed all three are unregistered, so nothing fires.

**Settings window.** The pin row goes in the Osd section as a `dropdown`: "Varsayılan çıkış"
first, then active endpoints by name; a pinned endpoint that is gone stays listed as its saved
name plus "(bağlı değil)". A new section **Kısayollar** (between Osd and About) holds four rows:
Adayı aç / kapat, Parlaklığı artır, Parlaklığı azalt (three recorder rows) and Parlaklık adımı
(a `choice` of %5 %10 %20). Labels follow the Turkish upper-case rule and the eight languages.

**Recorder row (new `Page` control).** Shows the combination's label or "Atanmadı" and a status
line when the last registration was `Taken` ("Başka bir uygulama kullanıyor") or `Failed`.
Click (or Enter on focus) arms it: the label reads "Tuş kombinasyonuna bas", and the app calls
`hotkeys.suspend()`. While armed the sheet gets `WM_KEYDOWN` and `WM_SYSKEYDOWN` with the live
modifier state; a non-modifier key with at least one modifier commits, Esc cancels, Delete or
Backspace clears to unbound, losing focus cancels. `WM_SYSKEYDOWN` and `WM_SYSCHAR` are eaten
while armed (no system menu on Alt+Space, no menu mode on F10); outside recording they go to
`DefWindowProc` as today. Commit or clear writes the setting, which re-applies (resume). The
same combination on two rows: the newer commit wins and the older row becomes unbound.

## Design, part B: output picker (R4b)
What `b4dca35` holds: the app route read and set (`plith-audio/src/app_route*`, the
`IAudioPolicyConfigFactory` binding, session enumeration), the probe example, a pure route
model with matching and tests (`plith-core/src/app_route*`), media page route rows, feed
wiring and the eight-language strings. Not there: a measured Set, error states in the rows,
and a console run. Part B gets its own plan after the probe passes; the rules it starts from:
a route Plith sets is the user's choice and stays when Plith exits (as Windows' own app volume
settings do), choosing "Varsayılan" clears it, and a route whose device is gone is shown and
left to Windows' own fallback.

1. Rebase `worktree-agent-afd1c836624792461` (`b4dca35`) onto main.
2. **Console gate, Berke present:** run `probe_app_route` in a console session with at least
   two real outputs (`query session` first). Pass means Set with a real endpoint returns S_OK
   and the read-back names it.
3. Pass: finish the picker on the branch's route model (media page, `pages/media/route.rs`),
   review it against this spec's anti-goals, measure a route switch on the console.
4. Fail: the picker leaves 0.4.0. A new ADR records it with the probe output; the parity list
   moves it to dropped. Part A does not wait on part B either way. The release does: ADR 0024
holds 0.4.0 until the builds and the gate are done, so a probe not yet run holds 0.4.0, and
only a failed probe releases it without the picker.

## Acceptance
- Core: parse, format, `from_wpf`, step snapping and the import keys covered by unit tests.
- Measured on this PC (console not needed for hotkeys): each hotkey bound, pressed, logged;
  a taken combination shows its status; recording the bound summon combination records it;
  brightness hotkeys move the level (WMI path unverified here: the real check is a laptop or
  a DDC monitor, listed as owed if not available); pin to a second output and unplug it.
- `structure-check.mjs`, `clippy -D warnings`, fmt, full tests through `heavy-run.mjs`.

## Left to the builder
File split inside the new modules, the exact recorder drawing within the sheet's existing
row style, the log wording, test layout, the order of part A tasks.
