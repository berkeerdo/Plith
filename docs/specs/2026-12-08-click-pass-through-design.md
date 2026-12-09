# Click pass-through: the collapsed island never steals a click

Date: 2026-12-08. Status: proposed, waiting for Berke's approval. Goal 2 of
`2026-11-29-island-in-context-design.md`. Narrows ADR 0004 and amends ADR 0011 through a new
ADR 0032.

## Intent
Berke 2026-11-29: the pill sits over browser tabs and title bars and takes the click aimed at
them. A click on the collapsed pill opens it only when the pointer rested on the pill first or
Ctrl is held. A pointer that arrives and clicks at once reaches the window below. While a
window is dragged the pill takes no input.

## The fact that shapes the design
A click that reached a window cannot be handed to the window below afterwards. So the pill has
to be transparent to input **before** the click arrives: the collapsed island lets clicks
through by default and takes input only once the pointer rested or Ctrl is held. The switch
exists already: `AwayHandle::set_click_through` (`WS_EX_LAYERED | WS_EX_TRANSPARENT`), used by
the game hint and measured at the console (`quality/2026-12-02-game-mode.md`).

A window that lets clicks through gets no mouse messages, so the rest cannot be measured from
`WM_MOUSEMOVE`. The pointer is sampled instead.

## Goals
- Collapsed island (every idle look, the Hidden sliver, a brief): input passes to the window
  below unless the gate is **ready**.
- Ready when the pointer rested on the drawn shape: inside it for 200 ms while moving no more
  than 4 DIP. Ready at once when Ctrl is held with the pointer on the shape.
- Ready ends when the pointer leaves the shape (or Ctrl is released before a rest completed).
  Until then it holds: a ready gate does not fall back because the pointer moves inside.
- "The shape" is the drawn shape of the newest `ShapeFrame`, read at every sample, the same
  test `window/mouse.rs` uses for a click. A shape that changes under a resting pointer (a
  brief growing or shrinking) does not restart the rest while the pointer stays inside it.
- A left button that is already down never makes the gate **ready**: no rest counts while it
  is down, Ctrl does not count while it is down, and a rest starts fresh at the release.
- A file drag still opens the shelf (ADR 0018). With the left button down and the pointer on
  the shape the gate is in a third state, **drag**: the window takes input so OLE finds the
  drop target, there is no cue and no click can start (the button is already down). This
  steals nothing from a text selection, a slider or a tab drag: those hold the mouse capture,
  so their messages never go by the window under the pointer, and the drop target refuses
  anything but `CF_HDROP` as today. The one exception is a window in a move-size loop
  (`GetGUIThreadInfo`, `GUI_INMOVESIZE`): then the gate stays through. At the release the
  gate goes back to through and a fresh rest starts.
- The expanded island takes input exactly as today and the gate is off. So does a summoned
  island (Ctrl+Alt+N). After a collapse the gate starts again at through with a fresh rest,
  wherever the pointer is. The game hint stays click-through whatever the gate says.
- While through, the sampler is the only source of where the pointer is. Once ready, the
  window's own `Enter`, `Leave` and click messages work as today (ADR 0011); the sampler
  keeps running and alone decides when ready ends.
- **Ready cue (Berke picked option 1, 2026-12-08):** when the gate becomes ready the pill
  shows it: a slight lift (brighter, or 1 to 2 DIP larger). A pointer that only passes moves
  nothing. The cue is a motion with its own `motion` log line and meets the bar (240 fps,
  0 to 1 hitches). The window takes input first, then the cue shows, so the cue never promises
  a click the window would still pass on.
- One log line per gate change (`gate: through -> ready (rest)`, `(ctrl)`, `(drag)`).

## Non-goals
- No setting in this round. If the rest feels slow at the console, the answer is tuning the
  200 ms, not a switch; a switch comes only on Berke's word (then eight languages).
- No "getting out of the way" motion (option 2), no change to the expanded island, no change
  to the OSD process or its protocol.
- Film mode and the quiet dot are their own plans.

## Anti-goals
- A click taken by the pill when nothing showed it was ready.
- A hook or a wake on every mouse move system-wide: Plith runs next to games.
- Injected input of any kind.

## Constraints
- Pure logic (`Gate`: samples in, state and cue out, time passed in) lives in `plith-core` with
  unit tests; the samples (`GetCursorPos`, `GetAsyncKeyState` for the left button and Ctrl,
  `GetGUIThreadInfo`) and the style switch stay in `plith-shell`.
- The UI thread never draws; the cue goes through the scene like every other motion.
- Sampling runs only while the island is shown and collapsed: not while away (game, other
  fullscreen), locked, display off, or expanded.
- Structure limits as in CLAUDE.md. Motion measured at the console, Warp minimized, no script
  moves the pointer.

## Approaches
- **A (picked): through by default, sampled pointer.** The collapsed window is click-through;
  a UI-thread timer samples the pointer and drives the gate. Slow rate while the pointer is
  away from the pill (it may ride the 100 ms keep-on-top tick), fast (about 15 ms) while it is
  inside the pill's rectangle. Cost: a few wakes a second, a style flip at each ready and
  each leave, and the rest is measured with the timer's grain.
- **B: take the click, then send it again** (`SendInput` after turning transparent). Rejected:
  injected input does not reach elevated windows, breaks double-click and drag starts, and is
  what anti-cheat watches for.
- **C: a low-level mouse hook** that eats or passes the click. Rejected: it sits in the input
  path of every program, games included, and Windows silently removes a hook that answers late.
- **D: raw input in the background** (`RIDEV_INPUTSINK`) instead of the timer. Rejected: one
  wake per mouse report, up to thousands a second in a game, to learn what a 15 ms timer near
  the pill already tells.

Call (mine, Berke handed over the how on 2026-11-29 and again today): A.

## Unknowns, measured before the rest is built (plan Task 1, a spike at the console)
1. Does flipping `WS_EX_LAYERED | WS_EX_TRANSPARENT` many times a day flicker, hitch a motion
   or cost more than about 1 ms on the UI thread? The hint flips it a few times per game.
2. Does an OLE file drag find the drop target once the window takes input mid-drag, and is it
   really skipped while the window is click-through? Also a drag that enters and then holds
   still: no further move may come to make OLE look again.
3. After the flip back to taking input, do `Enter`, `Leave` and leave tracking arrive as before
   (ADR 0011)? The pointer is already inside when the window starts taking input.
4. The real total from arrival to ready with the slow tick in front (target: 200 to 300 ms),
   and the real gaps between samples (`WM_TIMER` is coarse and low priority).

If 1 fails, the fallback is the split ADR 0004 dropped unverified (a separate input window);
that would be a new design round, not a silent switch.

## Known limits (accepted)
- Touch and pen have no rest before a tap, so a tap on the collapsed pill passes through. The
  summon hotkey and the tray still open the island. ADR 0004 already lists both as untested.
- Within the first 200 ms a deliberate click on the pill is lost to the window below. That is
  the trade Berke asked for.

## Measuring
- Unit tests for the gate: pass-by, rest, jitter inside 4 DIP, Ctrl, button down before and
  during the rest, release then rest, move-size, leave, expanded, hint.
- A demo step feeds synthetic samples to the gate (the real pointer is not moved) to run the
  cue for the `motion` lines, and presses in the middle of the cue and of a brief
  (the 0.4.6 lesson).
- By hand at the console, Berke: click a browser tab under the pill, drag a window by a title
  bar under the pill, rest and click, Ctrl and click, drag a file to the shelf, the same over a
  brief and in the Hidden look.
- The app is started on this PC before it ships (window and message code).

## Left to the builder
- Tick rates, the exact cue (which property, how far, how long, per theme or one for all),
  tuned with Berke at the console.
- Where the gate state lives in the app and how it meets `apply_island` (one owner of the
  click-through bit: hint or gate).
- The text of ADR 0032, written with the spike's numbers.
- Sample mapping: screen pixels to island DIP through the same layout and scale the mouse
  messages use; the logical left button as `drag_out.rs` reads it (swapped buttons).
