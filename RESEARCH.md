# Launcher research and security notes

Reviewed on 2026-12-20. No third-party source code was copied into this repository; the features below were re-implemented in Rust/iced and the third-party projects are credited for the ideas.

| Project | License | Language | Stars | What we looked at |
| --- | --- | --- | --- | --- |
| [Playnite](https://github.com/JosefNemec/Playnite) | MIT | C# | ~14.8k | Library manager: unified game list, per-game settings, play/launch flow, plugins. |
| [Lutris](https://github.com/lutris/lutris) | GPL-3.0 | Python | ~10.5k | Runner configuration and launcher presets. |
| [Heroic Games Launcher](https://github.com/Heroic-Games-Launcher/HeroicGamesLauncher) | GPL-3.0 | TypeScript | ~13k | Library UI, per-game settings, one-click presets. |
| [Prism Launcher](https://github.com/PrismLauncher/PrismLauncher) | GPL-3.0 | C++ | ~11.4k | Isolated instances, archive extraction hardening. |
| [Hydra](https://github.com/hydralauncher/hydra) | Apache-2.0 + Commons Clause | Rust/TS | ~18k | Excluded from code reuse: Commons Clause restricts selling, not GPL-compatible for this repo. |

## Source review findings

Quick read-only review of the cloned HEAD sources (`Playnite`, `lutris`, `PrismLauncher`), focused on secrets, network handling, process execution and archive extraction. This was not a full line-by-line audit.

- **Secrets:** no hardcoded API keys, private keys or passwords found in the scanned source trees.
- **Lutris:** `lutris/runners/libretro.py` downloads `http://buildbot.libretro.com/assets/frontend/info.zip` over plain HTTP and calls `ZipFile.extractall()` on it without path checks; `lutris/services/ea_app.py` enables unsafe legacy TLS renegotiation for one EA endpoint. Not copied; our launcher performs no downloads or archive extraction.
- **Playnite:** plugins and scripts run in-process with full user rights; `Process.Start` launches game executables/URLs; extensions are installed with `ZipFile.ExtractToDirectory`; downloads use the legacy `WebClient`. Fine for a local manager, but it confirms plugins/mods must be treated as trusted code.
- **Prism Launcher:** GitHub security advisories list three historical archive path-traversal issues (GHSA-g7mw-q872-w63w, GHSA-gq28-qx55-mh2r, GHSA-wxgx-8v36-mj2m). Current `launcher/archive/ExtractZipTask.cpp` checks that each extracted file stays inside the target folder and `ArchiveWriter.cpp` uses libarchive `SECURE_NODOTDOT`/`SECURE_SYMLINKS`. We adopted the same containment rule for mods and data folders.
- **Hydra:** license contains Commons Clause, so no code or assets were taken.

## What we adapted

- **Presets** (idea from Lutris/Heroic): one-click Quality (DLSS), Balanced (DLSS) and Performance (FSR) profiles.
- **Mods tool** (idea from Playnite/Vortex-style managers, hardened following Prism): lists `.dll`/`.asi` files in the chosen data folder's `mods\` directory, ignores directories and anything resolving outside that folder (including symlinks/junctions), and only passes `LARP_MODS_DIR` when the user enables it. Mods are unsigned native code loaded into the game process, so the UI warns about trust.
- **Data folder validation** (following Prism's containment rule): the chosen folder must resolve outside the source tree and outside any folder with `.larp-root`, matching the runtime's own policy.

## Engine and settings sources (2026-12-21)

Reviewed for anything that raises FPS on NVIDIA beyond VODKA v0.8.1. Only engine code and settings were taken: no downloaders, updaters, URLs or telemetry. Deleted or private repositories were read from community archive copies.

| Source | Taken | Left out, and why |
| --- | --- | --- |
| skuza-oss/vodka | The base core; launcher preset values (`graphics-presets.ts`) | The Tauri launcher, updater, runtime downloaders |
| larp-more-better/larp-more-better (v0.8.1) | `jobpool`, `poolfull`, `vehfree` guards and their hook-table entries; (the nvngx_dlssg multi-frame gate was ported and then removed: not needed on RTX 50) | `present_queue` and ~50 performance flags: wired into dozens of frame-generation, Reflex and host call sites, and they cannot be tested here without the hardware |
| dashdogy/MFG-Unlocker | The idea, confirmed by the LMB patch | Its source needs unpublished kernel caches and CUDA to build |
| 4lwayz's port comparison | The FPS comparison used to choose the base | — |
| larpcity/larp, Marvisak/VIctory, ReTerryDavis/ReVictory, sebbeeee/foxhound, fxceless/victory-fork, lobomfz/VIctory-xmem, ByBogdy/victory-bogdy, VGLALALA/ReVictory-RDNA3 | Nothing | Those PortWatch measured run slower than VODKA on NVIDIA; the RDNA3 work is AMD-only |
| stellarr-studio/kelvaroq, LooperSalty/AnyXboxX, ivall/TuxBox, ivall/xcl, tyr0nsur/Darner, letilav0/VISE | Nothing | Nothing found that adds NVIDIA performance to this core |
| dexifried/cnf-launcher, LuckyHead11/ViceLauncher, isaac-btw/AmericasLauncher | Nothing | Launchers and frontends with no engine code to port |
| outcome's ultrawide mod | Nothing yet | The launcher already offers 3440x1440; the mod's HUD and FOV changes were not ported |
