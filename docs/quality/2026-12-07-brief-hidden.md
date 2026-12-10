# Brief in the Hidden look, measured on the PC (2026-12-07)

Branch `feature/brief-hidden`, release build of `25b83290`, Windows build 26300. Console session
(`query session`: console Active; log `remote false`), 240 Hz, Warp minimized, tune `brisk`.
No script moved the pointer; the demo driver triggered every motion.

## Gates

Every CI step ran locally on `25b83290`, and again after the minors (2321 passed): fmt, clippy `-D warnings`, the workspace suite (2320
passed, 0 failed), the structure check (931 files, 0 violations), the deps check and its test.

## Console run

`plith.exe --fixture banana --idle-look hidden --demo brief --exit-after-demo`, 20:09.

| Motion | Frames | fps | Hitches | Worst gap | Retargets |
|---|---|---|---|---|---|
| brief in 1 | 132 | 238.2 | 1 | 8.3 ms | 0 |
| brief out 1 | 185 | 240.0 | 0 | 4.2 ms | 0 |
| brief in 2 | 133 | 240.0 | 0 | 4.2 ms | 0 |
| brief out 2 | 185 | 240.0 | 0 | 4.2 ms | 0 |
| brief in 3 | 132 | 238.2 | 1 | 8.3 ms | 0 |
| brief out 3 | 184 | 238.7 | 1 | 8.3 ms | 0 |

Grow: visible 304 ms, full 554 ms. Shrink: visible 437 ms, full 771 ms. Draw p99 at most
0.77 ms, present p99 at most 0.70 ms. Inside the bar (240 fps, 0 to 1 hitches).

## By hand

Berke ran the branch build at the console in the Hidden look: volume held, mute, next track,
an output switch, and the switch in Settings > General off and on. His word: "evet iyi baya".
He asked for no change to the hold time (1.5 s) or the width (300 DIP).

## Final review

One reviewer on the whole branch: 0 Critical, 1 Important, 6 Minor.

- Fixed (`25b83290`): `MotionKind::classify` named the Hidden grow and shrink `collapse` and
  `expand`, because it compared against `REST` only. A test failed first, then passed.

Minors, fixed before the merge (2026-12-08):

1. `sheet::general::build` was 82 raw lines against the 80 limit; the switch row moved to
   `media_row`.
2. `defaults_write_all_four_keys` covered five keys; now `defaults_write_every_key`.
3. No feed test showed a track change growing the sliver in Hidden; added
   `hidden_track_change_grows_the_sliver`.

## Rulings made during the run

1. Task 1: the app's `stage()` kept its old expression until Task 3, so each commit builds.
2. Task 2: the row sits in Settings > General under Kapanma, not on the Osd page. On Osd it cut
   the games list from four rows to two; the Idle page had no room either (bottom 530 of 536).
3. Task 3: the media filter sits in `offer_brief` after `output_at` is set, so with the switch
   off a new output's own volume still settles silently for 300 ms.

## After 0.4.6 (2026-12-08)

The run above never pressed while the brief shrank back. On 0.4.6 such a press went to the OSD
seal (Berke found it within the hour). Fixed in PR #10, ADR 0031, shipped as 0.4.7. The `brief`
demo now presses 400 ms into the shrink. Console, Hidden, 00:53:

| Motion | Frames | fps | Hitches | Retargets |
|---|---|---|---|---|
| brief in | 132 | 238.2 | 1 | 0 |
| brief out | 185 | 240.0 | 0 | 0 |
| brief in (held) | 133 | 240.0 | 0 | 0 |
| brief out, turned back | 232 | 240.0 | 0 | 1 |
| brief out | 185 | 240.0 | 0 | 0 |
| brief in (track) | 133 | 240.0 | 0 | 0 |
| brief out | 185 | 240.0 | 0 | 0 |

By hand on 0.4.7 (2026-12-08): Berke checked volume down, the case 0.4.6 got wrong. It works.
