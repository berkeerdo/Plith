> Status 2026-12-03: I1 and M2 fixed in 5f12ec0 (M2 re-graded Important: two publishes start the
> height animation twice). M1 and M3 to M12 wait for a follow-up; Berke decides which.

# Final review: feature/output-picker, 6da3c90..82964eb

Reviewer pass over all 5 commits (44 files, +2522/-11). This was a read-only review. Source read in the
worktree: `plith-audio/src/app_route*` (all four files), `plith-core/src/app_route*`,
`plith-core/src/pages/media.rs` and `media/route.rs`, `plith/src/app/feed.rs`, `feed/route.rs`,
`app/input.rs`, `services.rs`, `services/fixture.rs`, `model.rs`, `endpoints/com.rs`, `waker.rs`,
and the test names. Spec part B, the plan (Global Constraints, Review Focus, Tasks 1 to 3) and the
ledger rulings were weighed. No builds or tests were run (the brief forbids it; the ledger records
2253 passed).

## Strengths
- The undocumented COM binding is careful. In `factory.rs:138-177` the vtable is IUnknown + 3
  IInspectable placeholders + 19 reserved + Set/Get/ClearAll. That matches EarTrumpet's 21H2
  layout, and the 2026-11-30 probe confirmed the slots on build 26300. The probe record
  (`docs/quality/2026-11-30-r4b-probe-pass.md`) is honest about what it does and does not prove.
- HSTRING ownership is right both ways. In `get` (`factory.rs:207-214`) the out slot starts null
  and is transmuted into an owned `HSTRING` that is dropped exactly once, the same way windows-rs's
  own projections take a returned HSTRING. In `set` (`factory.rs:234-248`) the raw handle is
  borrowed from `id`, which outlives both calls, so nothing leaks and nothing is freed twice. The
  `HSTRING::default()` null handle as "clear" was confirmed by the probe.
- It fails closed. `available` needs activation plus a read of Plith's own pid (`service.rs:188-201`).
  Each write is read back (`service.rs:294-302`), and the first refused write sets `writes_refused`,
  restores every pid and turns the snapshot unavailable with a logged note (`service.rs:229-244`,
  `services.rs` drain logs a changed note). `ClearAll` is declared but never called.
- Threading is clean. One worker thread owns the factory. The UI thread only does `mpsc::send`
  under a briefly held mutex. The COM guard is declared before the worker, so the factory is
  released before `CoUninitialize` (`service.rs:152-157`, reverse drop order).
- The pure logic sits in `plith-core` with good tests: id wrap/unwrap, matching by packaged id,
  family and alias, station choice that keeps the current output in view, the read-back compare,
  the fresh-reading rule in `route_facts`, `route_gone`, and the page states.
- Stale facts cannot route the wrong app: `route_facts` (`media/route.rs:64-78`) drops `found` and
  `current` for a reading made for another source, so stations never appear for an app the page
  does not show.

## Review Focus, item by item

1. **Two clicks before the first result.** Each click sends a `Cmd::Route` (`feed/route.rs:39-46`,
   `services.rs:409`). The worker drains the queue in order and runs every `Route`; only the
   redundant `Refresh` commands are collapsed (`service.rs:169-183`). Each write publishes its own
   `write_seq`. If both results land in one drain, `latest()` keeps the last, so B's result decides.
   If they land in separate drains, A's good result closes the picker and B's is ignored because the
   picker is closed (`feed/route.rs:59`). The final route is B in both cases, and the route row
   follows because `route()` publishes `current` after every write. Nothing gets stuck in `Open`:
   every `Route` publishes a new `write_seq`, and a dead or unstarted worker means
   `available == false`, so no trigger is drawn. **Confirmed, with Minor M1** (a later click that
   was not tried is silent).
2. **Track changes app while open.** `route_app` captures `readings.media.source_id` on the UI
   thread at click time. The page's hit targets were built from the same readings in the same
   `on_wake` (`feed.rs:257-266`; `drain` is called only there and in `Feed::new`). The worker
   re-matches pids from that captured string at write time (`service.rs:267-271`). **Confirmed:
   no path routes a source other than the one on the page at the click.** The matcher has one
   theoretical path that can catch a process that is not the app (Minor M5: stem fallback for
   packaged ids such as `...!App`).
3. **RDP, Remote Audio, E_INVALIDARG.** A click on the `Remote Audio` station goes
   `write_one` -> `set` Err, then `writes_refused = true`, the `before` routes are restored, and
   `Err` comes back (`service.rs:279-288`). `route()` publishes `available = false`,
   `note = "writes refused: SetPersistedDefaultAudioEndpoint (HRESULT 0x80070057)"`,
   `write_seq + 1` and `write_ok = false`. `take_route_result` then sets `Failed`.
   `media_page_with` shows only the `RouteUnchanged` caption and pushes no trigger
   (`media.rs` picking rule, `route.rs:137-141`). Any later `Route` returns `Ok(false)` without
   touching the factory. **Confirmed: one failure, a logged note, then a read-only row.** The
   caption stays until a page turn or collapse (no trigger left to close it). That is acceptable.
4. **Browser with many processes.** Every distinct matched pid gets `set` plus a read back
   (`try_for_each`, `service.rs:279-281`). The first failure restores every pid from `before`,
   including pids not yet written. **Confirmed as specified**, with two weaknesses in the restore
   data (Minor M3).
5. **Exit with a route set.** `RealServices::stop` -> `AppRouteService::stop` only sends
   `Cmd::Stop` and joins (`services.rs:432`, `service.rs:135-141`). The worker returns and drops
   the factory. No `set(.., None)` and no `clear_all` on that path; the only clearing writes are
   the user's `VARSAYILAN` and the failure restore. **Confirmed.** The console measurement in
   Task 5 Step 4 is still owed.

## Issues

### Critical
None.

### Important

**I1. The route reading goes stale: it is refreshed only when the source or the endpoint set
changes, never when the app's audio session appears or its route changes outside Plith.**
- File: `crates/plith/src/services.rs:273-287` (`sync_route` key = source id, default id, active
  ids); `crates/plith-audio/src/app_route/service.rs:217-225`.
- Scenario A (common): an SMTC session appears before the player opens its audio stream. Spotify
  starts paused on the last track; a browser tab registers media and then starts the stream a few
  ms later. The single refresh sent when the source appeared reads `found = false`. Playback then
  starts and none of the three key parts change, so no new refresh goes out. If the app was routed
  earlier (the route persists across Plith runs, which is the spec's rule), the route row shows the
  Windows default (`route_output_text` falls back) while the sound plays on the routed device. It
  stays wrong until the user happens to open the picker. Task 5 Step 4 ("Restart Plith: the route
  text still names Realtek") passes only if the player already had a session when Plith started.
- Scenario B: the picker's own `DAHA FAZLA` sends the user to Windows' volume mixer
  (`feed/route.rs:66-70`). A route changed there is never read back, so the row keeps the old
  output until the picker is opened again.
- Why it matters: the row is the feature's only report of where the sound goes. A wrong answer
  there is worse than none for a user who "cares about sound".
- Fix: add `readings.media.playing` (and, if cheap, the track title) to the `sync_route` key, so a
  play/pause or a track change asks again. Also send a refresh when the media page is shown or the
  island expands on it (the volume-mixer return path). A slow re-ask while `found == false` and a
  source is playing (a few seconds, worker side) would cover the stream-opens-late race. Each
  refresh costs one session enumeration on the worker, not on the UI thread.

### Minor

**M1. A later click that was never tried ends silently once an earlier click closed the picker.**
`feed/route.rs:50-62`, `service.rs:250-274`. Click A (good), then click B on an output that just
went inactive. A's result closes the picker, B returns `Ok(false)` and its result is dropped
because the picker is closed. The user's last choice was not applied and nothing says so (the row
does show A, truthfully). Fix: track the `write_seq` of the last click (`route_app` could return
the expected sequence), and close only on the result of the newest click. Or accept it and write
the decision down.

**M2. `take_route_result` runs before the facts are updated, so one wake publishes twice and the
first publish uses stale facts.** `crates/plith/src/app/feed.rs:257-266`. On a refused write,
`set_route_pick(Failed)` rebuilds the media page from the old `self.facts` (`available == true`,
stations plus caption). Right after, the facts update rebuilds with `available == false` (caption
only). On a good write, the picker closes with the old route text, then the text changes. The
render thread can draw the intermediate content for a frame, and the height animation starts
twice. Fix: call `self.take_route_result(mailbox)` after the `if changes.any()` block, or fold
the pick change into the same `apply(dirty)`.

**M3. The failure restore can clear a route it could not read, and it trusts eMultimedia for
both roles.** `service.rs:275-286`, `factory.rs:206-248`. `before` uses `get(..).ok().flatten()`,
so an unreadable route (a get error, or an id `unwrap_render_id` rejects) becomes `None`, and the
restore then clears that pid's real route. `before` is read for eMultimedia only, but `set` writes
eConsole too, so a different eConsole route before the write is overwritten with the multimedia
one. A failed restore is ignored, and the caption still says `ÇIKIŞ DEĞİŞMEDİ`. Fix: skip the write
for pids whose `before` read failed (store `Result`), and log a restore error into the note.
Reading eConsole separately is optional, since Windows' own mixer writes both the same.

**M4. A benign pid race can turn routing off for the whole run.** `service.rs:267-288`.
Matching and writing are separate steps. If a matched process exits in between (a browser
recycling its audio utility process), `set` or the read back fails, and that sets
`writes_refused` for the run. That is fail closed by design, but the cause is not a Windows
refusal. Fix (optional): after a failure, re-enumerate; if the failing pid is gone, drop it and
do not refuse.

**M5. The exe-stem fallback also applies to packaged source ids, where the stem can be generic.**
`plith-core/src/app_route/matching.rs:99-115`. For a source `Vendor.App_hash!App` whose process
answers no AUMID (or a different one), `source_stem` is `app` and matches any `app.exe`. That would
route a process the page does not show (Focus 2). Fix: use the stem fallback only for unpackaged
source ids (no `!`). Packaged ids then match by AUMID or family only, and a test pins it.

**M6. The picker state outlives the session.** `media.rs` `picking` needs `has_session`, but
`route_pick` stays `Open` in the feed when the session ends. If a session returns while the
island is still open, the picker appears open on its own. Likewise, when the source changes to
another app while open, the picker stays open with the new app's stations. Fix: close the
picker in `on_wake` when `has_session` goes false or `source_id` changes.

**M7. "Not tried" failures leave no trace in the log.** `service.rs:250-274`. `Ok(false)` (no
session, target inactive, already refused, no enumerator) shows the same caption as a refusal
but changes no note. Fix: keep a short `last_skip` reason in the snapshot, or log it when
`write_ok` is false and `available` is still true.

**M8. A refresh still enumerates sessions while routing is unavailable.** `service.rs:217-225`.
When activation failed, every source or endpoint change still does a full session enumeration
(OpenProcess per session) for a reading the page never uses (the trigger needs `available`).
Fix: return early from `refresh` when `factory` is `None`.

**M9. Exit can hang on a wedged COM call.** `service.rs:135-141`. `stop()` joins without a
timeout on the UI thread. If audiosrv hangs inside a factory or enumerator call, Plith never
exits. Fix: a bounded join (wait on a done channel with a timeout, then detach), as the start
board already does for slow starters.

**M10. `open_volume_mixer` runs `CreateProcess` on the UI thread.** `feed/route.rs:66-70`. It
usually takes a few ms, but the UI thread is meant never to block. Fix: spawn it from the writes
thread or a short-lived thread.

**M11. The service worker and route plumbing have no unit tests.** These are the batching in
`run` (`service.rs:169-183`: route order kept, only the last refresh run, Stop honoured mid-batch),
`RealServices::take_route_result` (sequence handling) and `sync_route` (key changes). Focus 1
relies on them. They are pure enough to extract (a `plan_batch(&[Cmd]) -> Vec<Cmd>` in
`plith-core`) and test without COM. The ledger ruling covers the COM factory, not this logic.

**M12. Small items.**
- `sessions.rs:372`: `unsafe { list.GetCount() }` has no `// SAFETY:` comment (the other blocks do).
- `app_route.rs:6`: "see the service in `plith`", but the service is in `plith-audio`
  (`app_route/service.rs`).
- Plan Task 2 Step 6 says `try_route` returns `Result<(), RouteError>`; the code returns
  `Result<bool, RouteError>`. That is a justified deviation (it keeps the not-tried case apart);
  note it in the plan.
- Commit `e8d7337 wip(media): ...` uses `wip`, which is not a Conventional Commits type. A
  `--no-ff` merge keeps it on main; reword it before the merge if the history matters.
- Station labels get `CELL_W - 22 = 90` px. Device names such as "2- Logitech G733 Gaming
  Headset" (from `short_name`, which keeps the full device name) will not fit, and only the
  fixed strings have fit tests. Check in the console render (Task 5).
- `choose` takes the first three outputs in enumeration order. On a machine with several virtual
  endpoints (Steam Streaming Speakers and Microphone here, Voicemeeter VAIO elsewhere), the real
  devices can end up behind `DAHA FAZLA`. Consider ordering hardware form factors first.

## Recommendations
- Fix I1 before the Task 5 console run: Step 4 ("restart Plith: the route text still names
  Realtek") depends on it whenever the player has no stream open at startup.
- Do M2 and M11 together. Moving `take_route_result` and extracting the batch plan both touch
  the same wake path.
- Record the decision behind M1 in the plan's Review Focus 1 text ("the picker closes on the first
  good result; a later not-tried click is silent").

## Declined to judge
- Whether 19 is the right reserved slot count on builds other than 26300: the probe confirmed it
  on 26300 only. Behavior on 21390 to 26xxx builds is outside this machine and the plan.
- Whether Windows keys persisted routes by pid or by app identity (EarTrumpet notes it is the app
  identity). This decides whether per-pid writes are redundant. That is Windows behavior, not
  reviewable from code.
- Motion and height animation of the picker (`PICK_EXTRA`): measured only in a console session
  (Task 5 Step 2).
- Whether a route actually moves a playing stream: owed to Task 5 Steps 2 and 3 (the probe could
  not prove it).
- The fail-closed policy that one RDP `Remote Audio` refusal disables routing for the rest of the
  run, even after the user returns to the console: it is a design rule in the plan and service
  doc. Its user cost (restart to re-enable) is noted, not graded.
- Firefox and other sources whose SMTC id is a hash rather than an AUMID or exe name: they never
  match, so the picker says no app. That is fail closed and outside the spec's scope.
- The audio service restarting mid-run (factory calls then fail): there is no reconnect, and fail
  closed applies. Not in the plan.
- Text of the eight new language strings beyond the fit tests (translation quality).
- Anti-goals in the spec are part A (hotkeys) and do not apply to this branch. Part B's three rules
  (route stays on exit, `VARSAYILAN` clears, a gone device is shown and left to Windows) are all
  met in code.

## Assessment
**Ready to merge: with fixes.** The COM binding, ownership and fail-closed rules hold, and all five
Review Focus items behave as the plan intends. I1 is a real correctness gap in what the route row
reports. Fix it before the console run. The Minors can go to the quality log.
