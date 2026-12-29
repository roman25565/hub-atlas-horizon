# Hub Atlas — `hub_atlas`

A fork of [World Atlas](https://github.com/publicusr/atlas) 0.4.1 by publicusr (MIT, see LICENSE) for one
server.

Changes from upstream 0.4.1:
- mod id and asset namespace renamed `world_atlas` → `hub_atlas` (the registry id belongs to upstream);
- built as a native mod pinned to Horizon 11cd443 instead of wasm (`atlas-explore` inlined as `src/atlas_explore`);
- settings locked and not shown: surface layer only, radar of players only, no overlays or seed exploring;
  the map bar keeps only PNG export; minimap on/off and zoom keys stay.

Changes in 0.4.1-hub.2 and 0.4.1-hub.3:
- no coordinates anywhere (map, minimap, waypoints; a shared waypoint is a code, `/atlas add` takes only `~`);
- the map, minimap and waypoints open with the server's perk *Cartographer* (read through `serverkeys`);
  nothing is locked in single player or on servers that send no perk list;
- Ukrainian and Russian translations; the language is picked up when changed in game.

Changes in 0.4.1-hub.5:
- the minimap never shows other players; only the world map does;
- the world map shows every player of the same dimension, with names, on a server with the mod
  `hub_map_players` (asked once a second while the map is open, `src/others.rs`). Without it: the players
  within 96 blocks, as before. The channels are optional, so old and new clients and servers fit together.
