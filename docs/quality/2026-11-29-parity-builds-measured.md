# Parity builds part A, measured on this PC (2026-11-29)

Plan `plans/active/parity-builds.md` Task 9. Branch `feature/parity-builds` at `a466a7e`, release
build through `heavy-run.mjs` (1 m 01 s), started with `Start-Process -Wait` from the worktree's
`target\release`. Console session (`query session`: `console` Active), every run logs
`remote false`, 240 Hz, theme Halka.

How the rows were bound: not through the settings window. With Plith closed (`WM_CLOSE` to
`Plith.Notch`) a script wrote `hotkey_*` lines into `settings.ini`, then Plith started. Presses
came from two sources: Berke's own hands (brightness, 21:43:27 to 21:43:31) and a script that
sends Ctrl+Alt+key through `keybd_event` (keyboard only, the mouse was never touched).
`settings.ini` was backed up first; the idle look went to `hidden` for one run and back to `karot`.

## Measured
| Check | Result | Log |
|---|---|---|
| Unbound start | all three unbound | `hotkeys: summon=- unbound brighter=- unbound dimmer=- unbound` |
| Bound start | all three registered | `hotkeys: summon=ctrl+alt+n ok brighter=ctrl+alt+up ok dimmer=ctrl+alt+down ok` |
| Taken | a helper process held Ctrl+Alt+J with `RegisterHotKey` before start | `hotkeys: summon=ctrl+alt+j taken brighter=ctrl+alt+up ok dimmer=ctrl+alt+down ok` |
| Summon open, close | press opens, press closes | `hotkey: summon` then `motion expand: 176 frames ... 240.0 fps ... 0 hitches, worst gap 4.2 ms`; `hotkey: summon` then `motion collapse: 168 frames ... 0 hitches` |
| Summon from Hidden | opens and closes | `hotkey: summon` then `motion page: 172 frames ... 0 hitches`; `hotkey: summon` then `motion resize: 195 frames ... 0 hitches` |
| Brightness held | climbs at key repeat (about 30 ms a step), stops at 100 and at 0 with no write past the limit | `hotkey: brighter 90 -> 100`, then `dimmer 100 -> 90` ... `dimmer 10 -> 0`, `brighter 0 -> 10`; no `100 -> 100` or `0 -> 0` line |
| Brightness single press | one step per press, step 10 | `hotkey: brighter 50 -> 60`, `60 -> 70`; `dimmer 70 -> 60`, `60 -> 50` (level left at 50) |

The brightness service reported a level on this desktop (no `hotkey: no brightness device`),
so the external monitor path answers here. The log shows the requested level; whether the panel
changed is Berke's eye.

Summon from Hidden logs `page` and `resize` motions, not `expand` and `collapse`: the Hidden
look reaches the open scene by another transition. Both at 240 fps, 0 hitches.

## Measured 2026-11-30 (console, same build)
| Check | Result | Log |
|---|---|---|
| Summon over fullscreen | a script opened a borderless WinForms window over the primary monitor (foreground confirmed), pressed Ctrl+Alt+N, closed it after 3 s: no motion, no scene change | `suppression: ... fullscreen=true`, `hotkey: summon (suppressed)`, then `fullscreen=false` on close |
| Summon over Windows Terminal | the control: opens and closes | `motion expand: 176 frames ... 240.0 fps ... 0 hitches`; `motion collapse: 168 frames ... 0 hitches` |

| Recorder records live | a helper held Ctrl+Alt+J, `settings.ini` bound summon to it, Plith started; Berke opened settings (00:23:31) and recorded through the summon row: N, then K, then N; each re-registers at once and the new key toggles the island | `hotkeys: summon=ctrl+alt+j taken ...` at start, then `summon=ctrl+alt+n ok`, `summon=ctrl+alt+k ok`, `summon=ctrl+alt+n ok`, `hotkey: summon` after each |

Taken row text: in the first run the note was up only about 7 s (open 00:23:31, a new key at
00:23:38 clears it) and Berke missed it. A render of the Keys section with summon taken
(`render_sheet`, temporary facts edit, reverted) draws `Başka bir uygulama kullanıyor` under
`Adayı aç`. Second run (Plith restarted with Ctrl+Alt+J held, settings open 00:31:41): Berke saw
the text on screen ("evet oldu doğru"), then recorded Ctrl+Shift+N. Each
change logs its `hotkeys:` line twice (same millisecond): harmless, worth a look later.

The probe is a borderless window (what `ABN_FULLSCREENAPP` reports), not an exclusive
fullscreen game; the hotkey gate reads the same `fullscreen` flag either way.

## Owed (by hand, Berke at the console)
- Recorder, not in the 2026-11-30 log: its own combination while armed (no toggle); Alt+Space
  and F10 while armed open nothing; Esc cancels; Delete clears.
- Pin (Step 5): pin a second output, switch the Windows default, unplug and replug the pinned
  device, row `(bağlı değil)`.
