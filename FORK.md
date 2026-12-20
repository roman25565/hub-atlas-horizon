# Hub Atlas — `hub_atlas`

A fork of [World Atlas](https://github.com/publicusr/atlas) 0.4.1 by publicusr (MIT, see LICENSE) for one
server.

Changes from upstream 0.4.1:
- mod id and asset namespace renamed `world_atlas` → `hub_atlas` (the registry id belongs to upstream);
- built as a native mod pinned to Horizon 11cd443 instead of wasm (`atlas-explore` inlined as `src/atlas_explore`);
- settings locked and not shown: surface layer only, radar of players only, no overlays or seed exploring;
  the map bar keeps only PNG export; minimap on/off and zoom keys stay.
