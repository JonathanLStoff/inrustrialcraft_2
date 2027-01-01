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

Install `inrustrialcraft_2` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from [Releases](https://github.com/JonathanLStoff/inrustrialcraft_2/releases/latest) and place it in `horizon-native-mods/`.

## Original Mod

Based on [IndustrialCraft 2](https://www.industrial-craft.net) by Alblaka, Player, alexthesax, Elementalist, RichardG, Feanturi, tahu44 and Lurch1985. Contributions by many people.

## Contributors

- **Jonathan Stoff** ([@JonathanLStoff](https://github.com/JonathanLStoff))

See [CONTRIBUTORS.md](CONTRIBUTORS.md) for full credits.

## License

Distributed under `MIT`. See [LICENSE](LICENSE).
