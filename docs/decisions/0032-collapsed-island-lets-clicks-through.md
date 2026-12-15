# 0032 The collapsed island lets clicks through until the pointer rested

Date: 2026-12-09. Status: accepted; narrows 0004, amends 0011; the rest time is a setting since
0038 (2026-12-15). Spec
`specs/2026-12-08-click-pass-through-design.md`, plan `plans/done/click-pass-through.md`.

**Context:** ADR 0004 says clicks inside the island's region toggle it and clicks outside reach
the window below. The pill sits over browser tabs and title bars, so every click aimed at them
opened the island instead (Berke, 2026-11-29). A click that reached Plith cannot be handed to
the window below afterwards, so the island has to be transparent to input before the click
arrives.

**Decision:**
- The collapsed island (every idle look, the Hidden sliver, a brief) is click-through
  (`WS_EX_LAYERED | WS_EX_TRANSPARENT`) by default. A pointer gate in `plith-core` decides when
  it takes input:
  - **Ready** when the pointer rested on the drawn shape for 200 ms (`REST_MS`) moving no more
    than 4 DIP, or at once when Ctrl is held with the pointer on the shape. Ready ends when the
    pointer leaves the shape; moving inside does not end it.
  - A ready pill shows a small grow cue (a slightly larger rest shape, its own `ready in` and
    `ready out` motion). The window takes input first, then the cue shows.
  - **Drag** only when the left button was already down as the pointer came onto the shape (a
    file drag to the shelf, ADR 0018). A press begun on the shape while Through stays Through
    until release, so the release does not land on Plith after the press went below (final
    review ruling). Inside a window move-size loop the gate stays Through. The logical left
    button is read, so swapped buttons are honoured.
  - The expanded island, a summoned island and a game hint behave as before; after a collapse
    the gate starts at Through with a fresh rest.
- The pointer is sampled on a shell timer (10 ms near the pill, slower away from it), only
  while the island is shown and collapsed. A click-through window gets no mouse messages, so
  nothing else knows where the pointer is.
- `App::sync_gate` is the single owner of the click-through bit and of the sampler.

**Measured (spike, release build, console, 2026-12-09, `quality/2026-12-09-gate-spike.md`):**
a style flip median 0.82 ms, p95 1.59 ms, worst 1.66 ms (42 flips; it runs on the UI thread);
arrival to ready 300 to 323 ms with a 300 ms rest; a 15 ms timer ticked every 30 ms, so the fast
tick asks for 10 ms; `GetAsyncKeyState` and `GetKeyState` agreed for the button and Ctrl with
another program in front. Berke on the cue-less spike: "bişeyler kolay açılmıyor gibi", so the
rest dropped to 200 ms and the cue was added. Real gate, console run of the `gate` demo at
240 Hz: 21 of 22 motions at the bar (240 fps, 0 to 1 hitches); one `ready out` after a collapse
had 3 hitches in one run (`quality/2026-12-09-click-pass-through.md`). By hand at the console
Ctrl and rest opening, a file drag to the shelf, a tab under the pill and a title bar drag all
worked ("evet dediğin hepsi oluyor").

**Rejected:**
- A click taken and sent again (`SendInput`): injected input does not reach elevated windows,
  breaks double-click and drag starts, and is what anti-cheat watches for.
- A low-level mouse hook: it sits in the input path of every program, games included, and
  Windows removes a hook that answers late.
- Raw input in the background: one wake per mouse report, up to thousands a second in a game.
- A setting for the rest time: if 200 ms feels slow, the answer is the constant.

**Consequences:**
- Touch and pen have no rest before a tap, so a tap on the collapsed pill passes through; the
  summon hotkey and the tray still open the island.
- A deliberate click in the first 200 ms is lost to the window below; that is the trade Berke
  asked for.
- A very fast drag begun under 100 ms before reaching the pill stays Through (the slow tick
  has not seen the held button outside), so it would not open the shelf.
- A brief that grows under a still pointer turns Ready after 200 ms, as the pointer is inside
  the drawn shape.
- The sampler wakes the app about 100 times a second while the pointer is near the pill.
- Still owed by hand: a text selection across the pill, over a brief and in the Hidden look, a
  click right after a collapse, content placement in the ready shape.
