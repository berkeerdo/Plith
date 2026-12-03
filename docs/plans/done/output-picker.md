# Output picker (part B, R4b) Implementation Plan

> A ticked box means the step was taken, not that nothing deviated. Deviations, deliberate
> omissions and decisions are in STATUS / journal, `quality/2026-12-03-output-picker-review.md`
> and `quality/2026-12-03-output-picker-console.md`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Finish the media page's output picker on the probe branch, give its two missing error
states a face, review it, and measure a real route switch on the console.

**Architecture:** The branch `worktree-agent-afd1c836624792461` (`9291a35` + record `7d6e9a7`)
already holds the route model (`plith-core/src/app_route*`), the picker rows
(`plith-core/src/pages/media/route.rs`), the route service thread
(`plith-audio/src/app_route/service.rs`), the feed wiring (`plith/src/app/feed/route.rs`) and the
eight-language strings. This plan rebases it, closes two gaps measured on 2026-12-03 (a refused
write still shows clickable stations; a route whose device is gone says nothing), then reviews and
measures.

**Tech Stack:** Rust 2024, `windows` crate (`IAudioPolicyConfigFactory`, Core Audio), pure page
model in `plith-core`.

**Spec:** `docs/specs/2026-11-29-parity-builds-design.md`, "Design, part B". Probe records on the
branch: `docs/quality/2026-11-24-r4b-probe.md`, `docs/quality/2026-11-30-r4b-probe-pass.md`.

## Global Constraints
- A route Plith sets is the user's choice and stays when Plith exits; `VARSAYILAN` clears it; a
  route whose device is gone is shown and left to Windows' own fallback (spec part B).
- Fail closed: routing is offered only after the factory answered a read; a failed write ends
  writes for the run (service doc comment).
- Turkish UI strings upper case with Turkish rules; every new `Text` in all eight languages and
  in `lang/fit.rs`.
- No em dash anywhere. Code and docs in English. Files: 500 source, 800 test, 80 per function;
  `services/fixture.rs` is at 461, keep additions small.
- Builds and test runs: `node ~/.claude/bin/heavy-run.mjs -- <cmd>`, started hidden
  (`Start-Process -WindowStyle Hidden`, then `WaitForExit`). Never move the mouse from a script.
  Motion is measured only in a console session (`query session` first).
- Before merge: `node scripts/structure-check.mjs`, `cargo clippy --workspace -- -D warnings`,
  `cargo fmt --check`, full `cargo test --workspace`.

## Review Focus
1. Two station clicks before the first result: both writes run in order, the last click wins,
   the picker closes on the first good result. Expected, not a bug; the review checks nothing
   is lost or stuck in `Open`.
2. The track changes app while the picker is open: `route_app` routes the source in
   `readings.media.source_id` at click time, which is the app the page shows (stations come from
   the same readings). The review confirms no path routes an app the page does not show.
3. Over RDP without "On remote PC" the only output is `Remote Audio` and Set returns
   E_INVALIDARG: the first click must end in the failure caption and a read-only row (Task 2),
   never a loop of silent failures.
4. A browser source with many processes: every matched pid is written and read back; one
   failure restores all of them (`try_route`'s `before`).
5. Plith exits with a route set: nothing on the stop path clears it (`AppRouteService::stop`
   only ends the thread). Measured in Task 5.

---

### Task 1: Rebase onto main and make it build

**Files:**
- Modify: `crates/plith-core/src/lang.rs` (`Text::ALL` length)

**Interfaces:**
- Produces: branch `feature/output-picker` at the rebased tip, green on all gates.

- [x] **Step 1:** In the worktree `C:\Projects\plith\.claude\worktrees\agent-afd1c836624792461`:
  `git branch -m worktree-agent-afd1c836624792461 feature/output-picker`, then
  `git rebase main`. Expected: no text conflicts (measured with `git merge-tree` on 2026-12-03).
- [x] **Step 2:** Fix `pub const ALL: [Text; 50]` to the real count (53 after the rebase: main and
  the branch each added three).
- [x] **Step 3:** Run every gate (Global Constraints, last line). Expected: all pass; record the
  test count from the run's own output.
- [x] **Step 4:** Commit `fix(lang): count the route texts after rebase`.

### Task 2: A refused write ends routing for the run, visibly

Today a failed Set or read back sets `writes_refused`, but `available` stays true: the picker
keeps offering stations and every later click fails without a word in the log.

**Files:**
- Modify: `crates/plith-audio/src/app_route/service.rs` (`try_route`, `route`)
- Modify: `crates/plith-core/src/pages/media.rs` (`media_page_with`, the `picking` rule)
- Modify: `crates/plith-core/src/pages/media/route.rs` (`pick_body`)
- Modify: `crates/plith/src/services/fixture.rs` (a refusing fixture)
- Test: `crates/plith-core/src/pages/media/route/tests.rs`, `crates/plith/src/app/feed/route/tests.rs`

**Interfaces:**
- Produces: `RouteSnapshot.available` turns false after the first failed write, with
  `note = "writes refused: <RouteError>"` (the existing `drain` logs a changed note as
  `service app-route: ...`). `FixtureServices::with_route_refusal(self) -> Self`: the next
  `route_app` fails and sets the route unavailable.

- [x] **Step 1: Failing core test** `a_refused_route_shows_only_the_failure_caption`: facts with
  `has_session`, `route.available = false`, `found = true`, two outputs; `media_page_with(...,
  RoutePick::Failed, ...)`. Assert: texts contain `Text::RouteUnchanged`; no target has
  `Action::RouteTo(_)` or `Action::RoutePicker`; page height is `HEIGHT + PICK_EXTRA`. And with
  `RoutePick::Open` and `available = false`: height `HEIGHT`, no caption (unchanged behavior).
- [x] **Step 2:** Run it, expect FAIL (today `picking` needs `available`).
- [x] **Step 3:** `picking = facts.has_session && (pick == RoutePick::Failed || (pick.is_open()
  && facts.route.available))`; in `pick_body`, when `!route.available` push only the
  `RouteUnchanged` caption and return.
- [x] **Step 4: Failing feed test** `a_refused_write_makes_the_route_read_only`: fixture
  `with_route_refusal()`; open, `route_to(Some(output))`, `on_wake`. Assert `RoutePick::Failed`,
  `facts().media.route.available == false`; `toggle_route_pick` closes it; the media page built
  after that has no `Action::RoutePicker` target (the row is read-only for the run).
- [x] **Step 5:** Implement `with_route_refusal`; run both tests, expect PASS.
- [x] **Step 6:** Service: `try_route` returns `Result<(), RouteError>` (`RouteError::new` with the
  Set HRESULT, or `"read back differs"` with 0). On a write error: restore `before` as today,
  set `writes_refused`, and in `route` publish `available = false` and the note. A missing app or
  a target that is no longer active stays a plain `false` result that does not refuse (as today).
- [x] **Step 7:** Gates; commit `fix(media): a refused route write ends routing`.

### Task 3: A route whose device is gone

The app is routed to an endpoint that is not active (unplugged). Windows plays it on the default
output, so the route text already names the default (`route_output_text` falls back): keep that.
The picker must say why no station is filled.

**Files:**
- Modify: `crates/plith-core/src/lang.rs` and the eight `lang/<code>.rs`, `lang/fit.rs`
- Modify: `crates/plith-core/src/pages/media/route.rs`
- Test: `crates/plith-core/src/pages/media/route/tests.rs`

**Interfaces:**
- Produces: `Text::RouteGone`; `pub fn route_gone(route: &RouteFacts) -> bool` (found, current
  is `Some`, and no output id equals it, ASCII case ignored), re-exported from `pages/media.rs`.

- [x] **Step 1: Failing tests:** `route_gone` true for a current id not in `outputs`, false for
  `None`, for a listed id in other case, and when `found` is false. Page test
  `a_gone_route_says_so_and_offers_the_default`: `RoutePick::Open`, current gone: texts contain
  `Text::RouteGone`; no `StationMark::Filled` node; a `RouteTo(None)` target exists; with
  `RoutePick::Failed` the caption is `RouteUnchanged` instead (failure wins). Route text test:
  `route_output_text` of a gone route returns the default text.
- [x] **Step 2:** Run, expect FAIL.
- [x] **Step 3:** Add `Text::RouteGone` (`ALL` to 54), placed after `RouteNoApp`:
  tr `SEÇİLİ ÇIKIŞ BAĞLI DEĞİL`, en `CHOSEN OUTPUT NOT CONNECTED`, de `GEWÄHLTER AUSGANG NICHT
  VERBUNDEN`, es `SALIDA ELEGIDA NO CONECTADA`, fr `SORTIE CHOISIE NON CONNECTÉE`, it `USCITA
  SCELTA NON COLLEGATA`, pl `WYBRANE WYJŚCIE NIEPODŁĄCZONE`, pt `SAÍDA ESCOLHIDA NÃO CONECTADA`.
  `fit.rs`: `place("route gone", t(Text::RouteGone), label, caption)`.
- [x] **Step 4:** In `pick_body` the caption row shows `RouteGone` when `route_gone` and
  `pick != Failed`. Run, expect PASS, and the fit test passes in all eight languages.
- [x] **Step 5:** Gates; commit `feat(media): say when the routed output is gone`.

### Task 4: Review against the spec

- [x] **Step 1:** `superpowers:requesting-code-review` on `main...feature/output-picker`, model
  opus (the undocumented COM vtable and the fail-closed rules are the risk). Brief: spec part B,
  the anti-goals, Global Constraints and Review Focus of this plan. Report to a file.
- [x] **Step 2:** Fix what is real (`superpowers:receiving-code-review`), one commit per fix;
  minors that wait go to `docs/quality/<date>-output-picker-review.md`.
- [x] **Step 3:** Gates green; test count from the run's own output.

### Task 5: Console run, Berke present

Release build of the branch; installed Plith closed with `WM_CLOSE` to `Plith.Notch` first.
A player that opens the default stream (Spotify or a browser) plays on the G733.

- [x] **Step 1:** `query session` shows the console; start `target\release\plith.exe`; the log
  shows `service app-route: available (build 26300)`.
- [x] **Step 2:** Media page, click the route output: the picker opens, the `motion` line meets
  the bar (240 fps, 0 to 1 hitches). Pick Realtek: Berke hears the sound move; the route text
  names Realtek; the picker closes. (Ran on NVIDIA, no G733; the picker's own resize motion is
  owed, see the console record.)
- [x] **Step 3:** `VARSAYILAN`: the sound goes back to the G733; the text names the default.
- [x] **Step 4:** Route to Realtek, close Plith: the sound stays on Realtek, and Windows'
  Settings > Sound > Volume mixer lists the app on Realtek. Restart Plith: the route text still
  names Realtek. Clear with `VARSAYILAN`.
- [ ] **Step 5 (if Berke unplugs):** route to the G733 with Realtek as default, unplug the G733:
  sound on Realtek, picker shows `SEÇİLİ ÇIKIŞ BAĞLI DEĞİL`; replug: the route holds again.
  Not done: listed as owed.
- [x] **Step 6:** Record `docs/quality/<date>-output-picker-console.md` (session, build, log
  lines, motion lines, what was heard, what is owed: the RDP `Remote Audio` refusal of Review
  Focus 3 if not run).

### Task 6: Merge and records (Berke's yes for the merge)

- [x] **Step 1:** Parity list `docs/quality/2026-11-29-parity-wpf-031.md`: the picker row to
  done with the console record. `STATUS.md` rewritten; this plan to `plans/done/` with the
  honest banner.
- [x] **Step 2:** Ask, then `git merge --no-ff feature/output-picker` on main and push; the
  release is a separate job.
