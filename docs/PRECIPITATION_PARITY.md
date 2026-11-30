# Precipitation verification

RetroMCP Beta 1.7.3 `EntityRenderer.renderRainSnow`, `World.findTopSolidBlock`
and `BiomeGenBase.getBiome` are the calculation references. Snow now uses
Java Random's Gaussian pair (including its cached second result), seed
arithmetic with signed integer overflow, 512-tick vertical scroll, separate
horizontal/vertical drift, 0.3 radial opacity coefficient, and light sampled
at max(surface, viewer height). Rain uses the original 32-tick seeded scroll,
0.5 opacity coefficient, and sky-level brightness adjustment. Empty-column
surface queries skip layer zero as Java does. Weather texture coordinates
repeat in both axes, alpha test is strictly greater than 0.01, and fog uses
eye-space depth.

Normal server weather now draws snow in tundra/taiga and rain in eligible warm
biomes. Seasonal snowfall and its debug override have been removed. The multiplayer rain
packets still set strength immediately, matching `NetClientHandler`'s explicit
`func_27158_h(1/0)` calls rather than applying the singleplayer weather ramp.

`scripts/TraceVanillaWeather.java` contains the motion expressions transcribed
from RetroMCP and executes them with Java's standard Random. Its 90 reference
samples in `data/vanilla-weather-motion.csv` cover both types, negative column
coordinates, tick wrap boundaries, fractional ticks, and long-running drift.
Rust checks these within 0.000002. This is a source/formula oracle, not an
instrumented rendering of the original client JAR. The existing tests also check
roof occlusion, dimensions, animation, biome decisions and biome-based precipitation.
GPU checks capture rain, snow and the toggle menu. Full pixel-for-pixel parity
against a synchronized original-client scene has not been established.
