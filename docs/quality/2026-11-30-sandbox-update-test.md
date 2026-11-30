# Update from WPF 0.3.3 to 0.4.0 in Windows Sandbox (2026-11-30)

Gate from ADR 0025: the update path WPF users take, on a clean Windows, before 0.4.0 is public.
Driven by `wsb exec` scripts in `C:\PlithSandbox\scripts` (not in the repo): buttons through UI
Automation, keys posted to the setup window, no mouse. Berke pressed the install button once by
hand in run 2.

## Setup of the sandbox
- Windows Sandbox on build 26300, account `WDAGUtilityAccount` (an administrator).
- The sandbox ships with UAC off (`EnableLUA=0`). Turned on with `ConsentPromptBehaviorAdmin=0`
  and a restart inside the sandbox: a split token like a real admin, without the consent prompt
  (it sits on the secure desktop, out of a script's reach). The UAC owner window is unmeasured.
- WPF 0.3.3 from the GitHub release (signed by the same pinned certificate, `144A7919...`). It
  needs the .NET 10 Desktop Runtime, which a clean sandbox lacks: installed with Microsoft's
  `dotnet-install.ps1` (base and desktop runtime 10.0.15).
- The update start copied from WPF 0.3.3 (`SettingsWindow.xaml.cs:506`): the setup in `%TEMP%`,
  `ShellExecute` verb `runas` with no arguments, then WPF closes.

## Run 1: STATUS_DLL_NOT_FOUND (bug 1)
The setup exited at once with `0xC0000135` and wrote no `setup.log`. `dumpbin /dependents`:
`plith-setup.exe`, `plith.exe` and `plith-osd.exe` all import `VCRUNTIME140.dll`, which a clean
Windows does not have (this PC has the VC++ runtime, so it never showed). Fix: `.cargo/config.toml`
links the C runtime statically (`+crt-static`); afterwards none of the three imports a VC or CRT DLL.

## Run 2: the medium hand-over fails (bug 2)
The setup opened and the upgrade over WPF worked (Berke pressed install): every WPF file and the
`runtimes` folder removed, the three Rust exes written, permissions checked. But the first log line
was `cannot start again at medium: IShellFolderViewDual: E_NOINTERFACE`, so the window stayed
elevated and refused to start Plith. **The same line on this PC** (setup started with `sudo`), so
not a sandbox quirk: every WPF user would have ended on a setup that does not start Plith.
Cause: `GetItemObject(SVGIO_BACKGROUND)` was asked for `IShellFolderViewDual` directly; the desktop
view hands out `IDispatch` only. Fix in `plith-setup/src/app/medium.rs`: ask for `IDispatch`, then cast.

## Run 3: final build, PASS
Setup SHA-256 `A64BFECB3B7FAEECD9BE16AA98AE84DDB68B269F7A850D04695AD834D1CDF541`.
- This PC: elevated start logs `setup started elevated; started again at medium through the shell`;
  the copy's parent is `explorer.exe`; closed from its welcome screen, nothing installed.
- Sandbox (over the run 2 install): the same hand-over line, the medium copy under `explorer`,
  Enter on install, Enter on open; `plith.exe` started by the medium setup, `plith-osd.exe` under
  it with a path a medium reader cannot see; `plith.log`: `osd: helper launched (pid 8816)`, then
  `osd: link connected`. Apps entry `Plith 0.4.0`; `C:\Program Files\Plith` holds only
  `plith.exe`, `osd\plith-osd.exe`, `Setup\plith-setup.exe`.

## Not measured
- The final build over a fresh WPF 0.3.3 (run 3 went over the run 2 install; the removal of the
  WPF files was proven in run 2 with the dynamic-CRT build, the two fixes do not touch that code).
- The UAC prompt and its owner window; a standard (non-admin) user; the OSD drawn over a game;
  the WPF `config.ini` import (the sandbox's WPF had defaults only).
- The OSD on screen: the sandbox screenshot (GDI copy) does not capture DirectComposition windows.
