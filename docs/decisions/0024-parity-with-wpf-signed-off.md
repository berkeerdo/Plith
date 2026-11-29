# 0024 Parity with WPF is a signed-off list, and WPF leaves before 0.4.0 ships

Date: 2026-11-29. Status: accepted (Berke, R7 parity close session).

**Context:** the design spec says WPF is deleted once Rust reaches parity with 0.3.1. The
2026-11-24 research found the gaps; tray, setup, update check and the `config.ini` import closed
most of them. The rest were Berke's to keep or drop. Several console measurements are still owed.

**Decision:**
- Parity is the list in `quality/2026-11-29-parity-wpf-031.md`, not a feature-by-feature port.
- Built before 0.4.0: endpoint pinning, the media output picker, brightness hotkeys with a step,
  a summon hotkey.
- Show on track change and hide during fullscreen video move to the island in context (brief
  changes, film mode) instead of being built twice.
- The rest of the WPF settings are dropped by design, each with its reason in that list.
- WPF leaves `src/` now, in one commit. The console measurements and the update from an
  installed WPF 0.3.1 gate the 0.4.0 release, not the removal; WPF stays reachable through the
  tags `v0.3.1` to `v0.3.3` and the GitHub releases.

**Consequences:** the frozen-reference rule in `CLAUDE.md` ends; WPF questions are answered from
git history (`git show v0.3.3:src/...`). The release stays held until the four builds and the
gate are done.
