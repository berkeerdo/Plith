# R4b probe rerun with real outputs (result: PASS)

Date: 2026-11-30. Build 26300. Branch `worktree-agent-afd1c836624792461` at `9291a35` (rebased onto
main `86ee610`). Command: `target\release\examples\probe_app_route.exe` (release build of the
example). Earlier run and its failure: `2026-11-24-r4b-probe.md`.

Session: RDP (`rdp-tcp#0`), not the console. Berke was on the Mac; the RDP client's sound was set
to "On remote PC", so the session sees this PC's own render endpoints instead of `Remote Audio`.
The spec asks for a console session; the gate's point (a Set with a real `SWD#MMDEVAPI` endpoint)
is met here, the console is still owed for the route switch measurement.

```
windows build: 26300
own pid: 16020
PASS activation: IAudioPolicyConfigFactory (21H2 id) activated
default endpoint: Some("{0.0.0.00000000}.{264584d8-67c0-461b-a1ba-79a75ce7cbec}")
  active: Hoparlör (Steam Streaming Speakers) | {0.0.0.00000000}.{1742054d-...}
  active: Hoparlör (2- Logitech G733 Gaming Headset) | {0.0.0.00000000}.{264584d8-...}
  active: Hoparlör (Realtek(R) Audio) | {0.0.0.00000000}.{750dc056-...}
  active: Hoparlör (Steam Streaming Microphone) | {0.0.0.00000000}.{b8598092-...}
target endpoint: Hoparlör (Steam Streaming Speakers) | {0.0.0.00000000}.{1742054d-...}
get #1: Ok(None)                                            PASS
set -> target: Ok(())                                       PASS
get #2: Ok(Some("{0.0.0.00000000}.{1742054d-...}"))         PASS (reads back the target)
after set: own session on {...264584d8-...}                 (still the old device, see below)
set -> none: Ok(())                                         PASS
get #3: Ok(None)                                            PASS
RESULT: PASS   (cleanup: own route cleared)
```

What it proves: with a real endpoint, `SetPersistedDefaultAudioEndpoint` returns S_OK and
`GetPersistedDefaultAudioEndpoint` names it; the clear works. So the 2026-11-24 E_INVALIDARG came
from the redirected `Remote Audio` endpoint, not from build 26300.

What it does not prove:
- That a playing app's sound moves. The probe's silent stream is opened on one fixed device
  (`GetDefaultAudioEndpoint` then `Activate`), and such a stream never follows a route, so its
  session staying on the G733 is expected. Players that open the default stream are what a route
  moves; that is the route switch measurement after the picker is built (spec part B, step 3).
- A hardware target: the probe takes the first non-default endpoint, here Steam Streaming
  Speakers (a real MMDevice endpoint, but virtual).
- The console session itself.
