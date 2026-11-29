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

## Owed (by hand, Berke at the console)
- Summon with a fullscreen app open: nothing happens, log `hotkey: summon (suppressed)`.
- Recorder in the settings window: arm summon and press its own combination (records, no
  toggle); Alt+Space and F10 while armed open nothing; Esc cancels; Delete clears.
- The taken row text `Başka bir uygulama kullanıyor` on screen (the log half is measured above).
- Pin (Step 5): pin a second output, switch the Windows default, unplug and replug the pinned
  device, row `(bağlı değil)`.
