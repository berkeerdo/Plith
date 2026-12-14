# 0037 The island state contract, in detail

Date: 2026-12-14. Status: accepted (Berke, on the spec's proposals); amends 0033 (values, exit,
readers) and 0036 (which id). Spec `specs/2026-12-13-island-state-publisher-design.md`.

**Context:** Building the publisher of ADR 0033 and 0036 met questions the two ADRs leave
open: the code has a fullscreen situation the ADR has no value for, "Hidden" names both a phase
and an idle look, the collapsed shape moves with a ready cue and a brief, a crash can leave the
seqlock odd, and an auto-reset event wakes one waiter. desktop-shell reads this contract, so the
answers are recorded here rather than only in the spec.

**Decision:**
- Wire format `layout = 1`: 28 `u32` words (112 bytes), `seq` in word 1, the 0036 fields
  included (a 0033-only layout never shipped). Offsets live in `plith_core::island_state::wire`.
- `situation`: `Normal`, `Game`, `GameExclusive`, `Fullscreen` (a video, an F11 browser, a
  presentation), `Away` (locked or display off). A remote session is not `Away`.
- `phase`: `Hidden` means the window is not on screen (a game or fullscreen in front, lock,
  display off, Plith closed). The Hidden **look** (200 x 3 DIP sliver) is `Collapsed`, with the
  sliver as its rest rect. A hint is `Collapsed`; a summoned island is `Expanded` or
  `Collapsed` as it is, with the situation still `Game`.
- `rest_rect` is the plain collapsed shape of the look (`REST` or `REST_HIDDEN`), never the
  ready cue, a hint or a brief, so a bar never reflows on them.
- `theme_id` is the world actually drawn (`ResolvedTheme.drawn`): an unknown id draws Gece.
- A normal exit writes `phase = Hidden`, `situation = Away`, `hwnd = 0`.
- Names stay the same across runs. A new Plith adopts a mapping this user owns, evens an odd
  `seq` and rewrites every field. The mapping and event carry the user as owner (`O:<sid>`), so
  an elevated run does not leave an owner a later medium run refuses.
- Only the instance that holds the single-instance guard publishes to the live names. Demo,
  idle-check and fixture runs skip the guard and would otherwise adopt the live mapping and
  write `Away` on their exit while the real island runs.
- Runs without the guard publish too, under the probe names (`Local\Plith.Island.<sid>.Probe`
  and `.Probe.Changed`), never the live ones, so a demo motion run pays the real derive and
  write cost. `island_peek --probe` reads them. Adopting an existing mapping or event that
  this user owns re-applies the descriptor (DACL and integrity label); a failure counts as
  squatted. This stops new opens only: a handle the creator already holds keeps its access.
- One event waiter: the bar. Tools (`island_peek`) poll `seq` instead of waiting on the event.

**Rejected:**
- Mapping `OtherFullscreen` to `Normal` or `Game`: the bar may want to stand aside for a video
  differently than for a game, and the value costs nothing now.
- A manual-reset event for several waiters: nobody can reset it safely for the others.

**Consequences:**
- Adding a situation or phase value later needs a `layout` bump, or readers must treat
  unknown bytes as the default (the core decoder does).
- desktop-shell's reader follows the derive table in the spec and this ADR.
