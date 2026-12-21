# Architecture

Larplette is a stripped copy of the VODKA Xbox Series compatibility layer. Only the runtime architecture and a small frontend remain.

## Flow

```
Larplette.bat
  -> larplette.exe (iced GUI, chosen data folder, env vars, bundled DLL paths)
      -> larplette-core.exe run <game.exe> --execute --console series-s|series-x
          -> larp-loader (PE mapping, imports, TLS, exports)
          -> larp-hle (Win32/Xbox system calls, storage, input, audio, settings)
          -> larp-gpu (D3D12 host, rendering, upscalers, frame generation)
          -> larp-shader (shader containers, translation, replacement shaders)
          -> game
```

## Workspace

| Path | Role |
| --- | --- |
| `apps/larp` | `larplette-core.exe` CLI: inspect, census, translate, shader manifest, prepare, run, config. |
| `crates/larp-core` | Config paths, logging, policies, shared helpers. |
| `crates/larp-pe` | PE image parsing. |
| `crates/larp-loader` | Image mapping, import patches, TLS, crash handling. |
| `crates/larp-hle` | High-level emulation of Xbox/Windows modules: files, storage, xmem, xstore/offline, gameinput, settings and F10 menu, networking pass-through. |
| `crates/larp-gpu` | D3D12 device/recording layer, overlay, DLSS/FSR/XeSS upscaling, Streamline frame generation, Reflex, frame warp. |
| `crates/larp-shader` | Shader container parsing, translation and host pipeline checks. |
| `crates/larp-formats` | Asset formats (BCPack, etc.). |
| `crates/larp-game` | Title-specific settings, prompts, shader fixes. |
| `crates/larp-overlay` | In-game HUD/menu renderer (F9/F10) and themes. |
| `crates/larp-pipeline` | Pipeline cache and manifests. |
| `crates/larp-deflate`, `crates/larp-opus` | DEFLATE and Opus decoders built from `third-party/`. |
| `crates/larp-ultrawide` | Any-resolution / ultrawide patches. |
| `crates/larp-tracy` | Optional Tracy profiler hooks. |
| `apps/larplette` | Portable iced launcher: data-folder picker, game picker, graphics settings, logs, rebuild button. |
| `D3D12/`, `dlss/`, `streamline/`, `fsr/` | Bundled runtime DLLs loaded from disk beside `larplette-core.exe`. |
| `shaders/replace/` | Replacement HLSL compiled by `apps/larp/build.rs` into `shader-replace`. |
| `third-party/` | C sources for libdeflate 1.27 and Opus 1.5.2. |
| `vendor/` | Vendored Rust crates (offline Cargo build). |
| `.cargo/config.toml` | Points Cargo at `vendor/` and sets Tracy flags. |

## Runtime file lookup

- `D3D12\D3D12Core.dll` beside `larplette-core.exe` — D3D12 Agility SDK 1.620.2 (exports in `apps/larp/src/agility.rs`).
- `dlss\` — `nvngx_dlss.dll`, optional `nvngx_dlssd.dll`; set via `LARP_DLSS_PATH`.
- `streamline\` — `sl.interposer.dll`, `sl.common.dll`, `sl.dlss_g.dll`, `sl.reflex.dll`, `sl.pcl.dll`, `nvngx_dlssg.dll`; set via `LARP_STREAMLINE_DIR` (also the default folder beside the exe).
- `fsr\` — FidelityFX loader and upscaler/frame-generation DLLs; set via `LARP_FSR_PATH`.
- `SDL3.dll` — optional controller backend; loaded from `LARP_SDL_PATH` or the executable folder.

## Settings

`larplette-core.exe` reads `settings.ini` per title under `LARP_DATA_DIR` (or `%LOCALAPPDATA%\larp\data`) and environment variables. The frontend sets the main variables for the session and can keep data/cache portable in `data\` and `cache\`.
