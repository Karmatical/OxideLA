# Debug shader controls

Debug builds expose **Video Settings → Shaders...** automatically. The shader-pack
controls, loader, render graph and environment-driven final-artifact experiment
compile only in debug builds. Release builds use Oxide's built-in rendering
pipelines. Selections last for the current session.

Build the separate converter once from the sibling Prism checkout:

```sh
cd path/to/Prism
cargo build --locked -p prism-cli
```

Then run a normal **debug** client build (no feature flag needed):

```sh
cd path/to/Oxide
cargo run --locked -p oxide-client -- --graphics-backend vulkan
```

The menu scans `settings::root()/shaderpacks` (normally
`~/.local/share/oxide-client/shaderpacks`), including ZIPs, WGSL final-v1 artifacts
and explicit debug pipeline JSON bundles. Select a file to load it. **Reload**
rebuilds the active selection; **Refresh** rescans the folder; **Off** restores
normal rendering and cancels any pending selection so it cannot install later. Paging supports more than three entries. Done/Escape return to
Video Settings from both title-screen and in-game options. ZIP conversion runs on
a worker so the client remains responsive. `OXIDE_PRISM_CLI` can override the
converter executable when Prism is not in the sibling checkout.

ZIP previews follow the active Beta dimension. The loader selects `world0` or
`world-1` when present and uses the root directory otherwise. The native renderer
draws while the new dimension's preview is unavailable. Completed conversions
are installed only when their dimension matches the current world.

To select a profile or override an option, put a JSON file next to the ZIP with
the same name plus `.options`. For example, `example.zip.options` could contain
`{"profile":"HIGH","options":{"SSAO":false}}`. Both fields are optional.
**Reload** reads the file again. Explicit options take precedence over the
profile. The pack's declared options and menus determine valid values.

## What runs

Prism's `pack-preview PACK.zip OUTPUT_DIRECTORY` considers standard programs in
the selected dimension in order. The CLI accepts `--dimension`, `--profile`, and
repeated `--option NAME=VALUE` flags. It exports image passes that meet the supported
ABI: canonical fullscreen vertex work, one floating color output, one available
scene texture, viewport uniforms, supported math/GLSL, and no compute/storage or
custom blending requirement. Passes execute in numeric order with explicit input
routing. Geometry, shadows, MRT, custom world uniforms and unavailable texture
requirements have per-program rejection reasons; disabled pack programs remain
explicitly disabled. Diagnostics include the selected source files. Mipmaps use
the sampled buffer's active directive when present. A runnable final output is
required before installing a ZIP.

SEUS V11 can run as a **tone-mapping preview** in the Overworld and Nether.
Prism extracts the self-contained color curve from the selected `final.fsh`
after applying pack options. It feeds that curve Oxide's native image converted
to an approximate linear input at fixed exposure. The preview uses Oxide's
fullscreen vertex shader and reports **Tone mapping only** in the menu. The opt-in terrain pipeline below runs the pack’s shadow, lighting, and final passes.

The native graph executes only passes feeding the last output on the existing
wgpu device. Disconnected branches remain in the inventory but are not compiled,
allocated or drawn. It allocates mip levels only on inputs needing them, caches
mipmap bindings at installation/resize, and shares graph inputs without private
per-pass scene textures. The final pass draws directly to the target. HUD/menu/
crosshair draw after the graph. A candidate replaces the current graph only after
all contributing stages and bindings validate.
Read/conversion/compiler/GPU failures preserve the old graph. Off returns to the
normal renderer. Resource-budget failure during resize disables the preview and
returns to normal rendering. No file watcher is added.

This is a **partial LDR native-scene preview**, not full shaderpack rendering.
`colortex0` and `colortex1` initially use the ordinary renderer's image. A blocked
producer invalidates its output routing; only these explicitly declared native
preview aliases may fall back to that image. Other missing resources are rejected.
No transforms, weather, lighting, geometry, depth, shadow, storage or history data
are invented. The preview forces output alpha opaque and uses non-sRGB RGBA8/BGRA8
attachments. It cannot reproduce a complete HDR lighting/material pipeline.

For local Solas V3.9 at Beta version macros, only **final** contributes to the
screen. Composite13's disconnected bloom branch is skipped; the passes combining
it with the scene are blocked. With `MC_VERSION=10703`, Solas gates sharpening behind `MC_VERSION >= 11200`;
with chromatic aberration off, final simply copies the native scene. The local
320x200 capture changed **0/64000 pixels**. Selecting Solas therefore does **not**
enable its lighting, shadows or bloom. The menu labels the
selection **Preview** and reports **Final filter only; pack lighting/shadows
unavailable** before diagnostic counts. This is a missing full-pack renderer
contract, not a shader toggle or a failed fullscreen draw. Noble v1.9.9 remains
blocked by its fullscreen vertex/uniform and compute/storage requirements. A
failed choice keeps the previous renderer. The notice counts visible passes,
unused skipped branches, disabled programs and blocked programs. Full program diagnostics are retained under
`shaderpacks/.prism-debug/inventory-PID-JOB.json` for successful exports; failures are retained as `failure-PID-JOB.log` and also
print their complete diagnostic to stderr. Temporary converted sources are removed
after loading. No pack assets or converted pack code are checked in.

## SEUS V11 gameplay terrain

With a locally supplied SEUS V11 ZIP, put this in `SEUS-v11.0.zip.options` next
to the archive, then select or **Reload** the ZIP in the shader menu.

```json
{
  "terrain_pipeline": true
}
```

Profiles and overrides can go in the same file. For example,
`"options":{"shadowMapResolution":1024}` uses the pack's 1024 resolution
option. Removing `terrain_pipeline` or setting it to `false` selects the image
preview on the next reload. **Off** restores the native renderer immediately.

The loader links the selected dimension's `shadow`, `gbuffers_terrain`,
`gbuffers_water`, `composite` through `composite3`, and `final`. It skips optional composites
disabled by the profile. Oxide submits its streamed chunk geometry for the
geometry and shadow passes and binds the local Beta atlas, separate block and sky light,
and live camera, sky, fluid, and weather inputs. The terrain pass uses the
pack's G-buffer routing, and each composite reads the previous attachment
versions. Shadow depth supplies comparison and raw views, and both shadow
color maps contribute to the pack. With compatible terrain attachment routing,
Oxide submits native entity meshes to the opaque geometry buffers before
the water pass. This gives the pack their scene depth, skin color, normal,
and light inputs for water fog and refraction. After the pack's final pass,
Oxide restores opaque depth for the native block-breaking overlay as needed.
The first-person arm and held item draw before the HUD.

This terrain mode covers opaque and cutout chunks plus Oxide's water and ice
batch. The renderer copies opaque camera and shadow depth before submitting
translucent geometry. SEUS V11's shadow shader excludes water and ice from
casting. Entity shadow casting, particles, weather geometry, and pack lighting
of the first-person view model remain open. The final shader samples the packed bloom
tiles with bilinear filtering at their base level. The ray pass retains the
pack's lighting-buffer mipmap settings.
Generated noise, flat normals, and matte specular textures supply missing resources. RGB16 pack
attachments use renderable RGBA16Float. Shadow resolution, distance, sun-path
rotation, and sampler settings follow the supported pack directives. Oxide
keeps the last valid eye-light sample during chunk streaming and uses open-sky
light for the initial Overworld exposure until a sample arrives. Eye brightness
and wetness follow the pack's half-life declarations.
[Iris uniform reference](https://github.com/IrisShaders/docs/blob/main/src/content/docs/current/Reference/Uniforms/overview.mdx)
[Iris half-life units](https://github.com/IrisShaders/Iris/blob/26.1/common/src/main/java/net/irisshaders/iris/uniforms/transforms/SmoothedFloat.java)

Installation validates the new pipelines and attachments before replacing the
active selection. Oxide uses the native renderer during a dimension switch,
in anaglyph mode, and if rebuilding after resize or atlas replacement fails.
The terrain attachment allocation is capped at 512 MiB per pipeline.

Run the Vulkan gameplay fixture with a local archive.

```sh
OXIDE_TEST_SEUS_ZIP="/path/to/SEUS-v11.0.zip" cargo test --locked -p oxide-client \
  seus_terrain_renders_chunks -- --ignored --nocapture
```

The fixture loads through the ZIP path, draws a stone platform and pillar
from a streamed chunk, and compares the pack's sunlight attachment and final
image with terrain shadow casting disabled. It also checks the lighting at
another sun angle, at night, and after an odd-size resize. It compares the two
camera depths with water present and checks the two shadow depths with a
shadow-eligible material in the translucent batch. Captures are written to
`.local/prism-gameplay/`.

## Explicit preview bundle

A JSON file in shaderpacks may declare up to 32 passes. Files must stay inside the
bundle directory. Each WGSL file uses the existing `// prism-final-v1` ABI: fragment
entry `main`, vec2 UV at location 0, RGBA output, group 0 bindings scene texture,
filtering sampler and 16-byte viewport. Every pass explicitly chooses the original
scene or an earlier pass output. The last pass presents to the screen.

```json
{
  "abi": "prism-debug-chain-v1",
  "passes": [
    {"name": "effect", "file": "effect.wgsl", "input": "scene"},
    {"name": "final", "file": "final.wgsl", "input": "effect", "mipmaps": true}
  ]
}
```

These are testing artifacts, not automatic compatibility adapters for arbitrary
pack passes. The graph has a 512 MiB estimated resource budget. There are no 3D
textures, integer/HDR targets, SSBOs, image writes or temporal history in this ABI.

## Validation

Targeted Vulkan tests cover actual execution of two ordered shader effects,
intermediate input routing, generated mipmaps, failed replacement preservation,
odd-size resize and normal-renderer restoration. A local-pack GPU test loads and
runs the selected pack preview using the same loader as the UI and reports pixel changes.
Set `OXIDE_TEST_SHADERPACK_DIMENSION=-1` for the Nether variant. GUI tests cover
the debug-only button, navigation and non-overlapping controls. Release and
release-test compilation check the excluded code paths. Screenshots are in ignored
`.local/screenshots/prism/`, with before-and-after captures named after the pack and dimension.

```sh
OXIDE_TEST_SHADERPACK="$HOME/.local/share/oxide-client/shaderpacks/SEUS-v11.0.zip" cargo test --locked -p oxide-client renderer::prism_tests::debug_shader -- --ignored --nocapture --test-threads=1
cargo test --locked -p oxide-client gui::tests
cargo check --locked --release --tests -p oxide-client
```

Complete compatibility work remains in [SHADERPACK_COMPATIBILITY.md](SHADERPACK_COMPATIBILITY.md)
and Prism's `docs/SOLAS_NOBLE_PLAN.md`.


Check results for the debug UI increment: CPU workspace **437 passed, 88 ignored**;
GUI suite **30 passed**; targeted Vulkan graph/local-Solas tests **2 passed**.
Release and release-test compilation passed. The existing Vulkan renderer suite
returned **58 passed, 2 failed**, the same entity capture/nameplate depth failures
recorded before this increment. Repository-wide format/strict Clippy remain blocked
by existing formatting/lint debt; new debug module code has no reported strict
Clippy diagnostics. Prism's converter tests and targeted strict Clippy pass.
Logs are under ignored `.local/debug-shaders-*.log` and Prism
`.local/debug-preview-*.log`. No full-pack reference comparison is claimed.


## Conventional-pipeline prerequisite increment — 2026-11-20

Prism resolves active DRAWBUFFERS/RENDERTARGETS comments under the shader macro
conditions, retaining include path/line provenance. Blocked producers invalidate
those exact targets; unknown routing discards non-native intermediate aliases.
Scalar read-only sampler2D helpers, prototypes and forwarding now lower through
the importer and preview converter. Unsupported sampler shapes still reject.
Final-pass explicit LOD sampling now requests mipmaps just like intermediate
passes. These changes do not enable full pack rendering or visible Solas bloom.

Oxide validates device texture limits as well as the resource budget before
replacing images on resize. The GPU graph test checks that a rejected resize
preserves pixels/bindings. A new synthetic ZIP test exercises converter output
with nested sampler helpers and conditional RENDERTARGETS, checks that two inverse
passes preserve the native pixels, then repeats the equality check after an
odd-size resize. This is synthetic graph evidence, not an Iris/OptiFine comparison.
Solas remains composite13 offscreen plus native-scene final; Noble remains blocked.

Preview inventories now distinguish executed offscreen branches from passes that
contribute to final. The menu includes this offscreen count alongside disabled and
blocked counts. Solas composite13 executes offscreen and does not provide visible bloom.


Validation for these prerequisites: Prism workspace/all-target tests passed
(53 passed, 4 ignored), workspace format and strict all-feature Clippy passed;
the final importer/CLI subset also passed after diagnostic changes. Oxide CPU
workspace checks passed 437 tests; three targeted Vulkan shader tests passed,
including the synthetic importer-to-GPU case and local Solas execution. Release
and release-test compilation passed. The broad Vulkan renderer suite returned
58 passed and the same two documented failures:
`entity_lighting_captures` and
`nameplates_keep_depth_against_clouds`. Oxide repository formatting and strict
Clippy still fail on existing debt; the changed debug modules have no reported
strict Clippy diagnostics. Logs are in each workspace's ignored `.local/compat-*`.

Offline inventory evidence: Solas HIGH has 142 preprocessed-only stages,
three disabled stages and 65 resolved fragment routes; Noble MEDIUM with the
explicit inspection-only IS_IRIS macro has 346 preprocessed-only stages and
166 resolved fragment routes. These are source inspection results. No full-pack
compile/link/execution or Iris/OptiFine visual comparison is claimed.


## Debug performance correction — 2026-11-21

The current graph behavior above supersedes the earlier offscreen-execution
measurements below the Validation section. Inventory does not imply execution.
Debug builds now optimize the client at level 1 and dependencies at level 3 while
retaining symbols/assertions and this menu. See [performance](PERFORMANCE.md).
Full Solas rendering remains an open compatibility task.

This correction passed all three debug shader GPU tests (graph pruning/routing,
imported sampler helpers and the local Solas preview). The local Solas inventory
reported 1 visible final, 1 unused branch skipped, 1 disabled and 23 blocked
programs. Its native and filtered captures were pixel-identical at 320x200.


## SEUS V11 Vulkan fixtures

The headless tests use explicit `pack-import` artifacts. The default linked
program fixture reads a directory with 32 per-program exports. The terrain
fixture uses the root `shadow` export with `clip_space` set to
`opengl_offscreen` and `alpha_cutoff` set to `0.1`. Its root `composite1`
export also uses `opengl_offscreen`, reads `depthtex1` and `shadowtex1` as
`r32float`, and writes sunlight visibility in an `rgba8unorm` fourth output.
The local manifests and converted files are in Prism's ignored `.local`
directories.

```sh
prism_workspace="$(realpath ../Prism)"
export OXIDE_TEST_PRISM_IMPORTS="$prism_workspace/.local/prism-todo-live/seus-final-default"
export OXIDE_TEST_SEUS_SHADOW="$prism_workspace/.local/prism-seus-lighting/vulkan/root-shadow"
export OXIDE_TEST_SEUS_COMPOSITE="$prism_workspace/.local/prism-seus-lighting/vulkan/root-composite1"
cargo test --locked -p oxide-client renderer::prism_gpu_tests -- --ignored --nocapture --test-threads=1
```

The interactive Shaders menu continues to offer the tone-mapping preview.
