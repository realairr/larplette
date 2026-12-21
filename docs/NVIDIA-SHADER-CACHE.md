# NVIDIA: shader heap and shader cache (done by you, no admin for the launcher)

The launcher never asks for administrator rights. Two driver settings matter
for this game; you set both yourself, once.

## 1. Shader heap (needed; the game can crash without it)

The driver setting `0x001ABC0F` needs bit `0x40000000` for the program that
runs the game: `larplette-core.exe`. The core already tries to set it at every start and skips it when it is
already there. Writing the driver database needs admin, so the core cannot do
it from a normal start. Pick one way, once per driver install:

- **`nvidia-profile.bat`** (next to this file's folder): right-click it, run as
  administrator. It only runs `larplette-core.exe nvprofile` and prints the
  result. Exit code 0 means it is set.
- **NVIDIA Profile Inspector** (by hand): find or create a profile, add
  `larplette-core.exe`, set `0x001ABC0F` and tick bit `0x40000000`, apply.

If you already ran VODKA before and it worked, it is probably already set.

## 2. Shader cache size (optional; fewer shader recompiles)

NVIDIA Control Panel -> Manage 3D settings -> Global settings ->
**Shader Cache Size** -> `10 GB` or `Unlimited`, then Apply.

This does not raise base FPS. It only keeps the driver from throwing compiled
shaders away, so the game recompiles less after driver or game restarts.

## The game's own shader compile

On the first runs the core compiles the game's shaders in the background and
stores them in the data folder you chose (`cache\`). While it runs it uses CPU
and the game stutters. Let it finish (leave the game running until the banner
is gone), keep that folder, and do not change `LARP_*` options that affect
shaders between runs: they can start a new compile.
