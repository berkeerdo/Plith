# Island state publisher, measured on the PC (2026-12-14)

Branch `feature/island-publisher` (ADR 0033, 0036, 0037), release build of `9ae6c654`.
Windows build 26300. Session over RDP (`rdp-tcp#0`, scale 1.0, monitor 1800 x 1130).

## Gates

Every CI step ran locally on the fixed tree, capped at 4 build jobs and 4 test threads: fmt,
clippy `--workspace --all-targets -D warnings`, the workspace suite (0 failures), the structure
check (967 files, 0 violations), the deps check and its tests. A whole-branch review found one
CI blocker (the deps rule did not allow `plith-shell -> plith-ipc`) and one measurement gap
(demo runs had no publisher); both are fixed and re-reviewed.

## State check (no mouse, `island_peek`)

Driven by the demo script and the window message a tray quit sends; nothing moved the pointer.
Each line is one `seq` step; no line repeated while nothing changed.

| Run | Lines seen | Matches the derive table |
|---|---|---|
| Probe, Gece, default look: `expand`, `collapse`, `volume 30`, `fullscreen on` with a foreground game, `fullscreen off`, exit | Collapsed, Expanded, Collapsed, Brief, Collapsed, Hidden + Game, Collapsed, Hidden + Away + hwnd 0, `exited` | yes |
| Probe, `--theme halka --idle-look hidden`: `expand`, `collapse`, exit | rest 200 x 3, `theme=halka`, `accent_wanted=#000000` (Halka's flow colour), `flow_collapsed=#caff33` (the pill keeps Gece's lime) | yes |
| Live name, guarded instance: start, `WM_CLOSE` | Collapsed + Normal, then Hidden + Away + hwnd 0, then `exited` | yes |
| Live name, second start adopts the mapping, then killed | Collapsed + Normal (seq goes on from 4 to 6), then `exited` with no Away line | yes |

`rest_rect` is 200 x 32 in the default look and 200 x 3 in the Hidden look at scale 1.0, and
never followed the brief or the expansion. The probe runs used `--fixture banana`, so the
`volume` step did not touch the real volume.

## Not measured yet

- Motion run at the bar (240 fps, 0 to 1 hitches): needs a console session; over RDP Windows
  turns animation off. Demo runs now publish under `.Probe`, so that run will pay the cost.
- Lock and unlock (`Hidden` + `Away`): would lock the remote session.
- A real game or another app in exclusive fullscreen (`GameExclusive`, `Fullscreen`); the
  demo covers `Game` only.
- A world switch and an accent pick while running (covered by unit tests; here only at start).
- A scale other than 1.0, and the elevated-then-medium start the review suggested.
