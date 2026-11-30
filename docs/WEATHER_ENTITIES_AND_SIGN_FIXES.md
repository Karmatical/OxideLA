# Weather, entity presentation and sign fixes

Reference: local RetroMCP Beta 1.7.3 sources in `minecraft/src/net/minecraft/src`.

- `Packet71Weather`, `NetClientHandler.handleWeather`, `EntityLightningBolt`,
  `RenderLightningBolt`: decode the fixed-point strike position, create a local
  weather effect, play thunder (10000 volume, 0.8–1.0 pitch) and explosion
  (2 volume, 0.5–0.7 pitch), and draw the seeded four-layer branching bolt with
  additive blending. Lifecycle/reflash decisions run at 20 Hz. Seeds are local,
  as they are in Java; they are not supplied by the packet. Initial fire tries
  the strike cell and four random adjacent cells on Normal/Hard with the nearby
  chunks loaded. Reflashes retry the strike cell. Fire requires air plus a solid
  support or a Java-flammable neighbor. It uses local block prediction and the
  four-second pending-update rollback; server confirmations preserve the fire
  and server corrections remove it. No per-frame world scans are used. Global
  sky-light flashes and lightning damage/fire spread remain outside this patch.
- Player corpses retain the existing verified 21-tick death presentation.
  A 100 ms player-destroy grace period accepts a late death-status packet; an
  immediate respawn with the same network ID moves an existing corpse to a
  render-only ID. The grace period is a compatibility extension. Ordinary
  destroys without a death status still remove the player, without inventing a
  death animation for a logout or range despawn.
- `ModelGhast`, `RenderGhast`: use seed 1660 for the nine tentacle lengths,
  original staggered pivots, 0.4 + 0.2*sin(age*0.3+index) pitch, Java coordinate
  conversion and the multiplayer idle render scale 4.5.
- `GuiEditSign`, `TileEntitySignRenderer`, `FontRenderer`: textured sign board,
  unshadowed black text at the original GUI transform scale and vertical offsets,
  integer centered text widths, six-tick edit-marker blinking, and the original
  font character-to-atlas mapping. The allowed-character data is extracted from
  the original client's `font.txt`. The editor remains a front-facing preview;
  wall/post orientation and a full 3D stick are not modeled in the GUI.
- `Entity` water-entry rules: remote living entities, supported physical objects
  (including falling blocks) and dropped items now dispatch splash sound as well
  as particles. Sound playback is independent of the particle option. Local
  player water-entry sounds already existed and are not duplicated.
- `BlockMobSpawner`, `TileEntityMobSpawner`, `TileEntityMobSpawnerRenderer`: cage
  tile 65, nearby smoke/flame every simulation tick, default multiplayer pig,
  preview scale 7/16, -30 degree tilt and the default delay-20 rotation rate.
  Beta's weather packet does not provide a seed; similarly the normal spawner
  client defaults do not supply server-specific mob/delay state. Preview phase
  is client-local and currently advances while out of activation range.

Tests cover weather packet decoding, seeded bolt geometry/lifetime, late death
status/ID reuse/logout behavior, ghast age animation, splash volume/pitch,
font mappings, and spawner particles/preview geometry. GPU review captures live
under `.local/screenshots/weather-spawner/`; additional death, water-effect and
large-coordinate sign render checks pass. These are property/regression checks,
not a claim of complete screenshot equivalence with Java.

## Performance correction

The first implementation scanned 32,768 block IDs per nearby chunk every frame
to find spawners. A release CPU benchmark with 121 loaded chunks, no spawners,
10 warmup frames and five batches of 1,000 calls measured these nanoseconds per
call on the same machine:

| Implementation | Samples (ns per call) | Median |
| --- | --- | --- |
| Full block scans | 1137805, 1112707, 1104717, 1106920, 1126258 | 1112707 |
| Maintained chunk index | 249, 266, 323, 288, 244 | 266 |

`Chunk::set_block` now maintains local spawner positions, so block updates,
region loads and copy-on-write meshing snapshots keep the index consistent.
Rendering and particle ticks visit those positions instead of scanning blocks.
The static pig preview mesh and character-to-glyph mapping are initialized once.
Lightning uploads use their own mesh, eliminating the extra material search
through ordinary entity triangles and full entity mesh copies during strikes.

Reproduce the CPU benchmark with:

```powershell
cargo test --locked --release -p oxide-client --target-dir .local/drop-build spawner_lookup_cpu_benchmark -- --ignored --nocapture --test-threads=1
```

This measures the introduced CPU path, not total frame time or in-game FPS.
Scene contents, GPU work and other simulation/rendering costs still affect FPS.
