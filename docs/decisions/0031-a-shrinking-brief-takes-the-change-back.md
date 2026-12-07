# 0031 A shrinking brief takes the change back

Date: 2026-12-08. Status: accepted; amends rule 2 of 0029 (as amended by 0030).

**Context:** Rule 2 of ADR 0029 called the island free only when its pill had settled or already
showed a brief. A brief ends 1.5 s after the last change and the pill then shrinks for about
0.8 s. In that window the pill was neither settled nor showing a brief, so a new level went to
the OSD seal, and rule 1 kept the rest of the gesture there. Berke met it on 0.4.6 within the
hour: volume up grew the brief, volume down two seconds later showed the seal. The log showed
each lost press inside a `brief out` motion. The demo never pressed inside that window.

**Decision:**
- The island is also free while its pill shrinks back from its own brief. `BriefRouter` keeps
  one flag for it, set when the brief expires and cleared by the next routed change and by
  `drop_shown` (the island opened, was suppressed, or the look changed).
- A pill that shrinks from an open page is still not free: a level right after a collapse goes
  to the seal, as before.
- The `brief` demo presses once inside the shrink, so a console run shows the return.

**Consequences:** A change during the shrink retargets the pill to the brief shape from where it
is. The flag holds no time: it ends with the next route or with a drop, never by a clock.
