# 0040 Film mode: a pause shows a brief, not a pill that stays

Date: 2026-12-25. Status: accepted (Berke). Replaces the pause pill of ADR 0039; the rest of
0039 (what a film is, the slim seal, the fade) stands.

**Context:** the first console run (2026-12-24) showed the pause pill to Berke. His verdict: a
bad design, it does not say what it is ("KALAN 0:51" reads as half a sentence), and the Hidden
look showing nothing is wrong. A pause should behave like a volume change: a short moment on
screen, in every look.

**Decision:**
- A film that pauses shows a brief (`Brief::Paused`), drawn like the level brief: a pause mark,
  the time left (`42:10 KALDI`, `42:10 LEFT`) and a bar of the share already seen. Without a
  timeline, or at the very end, it shows the word for paused alone.
- It holds `BRIEF_HOLD_MS` (1500 ms), then the window fades out again over the paused film. The
  presence sees the pause only for that moment (`PAUSE_TIMER`); a seek while paused brings
  nothing back, a new pause after play shows it again, and so does a return to the paused film.
- Every look shows it, Hidden included: its sliver grows into the brief like any other brief.
- The window was hidden until the pause, so the render thread rests on its shape: the brief
  counts the pill as settled (`Feed::offer_pause`).
- The film's title is still never read (Berke did not ask for it; the brief stays short over a
  picture).

**Rejected:**
- The pill that stays for the whole pause, with the time in place of the look: it sat over the
  picture with no word for what it was.
- Showing the title: longer, cut on most films, and it would read what the user watches.

**Consequences:**
- A volume change during the moment takes the brief's place, as any brief does.
- An island opened from the pause brief is a summoned one (ADR 0039) and stays when the moment
  ends.
