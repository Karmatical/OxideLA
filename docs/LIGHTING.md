# Lighting and colour parity

Implemented on 4 November 2026 against the SHA-1 checked Beta 1.7.3 client in
the [isolated RetroMCP workspace](RETROMCP_REFERENCE.md). The supplied screenshots
guided the investigation; they are different frames, not a pixel reference pair.

## Controls

Open **Options → Video Settings → Smooth Lighting** from the title or pause menu.
ON uses Beta's four-sample corner brightness and diagonal occlusion rules. OFF
uses one brightness value per face. Changes remesh loaded chunks through the
bounded worker queue; stale results cannot replace the selected mode. Done and
Escape return through Video Settings, Options, and the originating menu.

The setting defaults to ON and is saved as `ao:true` or `ao:false` in Oxide's
ignored `.local/options.txt`. Java's installation and options remain read only.
Other settings remain visibly disabled until implemented. The command-line
option `--smooth-lighting true|false` overrides the saved choice for one run.
`--time 6000` / `--time 18000` select noon / midnight for diagnostic previews;
multiplayer uses the server's time packets.

## Runtime changes

- Received chunk sky/block light now drives terrain brightness. The original
  nonlinear 16-level curves use 0.05 minimum brightness in the Overworld and 0.10
  in the Nether. Slabs, farmland and stairs sample neighboring light correctly.
- Directional face factors are 1.0 above, 0.5 below, 0.8 north/south and 0.6
  east/west. Smooth lighting averages brightness rather than light levels and
  uses the original material flag to choose diagonal samples. Cube triangle
  diagonals follow the original Tessellator.
- Day/night subtraction uses the original celestial angle and sine-table lookup.
  Protocol 14 time and rain notifications are retained. Chunk packet light arrays
  remain authoritative; confirmed block changes relight sky exposure and emissive
  sources through loaded neighbors. Snapshots and invalidation include all nine
  chunks in the horizontal neighborhood, including diagonal AO dependencies.
- Java's 48-bit random generator and climate simplex octaves recover temperature
  and humidity from the login seed. Grass, oak leaves, pine/birch leaves and
  tall-grass coordinate perturbations use Beta's tint rules. Resources honor
  `misc/grasscolor.png` and `misc/foliagecolor.png` with existing pack/mod
  precedence. Snow-covered grass sides use an untinted snow texture.
- Textures and framebuffers use UNORM values. Beta multiplies encoded RGB
  directly; sRGB decoding/encoding had lightened shadows and diluted vegetation
  tint. Vertex colours are quantized before interpolation like the Tessellator.
  Grass side overlays share the computed biome tint; dirt stays untinted. No
  global saturation filter is applied.
- Sky colour uses Beta's climate/HSB calculation and approaches fog at the
  horizon. World light also affects the held hand and entity meshes.

Living models now use one world-brightness sample and flat RenderHelper lighting
per face. Their camera-relative geometry and reversed depth prevent distant
model layers from clipping. See [entity rendering](ENTITY_RENDERING.md) for
the original-code comparisons, animation corrections and GPU evidence.

## Verification

`scripts/TraceVanillaLighting.java` checks the original client hash before
reflectively executing its bytecode without a GL context. It writes numeric
facts only; game sources, binaries and assets stay outside the distributed tree.

| Trace | Records | Rust comparison |
| --- | ---: | --- |
| `vanilla-light-properties.csv` | 256 | Runtime opacity, emission, AO sampling flag |
| `vanilla-brightness.csv` | 32 | Both dimension brightness curves within 1e-7 |
| `vanilla-climate.csv` | 25 | Temperature/humidity within 1e-12; sky RGB exact |
| `vanilla-daylight.csv` | 1,056 | Celestial angle within 1e-7; sky subtraction exact |
| `vanilla-face-lighting.csv` | 288 | Flat/smooth face colours within one byte level |

The face trace covers six orientations, asymmetric light and solid/transparent
diagonal blockers. Other fixtures cover torch removal, overlapping sources
across chunk borders, roof opening/closing, menu navigation and saved options.
A GPU test checks legacy RGB multiplication against known pixels. Streamed and
full-world meshes still produce identical images.

Validation passed 77 regular tests and 10 GPU tests on the Radeon RX 6900 XT
using Vulkan, plus clippy with warnings denied. Live UI checks opened the settings
screens, switched ON/OFF, checked the saved option, and restored ON.

```powershell
$jdk = '.local/retromcp/tools/jdk8/jdk8u504-b01/bin'
& "$jdk/javac.exe" -d .local/retromcp/trace scripts/TraceVanillaLighting.java
& "$jdk/java.exe" -cp .local/retromcp/trace TraceVanillaLighting `
    .local/retromcp/b1.7.3/jars/minecraft.jar `
    .local/retromcp/b1.7.3/libraries data
cargo test --locked -p oxide-client lighting::tests
cargo test --locked -p oxide-client renderer::tests -- --ignored --nocapture --test-threads=1 --skip dense_world_walking_service_timing
```

Captures are in `.local/screenshots/lighting/`: flat/smooth day and night plus
Options and both Video Settings labels. They use local Vanilla 173 assets and a
deterministic fixture, not a captured Java world.

## Remaining limits

Native queued light updates use bounded column scratch storage. Terrain
vertices store light before sky darkening, and the terrain shader applies the
current darkening. Day/night and weather changes remesh only chunks with sign
models, whose light is still baked on the CPU.
[GPU sky darkening](PERFORMANCE.md#sky-darkening-without-remeshing).

These checks verify the listed calculations, not complete game-wide 1:1 rendering.
Special block renderers and lighting exceptions, exact entity/hand sampling and
particles need broader original-client comparisons. Sky objects, sunrise/sunset
geometry and complete weather rendering remain incomplete. Cave fog adaptation,
lava fog and thunder's darkening are in (see SKY_PARITY.md). Vegetation parity requires
matching seeds and colour-map assets. Relighting has focused fixtures rather
than an exhaustive Java volume comparison.
