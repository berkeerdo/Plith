# Fix wave report (final review findings)

1. Important 1: `Gate` keeps `entered_held` (last reading outside with the button down). Drag needs
   state Drag or `entered_held`; a press begun on the shape stays Through until release. Ready
   behaviour unchanged. Tests: held onto shape is Drag, press on shape stays Through, drag leave and
   re-enter is Drag, press-out-back is Drag, app-level press leaves the window through.
   Production code was written before the red run of the updated tests (not strictly red-first).
2. Important 2: `sampler::left_button_key(swapped)` (unit tested) plus `left_down()` using
   `GetSystemMetrics(SM_SWAPBUTTON)`; still `GetAsyncKeyState`, with the physical right key when swapped.
3. Important 3: `app::gate::attach_demo_channel(app, demo)` extracted from `attach_render_and_demo`.
   Tests: no demo leaves sampling true, demo stops it; away return, hint end and summon then
   collapse assert sampling last true.
4. Minor 1: `set_sampling` returns bool; `sample_ms` is set only after `SetTimer` succeeds; the app
   logs "gate: sampling failed to start" and clears its cached switch so the next sync retries.
   No app test for the failure path (FakeWindow always succeeds).

Verification: cargo fmt, full suite 2385 passed 0 failed, clippy wrapper clean, structure-check 0 violations.
Not done: ADR 0032 should record the final Drag rule and swapped-button handling (Task 7).
