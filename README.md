# Hub Atlas

A native mod for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.4.1 in Rust), built against Horizon `fe2aeab` using only the mod API, so it fits later builds (checked on Nightly 2026-12-24, `ee172b7`), mod API 0.2. Mod id: `hub_atlas`, version 0.4.1-hub.5.

A fork of [World Atlas](https://playhorizon.dev/mods/world_atlas) 0.4.1 by **publicusr** ([source](https://github.com/publicusr/atlas), MIT), changed for the Hub server. All credit for the map itself goes to publicusr; if you want the full mod, install World Atlas.

Changes from World Atlas 0.4.1:
- id and asset namespace `world_atlas` → `hub_atlas` (the registry id belongs to the original);
- built as a native mod for Horizon (API only) instead of wasm;
- settings locked and hidden: **surface map only** (no caves), **radar of players only** (no mobs, no items), no overlays and no seed exploring; the map bar keeps only PNG export. Minimap on/off and zoom keys stay;
- **other players only on the world map**, never on the minimap. On a server with the server mod `hub_map_players` the open world map shows every player of the same dimension by name; elsewhere the players within 96 blocks;
- **no coordinates** anywhere (map, minimap, waypoints; a shared waypoint is a code);
- on a server that sends a perk list through [`serverkeys`](https://github.com/roman25565/serverkeys-horizon), the map, minimap and waypoints open only with the perk *Cartographer* (`atlas_map`); in single player and on servers without that list nothing is locked;
- interface in English, Ukrainian and Russian.

`mod/README.md` is the original World Atlas README, kept as it was: it describes the full mod, including the cave layers and the mob radar that this fork turns off.

This is a *weaker* map than the original on purpose, so a survival server can allow a map without x-ray-like views.

## Multiplayer warning

A minimap and a player radar are utilities that some servers don't allow. Check a server's rules before you use it
there. The mod doesn't hide itself from a server.

## What it does and doesn't do
- **Files:** the map tiles and waypoints it saves in the mod's own data folder, and PNG exports you ask for.
- **Network:** no connections of its own; it reads the perk list `serverkeys` received over the game's connection, and while the world map is open it asks the server you play on once a second where the other players are (an empty message on an optional channel; nothing is sent to a server without `hub_map_players`).
- No telemetry, no downloads, nothing started.

MIT, keeping publicusr's copyright (`LICENSE`); the changes are listed in `FORK.md`.

## Layout

- `mod/`: the package's source. `cargo horizon-mod build` in `mod/` makes `target/horizon-mod/hub_atlas.hmod`, byte for byte the file in the release.
- `FORK.md`: what this fork changes, and the original's credits.

## Install

From the release page: put `hub_atlas-0.4.1-hub.5.hmod` in your instance's `horizon-native-mods` folder, enable it in `horizon-mods.txt` (`mod.hub_atlas:true`) and build with the Horizon Launcher:

```sh
horizon-launcher native-build --instance <instance> --version nightly-2026-12-24-ee172b7 --trust-native-code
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
