# Developer-only Prism final-pass experiment

Debug builds include the final-v1 artifact runtime automatically and provide
[Shaders controls and a multi-pass preview graph](DEBUG_SHADERS.md).
The environment override is debug-only. Selections last for the current session.
Prism remains a separate workspace.
The older single-final results below are historical evidence for that ABI;
current debug ZIP previews can execute additional eligible fullscreen passes.

Prism and Oxide now resolve wgpu, Naga and shared GPU subcrates to 30.0.1. Use Prism's
`pack-report` to diagnose unsupported shaderpack requirements and `pack-final` to
export a bounded final fragment. This is a single image filter over Oxide's already
rendered scene, not pack terrain/shadow/composite/temporal support.

From the Prism checkout (outputs must stay in ignored local storage):

```sh
cargo run --locked -p prism-cli -- pack-final "$HOME/.local/share/oxide-client/shaderpacks/Solas Shader V3.9_OPTIFINE.zip" final.fsh .local/solas-final.wgsl --define MC_VERSION=12000
```

From this checkout, using that output's absolute path:

```sh
OXIDE_PRISM_FINAL=/absolute/path/to/Prism/.local/solas-final.wgsl cargo run --locked -p oxide-client -- --graphics-backend vulkan --preview-colors --mute --radius 0 --width 320 --height 200 --snapshot .local/screenshots/prism/client-final.png
PRISM_TEST_FINAL=/absolute/path/to/Prism/.local/solas-final.wgsl cargo test --locked -p oxide-client renderer::prism_tests -- --ignored --nocapture --test-threads=1
```

The environment is read at renderer creation, including interactive windows and
headless snapshots. Restart to load edits; file watching is not implemented.
Initial read/validation errors log a diagnostic and keep ordinary rendering.
Pipeline installation validates a candidate before replacing the current pass.
Attachment views/bindings and viewport values follow resize. The final filter
runs after world/hand/environment overlays and stereo composition, before HUD and
crosshair. It accepts non-sRGB RGBA8/BGRA8 LDR targets only; unsupported targets
retain normal rendering. Do not expose this path in settings yet.

Artifact ABI v1: marker `// prism-final-v1`, fragment entry `main`, location 0 vec2
UV and RGBA output, group 0 bindings 0 = scene texture, 1 = filtering sampler,
2 = one std140 vec4 viewport `(width,height,aspect,0)`. Only isolated final fragments
with one scene image and supported viewport uniforms can be exported today.

## Results

On Linux/NVIDIA RTX 3050 Vulkan, the real terrain renderer executed Solas 3.9's
converted root final/sharpening shader. In a 320x200 preview it changed 1900 pixels;
baseline and processed captures are in ignored `.local/screenshots/prism/`.
The explicit `MC_VERSION=12000` test define activates sharpening; it is not Oxide's
Minecraft version. Pack settings were otherwise unchanged. The pack's earlier
lighting/shadow/tone-mapping passes were not run, so this does not establish full
Solas compatibility.

Prism's local reports compiled the root/End finals, rejected Solas Nether's separate
`shadowtex0`, and reported unsupported `sunVector` in Noble 1.9.9 and `hideGUI` in
Nostalgia 5.1. These are first blockers, not complete compatibility analyses. No
pack files or converted pack source are checked in. Synthetic GPU coverage checks
exact passthrough/orientation, a real image effect, resize, failed installation and
HUD isolation. Windows/DX12 testing belongs to another developer.

## Check results for this slice

The normal workspace suite passed: **436 passed, 84 ignored**. Both explicit
experimental GPU tests passed. The existing ignored renderer GPU suite completed
with **58 passed, 2 failed**: `entity_lighting_captures`
(camera movement shifts an uploaded entity mesh) and
`nameplates_keep_depth_against_clouds`. Both failures were independently reproduced
on an unmodified snapshot of HEAD `b64e1de` with the same Vulkan device and reference
assets. Their fixes are outside this shader experiment.

Repository-wide `cargo fmt --check` and strict Clippy remain blocked by existing
formatting/lint debt. Unmodified HEAD also fails those checks; no unrelated files
were reformatted or lint allowances added. New Prism crates pass their own strict
checks. Detailed logs, the baseline comparison snapshot, and screenshots remain
under ignored `.local/`.


The standalone Prism foundation now provides conditional includes, typed host uniform
packing, explicit terrain/composite multi-pass manifest import, portable pipeline
contracts, transactional GPU bundle reload, disk caching, background compilation
and a standalone deferred heightfield renderer. These do not change Oxide's
experimental final-v1 ABI or enable native multi-pass execution. The native terrain/
world/resource integration gate remains open; the later debug controls are described in DEBUG_SHADERS.md.

The conditional-loader Solas artifact was exported again and rerun through
`experimental_prism_local_pack` on Vulkan: one test passed, 1,900/64,000 pixels
changed, with the same deterministic terrain baseline. Inactive includes are
excluded from its dependency set (five active dependencies). Noble and Nostalgia
still report unsupported uniforms in the restricted final-v1 converter; the explicit
manifest API requires a deliberate full host/pass port.
