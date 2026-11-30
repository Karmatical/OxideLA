# Rain, fire, small item models and menu text

Reference: the local RetroMCP Beta 1.7.3 sources and original client SHA-1
`43db9b498cb67058d2e12d394e6507722e71bb45`.

- `EntityRenderer.addRainParticles` selects an impact with reservoir sampling,
  then plays `ambient.weather.rain` with the original counter delay. Open rain
  uses volume 0.2/pitch 1; overhead covered rain uses 0.1/0.5. Audio sampling
  runs at 20 Hz independently of particle settings, and respects weather,
  biome, precipitation height and dimension. Particle generation remains optional.
- `Render.renderEntityOnFire` uses alpha-tested, depth-writing fire sheets.
  Transparent flame texels previously wrote depth, hiding later layers and
  objects behind the sheets. The shader now discards those texels. Geometry and
  animated pixels remain checked against the existing executed Java references;
  the fire geometry/overlay oracle was also rerun against RetroMCP for this fix.
- `EffectRenderer.renderParticles` inherits depth writes. Oxide now does too,
  so later translucent blocks cannot paint over nearer breaking fragments.
- `RenderBlocks.renderBlockOnInventory`, `BlockButton.setBlockBoundsForItemRender`
  and `BlockSnow` supply the separate stair, button and snow item bounds. Hands
  and dropped items now share these models, independent of placement metadata.
  The inventory stair painter excludes the internal portion of the tall riser.
- `FontRenderer` uses integer GUI origins. Text now snaps to that grid; the main
  menu footer uses separate rows when its two labels would overlap.

Verification includes deterministic audio at 20/60 frames per second, sheltered
and dry weather, item bounds and dropped model coverage, executed Java fire
geometry/texture references, and GPU pixel checks for fire cutouts and particle
depth. GPU review images are in `.local/screenshots/small-bug-parity/` and
`.local/screenshots/visual-effects/`.

```powershell
cargo test --locked -p oxide-client
cargo test --locked -p oxide-client fire_cutouts_and_breaking_particle_depth -- --ignored
cargo test --locked -p oxide-client small_item_models_and_resized_menu_text -- --ignored
cargo test --locked -p oxide-client water_fire_and_pickup_effects_render -- --ignored
```

The captured menu sizes are 320x240, 641x481, 853x480, 960x720 and 1281x961.
These GPU tests use the configured local Beta textures and do not open a window.
