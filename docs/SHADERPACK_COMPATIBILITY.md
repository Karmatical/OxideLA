# Solas V3.9 / Noble v1.9.9 compatibility work

Full support is **not implemented**. As of 2026-11-21, the debug renderer skips disconnected branches: Solas runs only its final native-scene filter and the menu explicitly reports unavailable pack lighting/shadows. Earlier composite13 execution below is historical. Oxide debug builds now have [Shaders controls and a partial multi-pass preview graph](DEBUG_SHADERS.md). Release builds omit these controls. Normal-renderer fallback remains available. This preview is separate from full pack execution.

The sibling Prism checkout has the ordered implementation/acceptance plan in
`docs/SOLAS_NOBLE_PLAN.md`. Work proceeds through pack resolution, GPU execution,
Solas conventional rendering, Solas voxel lighting, Noble compute/storage/effects,
and controlled reference comparisons. The engine still needs pack programs for
terrain, water, entities, particles, sky, weather and hand, current/previous
transforms, time/weather/lighting, terrain attributes, Beta block/entity/item maps,
shadow draws, complete resource binding, history and transactional full-pack reload.

The importer increment adds inherited profiles and source option edits (including
commented boolean defines and constants), conditional properties, program grouping,
numeric ordering, compute variants, geometry fallbacks and exhaustive standard-stage
source inspection. Typed image/SSBO/raw-texture declarations retain their formats and
sizes. Float/integer target contracts and explicit typed MRT import are available
in Prism. Full-pack rendering still requires an Oxide host adapter and live verification.

Prism's `pack-plan` reads the user's local archives without extraction. Generated
reports, raw shader snippets and diagnostic output stay in Prism's ignored
`.local/shaderpack-tests/`. No assets or derived pack implementations are added to
Oxide. Unknown optional stage files and unresolved loader directives are explicit
in the report; declared/computed properties do not imply implemented host behavior.

Beta has no modern block states, modern biome categories, End world, modern entity
and item catalogs, enchantment glint or native PBR material resources. Material and
biome semantics require explicit mappings to Beta content. Modern-only scene data
cannot be fabricated. Solas guards voxel code behind modern version checks; Beta's
10703 macro does not enable it. A documented, tested compatibility policy is needed
before running those features. Distant Horizons, Voxy, Colorwheel/Create, Vivecraft
and other mod integrations remain unsupported; their feature macros must not be
advertised by the runtime.

Full-pack controlled captures and Iris/OptiFine comparisons have **not** been run.
Acceptance must cover camera motion/disocclusion, temporal convergence, transparency,
shadows, water, moving geometry, sky/weather/time, dimension changes, resize,
teleport/history resets, missing resources and failed reload preservation. Use
matching pack bytes/settings and document Beta content differences. Compilation,
isolated final-pass rendering and reduced/disabled effects cannot close these gates.

## Validation of this increment — 2026-11-20

Prism's workspace tests, importer CLI tests, format check and targeted strict Clippy
pass. Source inventories cover Solas HIGH (142 standard stage files preprocessed,
three disabled by pack properties, 18 unrecognized optional integration files) and
Noble MEDIUM with an explicit Iris inspection macro (346 files preprocessed,
required SSBO/compute features and 4/176-byte buffers identified). Solas's malformed
`program.world0/deferred..enabled` property is retained without silent correction.
These results do not establish full active-program validation or rendering.

Oxide's normal CPU workspace suite passed: 436 passed, 84 ignored. The existing
Vulkan renderer suite returned 58 passed and two failures, matching those already
recorded in PRISM_EXPERIMENT.md: entity lighting/world occlusion/animation capture
and nameplate depth against clouds. Format and strict Clippy checks still fail in
existing files outside this increment. Logs are under ignored
`.local/prism-solas-noble-{fmt,tests,clippy,gpu}.log`. No Oxide runtime Rust changes
were made by this increment; earlier uncommitted experiments were preserved.

The later debug-UI increment executes eligible fullscreen passes with explicit inputs and generated 2D mipmaps. Local Solas executes composite13 offscreen and final; the missing bloom combination, world, shadow, compute/storage and history contracts remain open. Noble remains blocked. See DEBUG_SHADERS.md for exact scope, diagnostics and commands.


## Conventional-pipeline prerequisite increment — 2026-11-20

Prism adds conditional draw-target comment resolution with original include
locations and named read-only scalar 2D sampler parameter lowering (including
prototypes/forwarding). It uses resolved active routing for blocked producer
invalidation and preserves final explicit-LOD mipmap requirements. Other loader
constants, sampler shapes and full legacy/host interfaces remain incomplete.
Oxide separates disabled/blocked counts and validates resize device limits before
mutating graph images. Synthetic conversion-to-GPU pixel comparisons cover these
supported paths; full-pack reference comparisons remain unperformed. No voxel or
modern integration macros were enabled. The full compatibility checkboxes remain
open, in the requested conventional → voxel → Noble order.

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

## Pack configuration increment - 2026-11-21

Prism now preserves advertised options across continued properties lines, accepts
CLI/profile boolean switches for `const bool` settings, and normalizes boolean
values when evaluating numeric property conditions. Disabled options remove host
macro definitions. `PackSettings::shader_environment()` excludes source-edited
options; preview, offline plan and explicit import use it so host defines cannot
silently reactivate disabled source options or redefine configured declarations.
The plan records both the requested and filtered shader environments.

`pack-plan` inventories exact root and dimension directories separately. Root
stages no longer disappear when `world0` overrides exist; root conditions still
use the Overworld qualifier. This does not change runtime dimension selection.

Active recognized loader constants now have include file/line provenance and
macro-expanded expressions, including loader-style block-comment declarations.
Typed bool/int/float values, symbolic buffer formats and bounded scalar arithmetic
with references to earlier recognized loader constants are available through
`Shaderpack::loader_constants` and `ProgramInspection::loader_constants`. Integer
overflow, division by zero, unknown identifiers, unsupported functions/vectors
and excessive expression nesting stay unresolved. Format symbols are retained;
they are not a claim of GPU format support. Raw candidates remain a separate audit.
These values are inspection data; the partial LDR preview does not yet consume
shadow, HDR, clear or other full-renderer settings.

Full option discovery/validation, duplicate constant conflict policy, remaining
loader directives, custom uniform expressions and Beta compatibility mappings
remain open. The complete first task and all later full-renderer tasks remain
unchecked in [PRISM_TODO.txt](PRISM_TODO.txt); completed subtasks are recorded there.

Validation: Prism workspace/all-target tests passed **60 tests**, with four
platform/GPU tests ignored; workspace format and strict all-feature Clippy passed.
Local Solas default and HIGH inventories at `MC_VERSION=10703` each contain 145
stage entries (142 preprocessed, three disabled), zero inspection blockers and
776 resolved recognized loader-constant declarations across 24 distinct names.
These repeated declarations are per stage, not 776 distinct settings. This is
configuration evidence, not complete shader compilation or runtime execution.

Oxide CPU workspace passed **438 tests** (89 ignored); three native debug-preview
GPU tests passed. Solas still changes 0/64000 pixels in the local preview and
provides no pack lighting/shadows/bloom. The broad renderer GPU suite returned
58 passed and the same documented entity-capture/nameplate-depth failures.
Oxide format/strict Clippy still fail in untouched files. Logs remain in
`Rust173/.local/prism-todo/` and `Prism/.local/prism-todo-*.log`; local pack reports
remain in `Prism/.local/prism-todo/`. No pack sources or assets were added.


Option-resolution follow-up (2026-11-21): Prism now discovers wildcard screen
options, resolves conditional defaults through active stage includes and host
macros, and rechecks branch activity after overrides. Numeric/boolean option
validation enforces types and menu alternatives while retaining shipped defaults
that a pack omits from its menu. Active duplicate options must agree on defaults,
types and allowed-value sets; internal macros cannot be selected as unadvertised
options. These checks also run before explicit imports publish artifacts.

Validation follow-up - 2026-11-21:
Prism workspace/all-target tests: 66 passed, 4 ignored; workspace format and all-feature strict Clippy passed. The focused shaderpack module has 36 passing tests, including six added option regressions; explicit-import CLI coverage now checks that invalid menu choices publish no artifacts.
Solas default and HIGH at MC_VERSION=10703 still resolve 396 options and 145 stage entries: 142 preprocessed, 3 disabled, zero inspection blockers, 776 resolved loader-constant declarations across 24 names. No integration capability macros were added. This is source/configuration evidence, not shader linking, full-pack execution or visual acceptance.
Oxide checks were rerun: CPU workspace 438 passed, 89 ignored; full renderer GPU suite 58 passed and the same two previously recorded failures (entity_lighting_captures and nameplates_keep_depth_against_clouds). Format/strict Clippy still report untouched existing debt. Oxide runtime files were not edited in this follow-up.
Logs and local reports: Rust173/.local/prism-todo-session/ and Prism/.local/prism-todo-session/. The original function-like #if reproduction is retained there.


Prism now resolves function-like GLSL condition macros using a local patch of
the preprocessor it shares with Naga. Pack planning and explicit import run
profile selection again when an override changes the active declarations.
Conflicting or oscillating selections produce diagnostics. The option editor
supports continued defines and multiline scalar constants. Program conditions
retain macros from their property scope and accept the extra separator in
Solas's Overworld deferred condition. [Iris program property parser](https://github.com/IrisShaders/Iris/blob/1.21.1/common/src/main/java/net/irisshaders/iris/shaderpack/properties/ShaderProperties.java#L646).

Offline inspection resolves selected vector constructors and numeric functions
in loader constants, reports where macro-generated declarations originate, and
detects conflicting aliases within a stage.
[Iris color-buffer directives](https://github.com/IrisShaders/Iris/blob/1.21.1/common/src/main/java/net/irisshaders/iris/shaderpack/properties/PackRenderTargetDirectives.java#L86)
[Iris shadow directives](https://github.com/IrisShaders/Iris/blob/1.21.1/common/src/main/java/net/irisshaders/iris/shaderpack/properties/PackShadowDirectives.java#L133).


Prism discovers single-line macro invocations that expand to one top-level scalar
menu declaration. Profile and explicit choices use the invocation's source
location, and Prism rejects incompatible expansions of a shared invocation.

Prism resolves the six legacy OptiFine fragment comment settings and preserves
their include locations. The last active draw-buffer comment selects the route.
The offline plan groups matching fragment constants by program directory, reports
conflicts with source locations, and lists blocked fragment stages. Modern
declarations take precedence over legacy comments in the same fragment.
[OptiFine fragment settings](https://github.com/sp614x/optifine/blob/master/OptiFineDoc/doc/shaders.txt)
[Iris routing precedence](https://github.com/IrisShaders/Iris/blob/1.21.1/common/src/main/java/net/irisshaders/iris/shaderpack/properties/ProgramDirectives.java).

Local Solas default and HIGH each had 142 preprocessed and 3 disabled stages at
`MC_VERSION=10703`, with 21 agreed pack constants in each inspected source
directory. A synthetic pack verifies source selection and geometry fallback for
Overworld and Nether. Live fallback and full render acceptance remain tracked in
[PRISM_TODO.txt](PRISM_TODO.txt).
[Documented geometry fallback chain](https://shaders.properties/current/reference/programs/gbuffers/).


The pack plan now resolves ordered fragment constant winners with their source
locations, while retaining the agreement and conflict report. It reports typed
shadow override values and the external inputs referenced by custom uniforms.
Annotated multiline macro invocations use the first line for provenance, and
root program conditions apply when a dimension selects a root source.
[Iris fragment directive order](https://github.com/IrisShaders/Iris/blob/1.21.1/common/src/main/java/net/irisshaders/iris/shaderpack/programs/ProgramSet.java#L192).
[Iris shadow properties](https://github.com/IrisShaders/Iris/blob/1.21.1/common/src/main/java/net/irisshaders/iris/shaderpack/properties/ShaderProperties.java#L168).

The CPU evaluator resolves Solas's 13 active custom uniforms from supplied
values. It uses the host's typed uniform representation, orders dependencies,
and maintains independent smoothing history per call. Live camera, time and
biome bindings and history resets still need Oxide integration.
[Iris custom uniform smoothing](https://github.com/IrisShaders/Iris/blob/1.21.1/common/src/main/java/net/irisshaders/iris/parsing/SmoothFloat.java).

Explicit imports now compile and link all 65 enabled conventional Solas
vertex/fragment pairs for both default and HIGH across the root, Nether and End
sources and emit WGSL.
Prism preserves flat varyings, supplies fixed-function matrices and fog through
manifest fields, and preserves local variable scope when lowering host uniforms.
The import fixtures supply standalone attachment contracts. Oxide still needs the
actual scene, depth, shadow, lighting and temporal resources for the pass chain.
[Remaining work](PRISM_TODO.txt).

## Live dimensions and SEUS V11

The debug ZIP preview now uses the active Beta dimension, reads per-pack profiles
and overrides, and forwards supported routing and mipmap directives to the
preview graph. An incompatible or pending dimension uses Oxide's native scene.
The Vulkan fixture checks the result through the menu loader and renderer.
[Preview settings](DEBUG_SHADERS.md).

The local SEUS V11 archive supplies 32 program pairs across the Overworld root
and `world-1`. Its entity and terrain shaders use different `PARALLAX` defaults.
Prism keeps each source's value and reports the name as stage-local. The MEDIUM
profile also uses space-separated numeric assignments. Default and MEDIUM resolve
64 stages, and LOW resolves 60 with four disabled.
[Iris option merging](https://github.com/IrisShaders/Iris/blob/26.1/common/src/main/java/net/irisshaders/iris/shaderpack/option/OptionSet.java).

The importer lowers legacy fog and color varyings and comparison sampling on
`depth32float` attachments. For explicit whole-number LODs, Prism maps positive
levels to single-mip texture views and reuses the attachment's comparison
sampler. All 32 default SEUS program pairs export WGSL and create Vulkan
pipelines and bind groups on Oxide's debug device with explicit contracts.

A headless fixture runs the Overworld `shadow` and `composite1` programs.
It draws Beta stone into 64×64 depth and two color targets, verifies the cutout
and GL coordinate conversion, and builds shadow depth mips on the GPU. The
lighting pass samples the comparison views and an `R32Float` copy of the shadow
depth. Sunlight visibility falls on a controlled receiver when the block casts a
shadow. The fixture uses a fixed orthographic light and prepared G-buffer values.
[Fixture commands](DEBUG_SHADERS.md#seus-v11-vulkan-fixtures).

The default debug mode previews SEUS V11's tone curve over the native scene.
The opt-in gameplay path links the selected ZIP for the current world and
submits real chunk geometry for `shadow`, `gbuffers_terrain`, and
`gbuffers_water`. It runs the pack's composites through `composite3` and the
full `final` with versioned color attachments, live frame inputs, and depth
snapshots before and after translucent draws. Opacity and cutouts come from
the Beta atlas. Entity and hand programs, full material and resource
mappings, and comparisons with the reference renderers remain open.
[Gameplay setup and test](DEBUG_SHADERS.md#seus-v11-gameplay-terrain).

The first-person arm and equipped item render with Oxide's native shaders
between SEUS final and the HUD. SEUS final reconstructs the packed bloom
tiles with bilinear sampling at the base level. Pack-specific hand lighting
and matched reference images remain open.


The native overlay restores opaque terrain occlusion for block-breaking
cracks and for entity draws when the terrain contract lacks a compatible
entity G-buffer route.


The compatible terrain path draws native entity surfaces into the pack's opaque
G-buffer. SEUS can refract and tint a submerged squid using the entity depth
behind the water surface. Oxide skips the separate native depth restore on
frames where compatible entities are the only world additions.
