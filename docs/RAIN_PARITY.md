# Rain rendering

Server protocol 14 weather reason 1 starts rain; reason 2 stops it. Rain now
renders as animated, crossed texture sheets around the view, with impact
particles on exposed surfaces. Sky and lighting dimming use the existing path.

The local RetroMCP Beta 1.7.3 `EntityRenderer.renderRainSnow`,
`EntityRenderer.addRainParticles`, `EntityRainFX`, `BiomeGenBase` and
`World.findTopSolidBlock` supply the reference behavior:

- Rain covers a 10-block radius on Fancy and 5 on Fast, with per-column Java
  random seeds, animated texture coordinates, distance alpha and daylight tint.
- Columns start above the highest solid material or liquid, including roofs.
  Missing chunks are skipped. The Nether, deserts and snow biomes get no rain.
- Impact sampling runs at 20 Hz within 10 blocks of the viewer. Fast mode
  reduces sampling from 100 to 25 attempts per tick. The particle budget and
  existing All/Reduced/Off options apply to these impacts.
- Rain impact sprites use indices 19–22, upward initial motion, gravity 0.06,
  drag 0.98, collision and short randomized lifetimes. Lava emits smoke.
- The embedded 64x256 `environment/rain.png` and texture pack replacements are
  normalized into the shared texture array. Rain depth-tests against terrain;
  the rain pass does not overwrite foreground depth.

Existing splash particles finish their short lifetimes when rain stops. On a
server, falling rain follows the server's boolean weather state, as Beta's
client does (it sets the strength to 0 or 1 at once). In native singleplayer
the world's own strength is drawn, so rain fades in and out over 100 ticks.

Rain sound was subsequently implemented independently of particle settings;
see [rain, fire and small item parity](SMALL_RENDER_AUDIO_PARITY.md) for the
original sound counter, impact sampling and covered/open rain behavior.

Verification:

```powershell
cargo test -p oxide-client --locked
cargo test -p oxide-client rain_and_splashes_render -- --ignored --nocapture
```

Tests cover decoded weather packets, wet/dry transitions, precipitation height,
roof occlusion, dry/cold biomes, Nether exclusion, animation, quality radius,
20 Hz impact emission and visible splash pixels. GPU captures are written under
`.local/screenshots/weather/`.
