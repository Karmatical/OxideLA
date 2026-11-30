# Sky parity: clouds, stars, sun and moon

The implementation follows the local RetroMCP Beta 1.7.3 sources:
`RenderGlobal.renderStars`, `renderSky`, `renderClouds`, `renderCloudsFancy`,
`World.getStarBrightness`, `World.func_628_d`, and `WorldProvider.getCloudHeight`.

The native renderer draws opaque terrain before the sky. The sky, sunrise,
sun, moon, and stars draw at a reversed depth of 1e-5, beyond all terrain, and
pass only where depth is still cleared, so they show through gaps in the
terrain. An exact-zero depth lost clipped sunrise and star triangles on OpenGL. Entities and translucent layers still composite over the
background in their existing order. [GPU measurements](PERFORMANCE.md#sky-shading-behind-opaque-terrain).

- Stars use Java Random seed 10842, 1,500 placement attempts, and the original
  780 rotated quads at radius 100. The field rotates with celestial angle.
  Night brightness and rain attenuation use the original formulas, including
  the squared contribution produced by source-alpha additive blending.
- Fast clouds use a double-sided plane at height 108.33, 32-block quads,
  a 512-block-wide area, and a 2,048-block texture repeat.
- Fancy clouds use the original 12x horizontal scale, 4-block thickness,
  8-texel patches, face selection, half-texel side sampling, and face shading
  (bottom 0.7, top 1.0, X sides 0.9, Z sides 0.8). A depth prepass prevents
  hidden surfaces accumulating alpha. Both modes blend with alpha 0.8 and fog.
- The embedded `environment/clouds.png` and texture-pack overrides are loaded
  through the existing texture array. Graphics: Fast/Fancy selects the mode.
  The Cloud Height slider adjusts the layer from 108 to 256 blocks in both modes,
  defaults to the vanilla height of 108, and is saved with the client settings.
  It appears in Options > Video Settings.
  Clouds drift at 0.03 blocks per client tick, independently of world time;
  the current renderer derives client ticks from elapsed time at 20 Hz.
- Both effects are disabled in the Nether and cleared when leaving a world.
  Rain and thunder colours are supported. Thunder (strength times rain strength)
  greys the sky and clouds, dims the fog by half, and takes up to five more
  levels off the sky light. A server never sends it, so only native
  singleplayer shows it.
- Fog: the sky is blended into the fog by `1 - (1 / (4 - distance)) ^ 0.25` for
  the render distance setting, and the fog colour is multiplied by a value that
  eases a tenth of the way each tick toward the light at the eye, weighted by
  the setting (no effect at Far). With the eye in lava the fog is
  (0.6, 0.1, 0) at exponential density 2; in water (0.02, 0.02, 0.2) at 0.1.
- The sun (`terrain/sun.png`, half size 30 at height 100) and moon
  (`terrain/moon.png`, half size 20 at -100) turn with the stars by the
  celestial angle. They add their texels (`SRC_ALPHA, ONE`) with alpha
  1 - rain, so rain hides them completely, and they never change the
  framebuffer's alpha.
  The celestial pass now uses a fullscreen sky triangle and intersects each
  camera ray with those planes in the inverse celestial frame. It no longer
  projects and clips the sun/moon mesh vertices. This preserves their texture
  orientation, angular size, additive blending, horizon cutoff and rain fade
  while keeping rendering independent of world coordinates and sky-quad clipping.
- The sunrise/sunset glow follows `WorldProvider.calcSunriseSunsetColors`. It
  appears while the cosine of the celestial angle is within 0.4 of zero, as a
  16-segment fan turned 90 degrees about X and flipped after noon. It is drawn
  before the sun and moon with normal alpha blending.
- Like the stars, these skip pixels below the horizon (Beta covers that with
  its lower sky plane). Draw order matches `renderSky`: glow, then sun and
  moon, then stars. They are not yet in the Java numeric fixture; their
  geometry comes from the b1.7.3 `renderSky` and the C++ reference port.
  Falling rain and impact splashes are covered in [rain rendering](RAIN_PARITY.md).

`python scripts/trace-sky-parity.py` extracts and executes the local Java method
bodies verbatim with a recording Tessellator and inert GL calls. It writes an
oracle under `.local/retromcp/trace/sky/`; it does not modify the decompiled sources.
The checked-in numeric fixture is `data/vanilla-sky.json`.

Verification:

```powershell
cargo test -p oxide-client sky::tests
cargo test -p oxide-client clouds_and_stars_render -- --ignored --nocapture
cargo test -p oxide-client sun_moon_and_sunrise_render -- --ignored --nocapture
```

The numeric tests compare all 3,120 Java star vertices, 528 time/weather rows,
and cloud counts plus sampled positions, UVs and shading for both modes at
heights 64, 110 and 120, with positive animation and negative world coordinates.
The GPU test checks both cloud modes, visible additive stars, rain hiding stars,
Nether exclusion, and writes day/night images to `.local/screenshots/sky/`.
The celestial GPU test also follows both bodies at ten daytime/nighttime samples
after the main-menu world-reset/options/resize sequence at remote world
coordinates. Clear-sky noon and midnight captures were visually checked after
the sky-direction change. All 274 regular workspace tests passed. The reported
live os-mc.net view has not been rechecked through Computer Use.
