# Flowing-water texture scale

Fixed on 4 November 2026 using the local RetroMCP Beta 1.7.3 reference
(client SHA-1 `43db9b498cb67058d2e12d394e6507722e71bb45`).

The previous flowing UVs covered half the original texture range in each axis,
making the pattern look approximately twice as large. Rotating surfaces also
sampled a clamped single tile. Original `RenderBlocks.renderBlockFluids` centers
flowing surface UVs between four tiles with an eight-pixel rotation radius.
`TextureWaterFlowFX.tileSize = 2` and `RenderEngine.updateDynamicTextures` repeat
the same 16-pixel animated sprite into all four slots; they do not enlarge it.

The corrected path uses the original UV range and wraps the flowing sprite
across tile boundaries. Side faces use the original full-width range, orientation
and 0.01-pixel edge inset. The bottom uses the still-water texture. Surface
orientation now follows the same fluid-level flow vector as movement, including
flows at drops, rather than estimating direction from corner heights. Rotation
uses the original MathHelper sine lookup. The animation's 20 Hz cellular update
and downward row scrolling remain intact; stochastic seeds are local.

`TraceVanillaWater.java` executes original RenderBlocks with independently
supplied neighbours and metadata, producing `data/vanilla-water-scenes.json`.
The ten scenes cover an isolated source, flat water and eight flow directions.
Tests compare face positions, UV scale/orientation and texture choice against
that output. A GPU comparison uses an asymmetric coordinate-colour sprite and
checks wrapped sampling against the native repeated 2x2 atlas area: zero differing
pixels. These checks do not establish full water-colour, fog or fluid-simulation
parity.

```powershell
cargo test --locked -p oxide-client water_uvs_match_java
cargo test --locked -p oxide-client flowing_water_sampling_matches_java -- --ignored --nocapture --test-threads=1
```

The per-view water sort uses packed distance and triangle-order keys. Equal
distances keep the original order, and the sorted GPU index data and resident
vertex buffer use the same format. [Release benchmark](PERFORMANCE.md#november-2026-release-audit).
The keys are sorted by a stable radix sort on their distance bits, which gives
the same order as sorting the whole keys. [Benchmark profile](PERFORMANCE.md#standard-benchmark-profile--24-november-2026).

In Fancy mode, the depth prepass samples texture alpha with the same atlas
coordinates as the color pass. Transparent texels let surfaces behind them
pass depth testing. The depth shaders skip lighting and fog.
[GPU measurements](PERFORMANCE.md#fancy-water-and-glass-depth-prepass).

Compile `scripts/TraceVanillaWater.java` alongside `BakeVanillaBlockModels.java`;
pass the original client JAR, reference libraries, Tiny mappings and output JSON
as its four arguments, following the [RetroMCP setup](RETROMCP_REFERENCE.md).
