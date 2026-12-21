# larplette

Clean, offline core of VODKA (a fork of `larp`, GPL-3.0-or-later): an Xbox Series compatibility layer that runs your own legally owned copy of the title on Windows x64. Tuned for NVIDIA RTX 40 and RTX 50 cards (the RTX 50 series is the main target).

## What is in this repo

- `apps/larp` — the `larplette-core.exe` command-line runtime (Larplette core, based on VODKA).
- `crates/` — the compatibility layer architecture (see [ARCHITECTURE.md](ARCHITECTURE.md)).
- `apps/larplette` — portable iced (Rust) launcher GUI: game picker, graphics settings, presets, mods list, overlay settings, data-folder picker, logs. No PowerShell, no WebView2.
- `fsr/` and `SDL3.dll` — bundled, hash-pinned runtime DLLs with their upstream licenses. The NVIDIA and Microsoft DLLs for `dlss/`, `streamline/` and `D3D12/` are **not** in this repository: add them yourself (see [RUNTIMES.md](RUNTIMES.md)).
- `shaders/replace/` — replacement shader sources compiled at build time into `shader-replace\` beside `larplette-core.exe`.
- `third-party/` — libdeflate and Opus sources needed by the build.
- `vendor/` — vendored Cargo dependencies, so the build works without network.

## Removed from upstream VODKA

- The whole Tauri/WebView2 launcher, its auto-installer, updater and version downloader.
- All runtime download scripts (D3D12, DLSS, FSR, Streamline, SDL3 downloader).
- CI, evals, release/publishing scripts, Linux packaging and upstream marketing docs.

There is no downloader, updater or telemetry code in the frontend or the core. `larplette-core.exe` only loads files from disk.

## Portable data

The launcher never writes next to the executable or into Program Files. On first start it uses `%LOCALAPPDATA%\Larplette`; use **Change folder...** to pick any folder. That folder holds `larplette.json` (launcher settings), `logs\`, `data\` (`LARP_DATA_DIR`) and `cache\` (`LARP_CACHE_DIR`). A tiny `%LOCALAPPDATA%\Larplette\location.txt` only remembers the chosen folder between runs. Folders inside the source tree are rejected because `larplette-core.exe` refuses game-derived data under `.larp-root`.

## Requirements

- Windows 10/11 x64, an RTX 5070 (or any Direct3D 12 GPU with Shader Model 6.6 and 8 GB+ VRAM).
- Rust 1.98.1 (`rust-toolchain.toml`) and Visual Studio Build Tools (C++ compiler).
- `dxc.exe` in `PATH` or in the `DXC` environment variable (compiles replacement shaders during the build).
- Your own copy of the game. No game files or game assets are included.

## Quick start

1. Put the NVIDIA and Microsoft runtime DLLs in place as listed in [RUNTIMES.md](RUNTIMES.md).
2. Build once (offline, uses `vendor/`): run `build.bat`, or build both binaries:
   ```powershell
   cargo build --release -p larp --offline
   Copy-Item target\release\larplette-core.exe .\larplette-core.exe -Force
   Copy-Item target\release\shader-replace .\shader-replace -Recurse -Force
   cargo build --release -p larplette --offline
   Copy-Item target\release\larplette.exe .\larplette.exe -Force
   ```
3. Run `Larplette.bat` (or `larplette.exe`).
4. Pick your data folder and game executable, then press **Launch game**.

## Launcher features

- **Presets** (after VODKA's own): all use DLSS upscaling and DLSS frame generation.

  | Preset | DLSS mode | Draw distance | Crowd and traffic | Textures |
  | --- | --- | --- | --- | --- |
  | max fps | performance | 50% | 40% | 1 level down |
  | performance | balanced | 70% | 50% | full |
  | balanced | quality | 80% | 75% | full |
  | quality | quality | 100% | 100% | full |

- **F9 graph mode:** the launcher's overlay option `graph` (`LARP_PERF_OVERLAY=graph`) shows a small panel with the name LARPLETTE and the frame-time graph only: no figures, no labels. F9 in game still cycles to the full panel.
- **Preset files:** `load file` / `save file` in the launcher read and write a preset as JSON (the launcher's own settings, minus the game path). `presets\rtx50-1080p-180hz.json` is the owner's: 1920x1080, 180 Hz, DLSS quality, DLSS frame generation 3x, game cap 60 (60 x 3 = 180 Hz), Reflex on, draw distance 80%, crowd and traffic 75%, F9 graph overlay and the shader banner shown so you can see when compiling ends.
- **CPU levers:** draw distance, crowd density, traffic density and texture detail. `f10` sends nothing and leaves the option free in the in-game F10 menu; any other value is passed at launch and locks that F10 option for the session. The game is mostly CPU-bound: start with draw distance and crowd/traffic before lowering DLSS quality.

## Frontend defaults

- Console profile: `series-s` (switchable to `series-x`).
- Resolution: `1920x1080` (other 16:9/16:10/21:9 sizes selectable).
- Frame-rate cap: `60` (up to `120`).
- Upscaler: `dlss` in `quality` mode.
- Frame generation: `2x` via DLSS (Streamline), or `off` / `3x` / `4x`.
- NVIDIA Reflex: `on` (`off` / `boost` available).
- Overlay (F9/F10): off/compact/full F9 panel, its corner and size, F10 menu size, overlay opacity and hiding the shader progress banner.
- Runtime paths are set automatically to `dlss\`, `streamline\`, `fsr\`, `SDL3.dll` and the bundled `D3D12\` folder beside `larplette-core.exe`.
- Game-derived data never goes inside the repo (`larplette-core.exe` refuses paths under `.larp-root`). By default saves, settings and cache use `%LOCALAPPDATA%\larp`; tick the separate-data option to keep them in `%LOCALAPPDATA%\larplette`.

`D3D12\D3D12Core.dll` must sit beside `larplette-core.exe`; the frontend copies the built `target\release\larplette-core.exe` to the repo root before launch.

## Command line

```powershell
$env:LARP_DLSS_PATH = "$PWD\dlss"
$env:LARP_STREAMLINE_DIR = "$PWD\streamline"
$env:LARP_FSR_PATH = "$PWD\fsr"
$env:LARP_RESOLUTION = '1920x1080'
$env:LARP_FRAME_RATE = '60'
$env:LARP_UPSCALER = 'dlss'
$env:LARP_UPSCALER_SCALE = '0.6667'   # a number 0.33-1.0: quality 0.6667, balanced 0.58, performance 0.5
$env:LARP_DRAW_SCALE = '70%'
$env:LARP_CROWD_DENSITY = '50%'
$env:LARP_TRAFFIC_DENSITY = '50%'
$env:LARP_FRAME_GENERATION = '2x'
$env:LARP_FRAME_GENERATOR = 'dlss'
$env:LARP_REFLEX = 'on'
.\larplette-core.exe run 'F:\Games\Title\game.exe' --execute --console series-s
```

Other options: `.\larplette-core.exe --help`, `.\larplette-core.exe config`, `.\larplette.exe --help`. Launcher logs are written to `<data folder>\logs\`.

## Changes on top of VODKA v0.8.1

VODKA's core has the best community-measured NVIDIA results (PortWatch, RTX 4070 reference, 2026-12-11: VODKA 31.7 FPS, CNF 29, others 14-27). It already carries larp-more-better's main CPU work: the subrender scheduler, lighting splits, the record pool fix and the DXCache trimmer. On top of it:

- Crash and freeze guards from larp-more-better: `jobpool` (job pool), `poolfull` (full pool trap) and `vehfree` (vehicle free-list), hooked only for the known game build hash.
- Launcher fixes: `LARP_UPSCALER_SCALE` was sent as a mode name, which the core ignored, so the DLSS mode setting had no effect. The old Performance preset switched RTX cards to FSR.
- The vendored crates are restored byte for byte (`.gitattributes` keeps git from changing line endings), so `cargo build --offline` verifies them again.

Sources reviewed and what was taken or left out: [RESEARCH.md](RESEARCH.md).

## Notes

- This is a local working copy of the architecture, not an official VODKA release.
- The core emulates console network APIs, but the game reaches loopback only: connections, lookups and WinHTTP requests to any other host fail (`crates/larp-hle/src/modules/net.rs`). Neither the core nor the launcher downloads or updates anything.
- Do not commit your game files, saves, caches or `larplette.json`; they are ignored by `.gitignore`.

Shader cache and driver profile (done by hand, no launcher admin): [docs/NVIDIA-SHADER-CACHE.md](docs/NVIDIA-SHADER-CACHE.md).
