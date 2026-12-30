# InrustrialCraft 2

Clean-room Rust implementation for the Horizon engine inspired by classic **IndustrialCraft 2** (originally by Alblaka and the IC2 team). Written from scratch in Rust with newly created original assets — contains no code, textures, models, sounds, icons, or language files from the original Java mod or Minecraft.

## Features
- **EU Power Network**: Generators (coal, geothermal, solar, wind, water, nuclear), tiered cables and transformers (LV/MV/HV/EV), BatBox, MFE, and MFSU storage.
- **Industrial Processing & Farming**: Macerator, Electric Furnace, Extractor, Compressor, Recycler, Mass Fabricator, Terraformer, and IC2-style cross-breeding crops.
- **Tools & Powered Armor**: Mining Drill, Chainsaw, Mining Laser, NanoSuit, and QuantumSuit.

## Files & Multiplayer
- Server + client mod (`side = "both"`); all machines, energy networks, and powered gear run where the host installs the mod.
- No file I/O, no network access, no subprocesses, and no `unsafe` code.

## Screenshots

![01_machines_and_power](screenshots/01_machines_and_power.jpg)

## Installing

Install `inrustrialcraft_2` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from [`JonathanLStoff/rekkit` releases](https://github.com/JonathanLStoff/rekkit/releases/tag/inrustrialcraft_2) and place it in `horizon-native-mods/`.

## Building from Source

This repository is mounted as a submodule at `mods/inrustrialcraft_2` inside [`JonathanLStoff/rekkit`](https://github.com/JonathanLStoff/rekkit) (which provides the shared `rekkit_core`, `rekkit_hooks`, and `horizon` workspace crates):

```bash
git clone --recurse-submodules https://github.com/JonathanLStoff/rekkit.git
cd rekkit
make hooks-cargo MOD=inrustrialcraft_2 ARGS="test"
python scripts/package_hooks.py inrustrialcraft_2
```

## Contributors

- **Jonathan Stoff** ([@JonathanLStoff](https://github.com/JonathanLStoff))

Built as part of [`JonathanLStoff/rekkit`](https://github.com/JonathanLStoff/rekkit). See [CONTRIBUTORS.md](CONTRIBUTORS.md) for full credits.

## License

Distributed under `MIT`. See [LICENSE](LICENSE).
