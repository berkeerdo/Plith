<div align="center">

<img src="docs/design/identity/icon/plith-master-1024.png" width="96" height="96" alt="Plith" />

# Plith

**A dynamic-island notch for Windows 11, for people who care about sound and play games.**

[![License: MIT](https://img.shields.io/badge/license-MIT-4AD695?style=flat-square)](LICENSE)

</div>

---

Plith sits at the top of your screen as a small pill and grows into the thing you need:
Voicemeeter and Windows audio, what is playing, a shelf for files, and system controls.
Volume, brightness and mute show an OSD that also draws over exclusive fullscreen games.

Plith is being rewritten from scratch in Rust. The Rust app is version 0.4.0 and is not
released yet. See [Install](#install).

## Features

- **Audio page.** Voicemeeter (through its Remote API) and Windows Core Audio endpoints.
- **Media page.** Whatever publishes into Windows media sessions (SMTC), with seek and
  transport controls.
- **Shelf.** Drag files in and out of the island.
- **System controls.** Display brightness read and write, and microphone mute.
- **OSD over exclusive fullscreen.** Volume, brightness and mute, drawn by a small signed
  helper process. The native Windows volume flyout can be hidden (off by default).
- **Weather.** An hourly forecast from Open-Meteo, located by Windows, IP or a city.
- **Themes.** Material worlds (Halka, Firn, Kablo, Şerit, Gece), each with its own look and
  opening motion, and an accent pick where the theme allows it.
- **Eight languages.**
- **Everyday behavior.** Single instance, tray icon, start with Windows, per-monitor DPI,
  update check, and setup and uninstall in one installer.

Some features of the old WPF app are not back yet. The list is in
[`docs/quality/2026-11-29-parity-wpf-031.md`](docs/quality/2026-11-29-parity-wpf-031.md).

## Install

The latest public release is still the WPF app, **0.3.3**. The Rust **0.4.0** is not out yet,
so a download from the [Releases](https://github.com/berkeerdo/Plith/releases) page today
gives you the WPF version.

When 0.4.0 ships, download `Plith-Setup-<version>.exe` from Releases and run it. Plith is
signed with a self-signed certificate, not a public CA, so Windows shows "Microsoft Defender
SmartScreen prevented an unrecognized app from starting" the first time. Click
**More info**, then **Run anyway**.

Uninstall from **Settings, Apps, Installed apps**, or run the installer again.

### Anti-cheat note

The OSD helper is a passive overlay: it reads no game memory and injects no input. To draw
over exclusive fullscreen it uses UIAccess and an undocumented window band API
(`CreateWindowInBand`), a technique other overlay tools also use. Some competitive
anti-cheats may still treat any UIAccess overlay with suspicion. If you play ranked matches
in such a game, exit Plith from the tray first.

## Build from source

Requirements: Windows 11 x64 and the Rust toolchain pinned in `rust-toolchain.toml`
(rustup installs it, with clippy and rustfmt, on first use). Node is needed only for the
repository checks.

```powershell
git clone https://github.com/berkeerdo/Plith.git
cd Plith
cargo build --release --workspace
```

The OSD helper must be UIAccess and signed, and the installer embeds both executables:

```powershell
pwsh scripts\build-osd.ps1     # plith-osd.exe with uiAccess, signed
pwsh scripts\build-setup.ps1   # release\Plith-Setup-<version>.exe
```

UIAccess only works for a binary signed with a certificate Windows trusts and installed
under Program Files. The scripts look up a certificate with the subject `CN=Plith Self-Signed`
in your store and never create one. `build-setup.ps1` also pins the maintainer's certificate
thumbprint, so a signed installer is a maintainer build. An unsigned `cargo build` of the
helper still runs, with a plain topmost window instead of the UIAccess band.

## Architecture

Two processes:

- `plith.exe` runs at **medium integrity**: the notch, all pages, services, tray and
  settings. Drag and drop works in process, so the shelf is one surface.
- `plith-osd.exe` is a small **UIAccess** helper that draws only the OSD, fed over a named
  pipe.

The UI thread never draws; a render thread owns every graphics object (D3D11, Direct2D,
DirectWrite, DirectComposition).

| Crate | Role |
|---|---|
| `plith` | The app: composes the engine, the shell and the services |
| `plith-core` | Pure logic with no Windows dependency: springs, timeline, island state machine, geometry, page layout |
| `plith-render` | The renderer on its own thread, with a vblank frame clock |
| `plith-shell` | The notch window: hit testing, input, hover, fullscreen detection, drag and drop, tray |
| `plith-audio` | Voicemeeter Remote API, Core Audio endpoints, endpoint pinning, mic mute |
| `plith-media` | SMTC sessions, seek, output picker data |
| `plith-system` | Display brightness and native flyout suppression |
| `plith-weather` | Open-Meteo forecast over WinHTTP |
| `plith-ipc` | Named pipe protocol between the notch and the OSD helper |
| `plith-osd` | The UIAccess OSD helper |
| `plith-setup` | The installer: install, repair, update and remove |
| `plith-host` | Windows helpers shared by the binaries: log file, language, Run key, WinHTTP GET, signature check |

Design notes live in [`docs/`](docs/README.md), and decisions in `docs/decisions/`.

## Credits

- The topmost-over-fullscreen band window technique comes from
  [VoicemeeterFancyOSD](https://github.com/A-tG/VoicemeeterFancyOSD) (MIT, A-tG and
  contributors). See [`NOTICE.md`](NOTICE.md) for the full attribution.
- The approach to hiding the native Windows flyout is inspired by
  [ModernFlyouts](https://github.com/ModernFlyouts-Community/ModernFlyouts).
- `VoicemeeterRemote64.dll` ships with the user's Voicemeeter installation by
  [VB-Audio Software](https://vb-audio.com/Voicemeeter/) and is not redistributed by Plith.

## License

[MIT](LICENSE). See the file for the full text.
