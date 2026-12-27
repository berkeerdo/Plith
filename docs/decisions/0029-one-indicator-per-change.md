# 0029 One indicator per change

Date: 2026-12-05. Status: accepted; rule 2 amended by 0030 and 0031; since 0041 the seal draws the island brief. Spec:
`specs/2026-11-29-island-in-context-design.md`.

**Context:** A volume or brightness change can be shown by two indicators: the island's brief and
the OSD seal. Without a rule both can show at once, or a held key can flip between them mid
gesture. Track and output changes have only the island to show them.

**Decision:**
- `plith-core` owns the routing as pure logic (`BriefRouter::route`), with these rules in order:
  1. A level inside a seal's hold goes to the seal and extends the hold, so a gesture that began
     on the seal stays there.
  2. The island is free when it is collapsed, not suppressed, the look is not hidden, no hint is
     up, and it has settled (or already shows a brief, so a held key keeps updating it). A free
     island shows the change.
  3. Otherwise a level goes to the seal and starts its hold; a track or output change is dropped.
- The client decides: the app builds the `Stage` from its own state and applies the route. No new
  channel to the OSD process is added.

**Consequences:** The rules are unit tested without a window. Track and output changes have no
fallback: when the island cannot show them, they are not shown at all.
