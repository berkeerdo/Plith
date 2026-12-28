# 0042 Film mode: a pause counts after 700 ms

Date: 2026-12-28. Status: accepted (Berke, on the proposal of a longer wait). Changes one
line of ADR 0039 ("a pause counts after 400 ms"); the rest of 0039 and 0040 stands.

**Context:** the log from 2026-12-16 to 12-28 holds 98 counted film pauses in Dia. About 25 of
them played on within 100 ms of counting, so the source had reported a pause of 410 to 500 ms
and then played again. Each one started the pause brief (`presence: away -> paused`, `away:
shown`) and sent the window away about 170 ms later: a flash over the picture. Plith never
resumes a film itself; its only play or pause command is the play button on its own pages, and
the same short pauses show up in the Hidden look, where nothing was on screen. They are most
likely Dia's seeks, buffers and the step to the next video near the end (`left=53`, `left=69`).
Whether some of the longer ones (200 to 500 ms after counting) were Berke's own play is not
known.

**Decision:** `PAUSE_SETTLE_MS` is 700. A real pause shows its brief 0.3 s later than before.
The `film` demo's play after a just-settled pause waits 780 ms instead of 480.

**Rejected:**
- A wait after the pause brief ends: the flash is the brief starting, so only a longer settle
  removes it.

**Consequences:**
- A pause of 700 ms or more that plays on still flashes the brief; the log line
  `film: paused` followed by `film: playing` within a few hundred ms shows how often.
