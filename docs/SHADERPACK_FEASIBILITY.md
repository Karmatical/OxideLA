# Solas and Nostalgia compatibility assessment

This is a plan, not implemented shaderpack support. The shaderpack implementation
was deferred at the user's request. The inspection used the supplied archives in
`~/.local/share/oxide-client/shaderpacks`, read in place; no pack code or assets
were copied into the repository. Counts below include alternate dimensions and
optional integrations, not programs that all execute in one frame.

## What the supplied packs require

| Requirement | Solas Shader V3.9_OPTIFINE.zip | Nostalgia_v5.1_IRIS.zip |
| --- | --- | --- |
| Stage files | 80 vertex, 80 fragment, 3 compute | 150 vertex, 162 fragment |
| Declared GLSL | 130; compute uses 430 compatibility | 400, 400 compatibility, 430 compatibility |
| Scene buffers referenced | colortex0–7; depthtex0–2 | colortex0–15; depthtex0–2 |
| Shadows | shadowtex0/1 and shadowcolor0/1 | shadowtex0/1 and shadowcolor0/1 |
| Main passes | gbuffers, shadow, shadowcomp compute, deferred, composite, final | prepare, gbuffers, shadow/shadowcomp, deferred, composite, final |
| Extra complexity | Optional custom 3D integer/float images, shadow voxelization and flood-fill compute | Many conditional filtering/lighting passes, persistent frame history and fixed-size auxiliary buffers |
| Property logic | Profiles, shader options, conditional programs, custom uniform expressions | Profiles, shader options, conditional programs, custom expressions and per-target blend overrides |

Beta needs the Overworld and Nether variants; End wrappers contribute to these
archive counts but do not need to execute in a Beta world.

Both use compatibility attributes such as `gl_Vertex`, `gl_Normal`, `gl_Color`,
`gl_MultiTexCoord0/1`, `gl_NormalMatrix`, `mc_Entity`, `mc_midTexCoord`,
`at_tangent` and `at_midBlock`. These must carry useful data, not just be declared.
The archives' material rules refer to modern block names/states; Beta block IDs
need an explicit mapping. Modern biomes/items/effects that Beta lacks need stable
fallback semantics.

Solas includes Distant Horizons and Colorwheel programs. Those integrations are
not prerequisites for rendering Oxide's ordinary world and can remain disabled.
Solas declares `CUSTOM_IMAGES` optional; a first supported profile could disable
voxel features. Its LOW profile disables LPV fog and several expensive effects,
but the remaining rendering interface still has to work.

Nostalgia Low disables screen-space path tracing, SVGF filtering and volumetric
features. It still requires the pack's other passes, resources and temporal
state; choosing Low does not turn it into a single fragment shader.

## Oxide's current starting point

Oxide uses wgpu 30.0.1 with native Vulkan, DX12 and Metal backends. It currently
enables WGSL input. wgpu also offers optional GLSL and SPIR-V shader sources,
so retaining wgpu does not require hand-translating every shader to WGSL.
[wgpu ShaderSource documentation](https://docs.rs/wgpu/30.0.1/wgpu/enum.ShaderSource.html)

Oxide's mesh vertex currently contains position, tile-local UV, tint, combined
shade, material mode, tile index and a low position component. It does not retain
all shaderpack inputs, including separate sky/block light, normal/tangent,
material identity and mid-block/texture coordinates. Its ordinary world pass
writes one color attachment and uses reversed depth. Its entity shadow feature
is a textured projected shadow, not the light-space scene maps these packs need.

## Work required for actual pack execution

1. **Pack discovery and lifecycle.** Add ZIP/directory discovery under Oxide's
   shaderpacks folder, the Video Settings button, persistent selection, Off,
   profiles/options, reload, diagnostics and rollback to the last working renderer
   after a compilation or allocation failure. Resolve root and dimension-specific
   programs and fallbacks without executing optional mod integrations.

2. **Preprocessing and configuration.** Resolve pack-root and relative includes,
   macros, stage/dimension/version definitions and conditionals with useful source
   locations. Parse Java-style property continuations, profiles, screen trees,
   option value lists, shader constants and draw-buffer directives. Implement the
   custom uniform expression language, including smoothing/history, rather than
   evaluating arbitrary code. Select a deliberate Beta compatibility policy for
   version macros and resource naming.

3. **GLSL compilation and interface rewriting.** Replace compatibility built-ins,
   implicit attributes, old texture calls, fragment outputs and OpenGL uniforms
   with explicit input/output locations and resource bindings. Normalize GLSL
   syntax/versions and link stage interfaces. Use a proper parser/rewriter rather
   than text substitutions for arbitrary packs. Compile through Naga GLSL or
   glslang/shaderc to SPIR-V, validate and reflect the result, then test ingestion
   by wgpu on each backend. Merely changing `#version` is insufficient.
   [glslang](https://github.com/KhronosGroup/glslang) is a GLSL front end and SPIR-V
   generator; it does not supply Minecraft's rendering interface.

4. **Mesh and material inputs.** Extend meshing and model uploads with normals,
   tangents, separate lighting/AO, block/entity material IDs and midpoint data.
   Translate tile-local UVs into the atlas coordinates expected by the packs;
   preserve the atlas bounds needed for parallax and normal sampling. Map Beta
   blocks and metadata into each pack's `block.properties` classes and provide
   entity/item mappings. Supply normal/specular defaults for ordinary packs and
   explicit PBR texture bindings for packs that provide those maps. Avoid baking
   vanilla directional lighting twice into pack lighting.

5. **A configurable sequence of render passes.** Implement shadow, prepare,
   material-specific gbuffers, deferred, composite and final execution in the
   required order with conditional passes and documented fallbacks. Split terrain,
   entities, particles, weather, translucent water and hands into the categories
   the pack expects. Apply per-program alpha/blend/depth/cull state. Keep the HUD
   outside the world postprocessing sequence.
   [Iris gbuffers reference](https://shaders.properties/current/reference/programs/gbuffers/)

6. **Color/depth targets and history.** Allocate the requested float/integer/normalized
   formats, fixed or scaled sizes, mipmaps, clear values and persistent targets.
   Implement read/write buffer pairs and swaps, rather than sampling a texture
   that is also the current render attachment. Keep logical colortex indices
   separate from attachment slots: Nostalgia references 16 logical buffers, which
   does not mean a single pass writes 16 simultaneous attachments. Capture the
   separate depth states expected before/after translucent geometry and hands.
   Reset temporal history on resize, teleport, dimension/pack changes and device
   loss. [Iris rendering state](https://shaders.properties/current/reference/shadersproperties/rendering/)

7. **Light-space shadows.** Render actual scene geometry into the pack's shadow
   depth/color maps with its projection, resolution, range, filtering and culling.
   Implement translucent colored shadow behavior, material inputs and shadow
   program variants. Match OpenGL clip-space/depth conventions at the shaderpack
   boundary despite Oxide's reversed-depth implementation.

8. **Uniforms, time and environment.** Provide current/previous camera and projection
   matrices, shadow matrices, camera positions, screen sizes, frame timing,
   world time, sun/moon/light directions, weather/wetness, eye brightness, fog,
   held-item light and dimension/biome state. Maintain their units and coordinate
   spaces. Define sensible values for unsupported Beta concepts. History must
   agree with the frame history buffers to avoid temporal ghosting and flicker.

9. **Pack resources and Solas compute.** Load noise/custom textures, including
   non-PNG data where actually consumed, sampler modes and auxiliary images.
   For full Solas voxel lighting, support its 3D voxel/flood-fill images, geometry
   image writes, compute dispatch dimensions and synchronization between shadow
   drawing, compute and sampling. Query adapter format/features and memory
   requirements; unsupported storage formats may need a validated representation
   change. This can be deferred only by explicitly disabling the affected feature.
   [Iris custom image interface](https://shaders.properties/current/reference/buffers/custom_images/)

10. **Acceptance and performance.** Start with a tiny known test pack; capture every
    intermediate attachment and compare against the same pack/profile on Iris or
    OptiFine. Then test Solas Low and Nostalgia Low in daylight/night, rain, water,
    caves, Nether, translucent objects, animated entities, hand/inventory and
    resizing/teleports. Add advanced features individually. Measure GPU pass time,
    VRAM and compile/reload time on Vulkan and DX12 before claiming cross-platform
    support. Metal needs separate validation of the translated programs/features.

## Alternatives and their tradeoffs

| Approach | What becomes easier | Work that remains / limitation |
| --- | --- | --- |
| Keep wgpu; add a GLSL compatibility layer | Reuses current native backends, surface, resource management and renderer | Needs every relevant Minecraft interface and pass above; compiler acceptance must be proved with the actual packs |
| Add an optional OpenGL shaderpack renderer | Desktop compatibility GLSL, combined samplers and OpenGL state fit the packs more directly | A second world renderer, context/presentation path, shaderpack interface and tests; shared game/mesh data can be reused. Does not automatically reproduce Iris. Full support on macOS is a separate constraint |
| Support only these two packs at selected Low profiles | Smaller tested program/configuration surface, deferred advanced features | Still requires real shadows, scene/depth targets, uniforms/materials and passes; each pack update can break assumptions |
| Adapt authorized pack copies specifically for Oxide | Can simplify unsupported effects and use a smaller explicit interface | Fork maintenance and pack license/author permission for redistribution; incompatible with a promise to run arbitrary unmodified ZIPs |
| Add native WGSL visual effects | Fastest route to attractive lighting: shadows, bloom, tone mapping, ambient occlusion, water reflections in stages | Produces Oxide's effects, not Solas/Nostalgia compatibility or their exact appearance |
| A small GLSL fullscreen postprocessing interface | Small first shader-loader milestone; useful for color grading and simple effects | Cannot run these packs' final shaders in isolation: those consume buffers generated by earlier passes |

The OpenGL alternative reduces language/graphics-state translation work, but
replaces much of the renderer implementation work. Copying Iris directly into a
Rust client is not a drop-in option: its host integration is Minecraft/Java
specific, and reuse also requires reviewing its license and dependencies.
Enabling wgpu's GLES backend alone would still leave the same shaderpack interface
and shader translation work. Apple's OpenGL is deprecated and limited to 4.1,
which cannot directly run Solas's GLSL 4.30 compute path; native macOS compatibility
therefore favors translation to Metal or an explicitly reduced feature set.
[Apple's native API overview](https://developer.apple.com/videos/play/wwdc2020/10631/)

Switching to raw Vulkan similarly removes some abstraction limits but does not
supply the missing shaderpack interface.

## Suggested implementation order

If the goal is **the supplied unmodified packs**, first prototype compilation of
representative expanded terrain, shadow and final programs from each archive,
plus Solas compute, on the existing wgpu backend. This establishes whether the
compiler/validation path is practical before building the full interface.
Compare that result with a minimal separate OpenGL proof of concept. Do not
replace the whole renderer just to discover which compiler path works.

After that gate, build a minimal real shadow/gbuffers/composite/final test pack,
then pursue one supplied pack at a defined Low profile. Add history/auxiliary
passes and the second pack, followed by the higher-profile effects and robust UI.
A reduced profile must be labeled as such; loading a ZIP or substituting a similar
native effect is not evidence that the original pack executes correctly.

If the goal is **better visuals soon**, keep wgpu and implement native effects.
That offers useful incremental results without first reproducing a large part
of Iris/OptiFine. These are engineering assessments from source inspection, not
completed compiler experiments or a reliable calendar estimate.
