# Island state publisher: design

Date: 2026-12-13. Decisions: ADR 0033 (the channel), ADR 0036 (theme and accent fields). This
spec fixes what the ADRs left open and where the code goes. Reader: desktop-shell (its ADR 0004,
0009), whose menu bar sits below the island and leaves a gap for it.

Amended by ADR 0037 (2026-12-14), which wins where they differ: the exit write also sets
`phase = Hidden`; both objects carry the owner `O:<sid>`; runs without the single-instance
guard publish only under the `.Probe` names; adoption re-applies the descriptor.

## Intent
A top bar needs the island's collapsed size, its monitor, its phase, the situation, the world
and the accent, and needs to know when any of them change or Plith is gone. Today it finds the
window with `FindWindow("Plith.Notch")` and guesses the width. After this ships it reads one
struct from a per-user shared mapping and waits on one event.

## Goals
- Plith writes the struct on the UI thread on every field change, never per painted frame.
- desktop-shell reads it with the same Rust type through its pinned git rev on `plith-core`.
- A crash, a normal exit and a restart are all visible to the reader without a heartbeat.

## Non-goals
- No reader in desktop-shell (its own work). No Plith reading anything back.
- No change to the OSD pipe or `PROTOCOL_VERSION`.
- No islands on several monitors; no per-frame shape stream; no kit stage 2.

## Anti-goals
- A hitch in a motion run because of the publisher. Writes happen at edges only, on the UI
  thread, and never touch the render thread.
- A rest rect that jitters with the ready cue, a hint line or a brief.

## Decisions beyond the ADRs (calls made in this design)
1. **Situation values:** `Normal`, `Game`, `GameExclusive`, `Fullscreen`, `Away`. `Fullscreen`
   is new: `Situation::OtherFullscreen` (a video, F11 browser, a presentation) has no ADR value.
   `Away` = locked or display off (`Suppression`). A remote session is not `Away`: the island
   is shown over RDP.
2. **Phase values:** `Collapsed`, `Brief`, `Expanded`, `Hidden`. `Hidden` means the window is
   not on screen: presence `Island::Away` (a game or fullscreen in front) or suppression away.
   The Hidden **look** (200 x 3 sliver) is `Collapsed`; its rest rect is the sliver. A hint is
   `Collapsed`; a summoned island is `Expanded` or `Collapsed` as it really is, with the
   situation still `Game`. Precedence: Hidden, then Expanded, then Brief, then Collapsed.
3. **Rest rect:** the plain collapsed shape of the current look
   (`shapes::plain(rest_shape_for(look, false, false, false))`: `REST` or `REST_HIDDEN`, never
   `BRIEF`), not `Scene.rest`, so it does not move with the ready cue, a hint or a brief; during
   a brief it keeps the `REST` width. In physical pixels:
   `x = surface.x + round(ox * scale)`, `y = surface.y + round(oy * scale)`,
   `w = round(w * scale)`, `h = round(h * scale)`, origin from `SurfaceLayout::island_origin`.
   No hit outset. It changes only with the look, the display or the scale.
4. **Edges, not settles:** a phase is written when the app decides it (`expand_on`,
   `collapse_now`, brief show and end, `apply_island`, `on_suppression`), not when the springs
   settle. The bar does not reflow on a phase (desktop-shell 0002), and the rest rect is a
   computed value, not an animated one, so no settle event is needed and no `ShellEvent` is added.
5. **Monitor rect:** `Display` gains `monitor_rect` (from `MonitorInfo.rect`, which
   `relayout_to` already has and drops). A display change is a field change.
6. **Accent:** `ResolvedTheme` gains `wanted_accent: Rgb` (the result of `wanted_accent`);
   `flow_collapsed` is `resolved.collapsed.flow`. Written from one helper called at the three
   theme apply sites (`state/live.rs`, `state/accent.rs`, `state/theme.rs`).
7. **`layout` starts at 1** with the 0036 fields included: a 0033-only layout never shipped.
8. **Exit:** the `ShellEvent::Closing` arm writes `situation = Away`, `hwnd = 0` and signals.
   A panic posts `WM_CLOSE`, so it passes there too; a hard crash is the process handle.
9. **DACL:** the OSD pipe's `pipe_sddl(sid)` from `plith-ipc::security` (user full access,
   medium no-write-up label); `plith-shell` takes a dependency on `plith-ipc` (no cycle).
10. **Restart:** the names stay the same across runs. A new Plith that finds the mapping already
    there and owned by this user adopts it: it makes `seq` even (a crash mid-write left it odd)
    and rewrites every field with its own `pid` and `create_time`. A reader re-checks `pid` and
    `create_time` on every signal and reopens the process handle when they changed (desktop-shell
    0009 already says so).
11. **One reader per event:** the event is auto-reset (ADR 0033), so a second waiter would steal
    the bar's wakeups. `island_peek` therefore does not wait on the event: it polls `seq` every
    50 ms and waits on the process handle. The contract says one event waiter, the bar.
12. **Reader rights:** a same-user reader at medium or higher integrity (elevated same user is
    fine); `GA` for the user covers `SYNCHRONIZE` on the event and `FILE_MAP_READ` on the view.
    Another user or a service is not a supported reader.
13. **Ordering:** `publish_island` runs in `on_display_changed` after the app took the new
    `Display` (the shell emits `DisplayChanged` after `relayout_to`), so the rect and monitor are
    current; a transient extra write is harmless. The publisher lives in `App` and drops after
    the message loop, so the `Closing` write lands before its handles close.
14. **Release:** merged after a console check, shipped alone as 0.4.9 (Berke's word on the
    release run), and desktop-shell (`dshell-bar`) is told the merge commit.

## Derive table
Inputs: suppression away (locked or display off), presence `Island`, expanded, brief showing,
`Situation`. First matching row wins.

| Inputs | phase | situation |
|---|---|---|
| suppression away (any game or not) | Hidden | Away |
| presence `Away` | Hidden | from situation |
| expanded (incl. summoned and open) | Expanded | from situation |
| brief showing | Brief | from situation |
| otherwise (shown, hint, summoned and collapsed) | Collapsed | from situation |

Situation mapping: `Desktop` to `Normal`, `Game { exclusive: false }` to `Game`,
`Game { exclusive: true }` to `GameExclusive`, `OtherFullscreen` to `Fullscreen`. Closing
writes `Away` with `hwnd = 0` whatever the inputs.

## The struct (`plith-core`, new module `island_state`)
`#[repr(C)]`, fixed size, all integers little endian native, handles as `u64` so 32- and 64-bit
readers agree:

| Field | Type | Note |
|---|---|---|
| `layout` | `u32` | 1 |
| `seq` | `u32` | seqlock, odd while writing |
| `pid` | `u32` | |
| `phase` | `u8` | enum above |
| `situation` | `u8` | enum above |
| pad | `[u8; 2]` | zero |
| `create_time` | `u64` | `GetProcessTimes` creation FILETIME |
| `hwnd` | `u64` | 0 after a normal exit |
| `monitor` | `u64` | `HMONITOR` |
| `monitor_rect` | `[i32; 4]` | left, top, right, bottom, physical px |
| `rest_rect` | `[i32; 4]` | same |
| `theme_id` | `[u8; 32]` | UTF-8, zero padded |
| `accent_wanted` | `[u8; 4]` | R, G, B, 0 |
| `flow_collapsed` | `[u8; 4]` | R, G, B, 0 |

The core module holds, pure and unit tested:
- the value type `IslandState` with `PartialEq` (the app compares before writing);
- `Phase` and `SituationCode` with `from_u8` that maps unknown values to a safe default;
- `derive(inputs) -> IslandState` for the phase and situation precedence rules;
- the seqlock over a `[AtomicU32; N]` word view: `publish(words, &state)` and
  `read(words) -> Option<IslandState>` (retries a bounded number of times, `None` if `layout`
  is not 1). A threaded test races a writer against readers and asserts no torn value.
Names: `MAPPING_NAME_PREFIX = "Local\\Plith.Island."`, event suffix `.Changed`.

## Windows side (`plith-shell`, new module `island_publisher`)
- `IslandPublisher::create(sid)`: `CreateFileMappingW` (page file, `PAGE_READWRITE`, the struct
  size) and `CreateEventW` (auto-reset) with the SDDL above. On `ERROR_ALREADY_EXISTS`, read the
  mapping owner; another user's owner means no publishing and one log line. Failure to create
  is logged and the app runs without a publisher.
- `write(&IslandState)`: seqlock publish into the view, then `SetEvent`.
- A process creation time helper (`GetProcessTimes` on the current process).
- A dev reader `crates/plith-shell/examples/island_peek.rs`: opens the mapping, prints the struct
  at start and whenever `seq` moved (polled every 50 ms, decision 11), and waits on the Plith
  process handle too. Used for the console
  check; it is also the reference for desktop-shell's reader.

## App side (`plith`)
An `IslandPublish` field in `App` holding the publisher and the last written state; one method
`publish_island(&mut self)` that derives the state and writes only on a change. One hook covers
every edge of decision 4, the display and the theme: it runs at the end of `App::on_event`
(every edge, timer, wake and accent poll arrives as a `ShellEvent`; the render thread's
per-frame shape posts do not), plus once at start when the window exists. `Closing` writes the
exit state instead. The comparison is a 112-byte equality, cheap next to any event.

## Verification
- Unit: core encode, derive, seqlock race; app tests with a fake publisher that count writes
  (a motion writes once per edge, not per frame).
- Console, with `island_peek` running: start, expand and collapse, a brief, the Hidden look, a
  world switch, an accent pick and a Windows accent change, a game or the demo situation, lock
  and unlock, a monitor or scale change if available, a normal quit (`Away`, `hwnd = 0`), a kill
  (the process handle fires).
- One demo motion run at the bar (240 fps at 240 Hz, 0 to 1 hitches) to show no cost.
- CI steps locally before merge: fmt, clippy, tests, structure, deps.

## Left to the builder
Module split within the file limits, the retry bound of the reader, test names, where the
`island_peek` output goes, log line wording.
