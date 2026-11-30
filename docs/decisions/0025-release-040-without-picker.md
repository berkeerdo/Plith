# 0025 0.4.0 ships without the output picker and before the console list is done

Date: 2026-11-30. Status: accepted (Berke, parity part B session). Changes the release hold in
0024; the parity list and the WPF removal stand.

**Context:** 0024 held 0.4.0 until the four parity builds and the console gate were done. Three
builds are merged (pin, brightness hotkeys with a step, summon). The fourth, the media output
picker, waits on a probe that needs real outputs: twice it saw only `Remote Audio` over RDP and
`SetPersistedDefaultAudioEndpoint` returned `E_INVALIDARG`. Berke: Plith is at 0.x, most things
are ready, the update should go out.

**Decision:**
- 0.4.0 is released from `main` without the output picker. The probe passed later the same day
  over RDP with the PC's own outputs (sound "On remote PC"): Set S_OK and a matching read-back
  (`quality/2026-11-30-r4b-probe-pass.md` on the picker branch). The picker still ships in a
  0.4.x: its rows, error states, review and a route switch measured with a real player remain.
- The console checks still owed (relayout, the settings session, the theme world leftovers) move
  to after the release. They are measurements, not features.
- Three checks still gate the release: the full test suite and clippy on `main`; a signed setup
  from `scripts/build-setup.ps1`; and the update from WPF 0.3.3 in a clean Windows Sandbox,
  started elevated the way the WPF updater does (`runas`), up to a running Plith with the OSD
  helper's UIAccess working.
- The release notes say the setup installs a self-signed certificate into the machine's trusted
  roots, and that a real code-signing certificate replaces it later.
- The signing key (exportable PFX, code signing only) is backed up in 1Password, vault
  `Projects`, items `Plith code signing PFX` and `Plith code signing PFX password`.

**Consequences:** the 0.3.3 users (44 setup downloads) get Rust Plith through their update button.
A bug that only a console run would show reaches them first; 0.4.1 is the fix path and also the
first real test of the Rust update check. The picker branch (`worktree-agent-afd1c836624792461`,
rebased onto main as `9291a35`) keeps waiting on its probe, independent of the release.
