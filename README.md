# Hub Atlas

A native mod for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3 in Rust), built for Horizon Nightly 2026-12-06 (`11cd443`), mod API 0.2. Mod id: `hub_atlas`, version 0.4.1-hub.1.

A fork of [World Atlas](https://playhorizon.dev/mods/world_atlas) 0.4.1 by **publicusr** ([source](https://github.com/publicusr/atlas), MIT), changed for the Hub server. All credit for the map itself goes to publicusr; if you want the full mod, install World Atlas.

Changes from World Atlas 0.4.1:
- id and asset namespace `world_atlas` → `hub_atlas` (the registry id belongs to the original);
- built as a native mod for Horizon 11cd443 instead of wasm;
- settings locked and hidden: **surface map only** (no caves), **radar of players only** (no mobs, no items), no overlays and no seed exploring; the map bar keeps only PNG export. Minimap on/off and zoom keys stay.

This is a *weaker* map than the original on purpose, so a survival server can allow a map without x-ray-like views.

## What it does and doesn't do
- **Files:** the map tiles and waypoints it saves in the mod's own data folder, and PNG exports you ask for.
- **Network:** no connections of its own.
- No telemetry, no downloads, nothing started.

MIT, keeping publicusr's copyright (`LICENSE`); the changes are listed in `FORK.md`.

## Layout

- `mod/`: the package's source. `cargo horizon-mod build` in `mod/` makes `target/horizon-mod/hub_atlas.hmod`, byte for byte the file in the release.
- `FORK.md`: what this fork changes, and the original's credits.

## Install

From the release page: put `hub_atlas-0.4.1-hub.1.hmod` in your instance's `horizon-native-mods` folder, enable it in `horizon-mods.txt` (`mod.hub_atlas:true`) and build with the Horizon Launcher:

```sh
horizon-launcher native-build --instance <instance> --version nightly-2026-12-06-11cd443 --trust-native-code
```

Native mods run unsandboxed, with your account's permissions: read the source first.

## Build

```sh
cd mod
horizon-launcher native-lock .   # only if Cargo.lock is missing
cargo horizon-mod build
```

## Licence

MIT, see `LICENSE`.
