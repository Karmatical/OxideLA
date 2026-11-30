# Development status

The per-feature source of truth is [the compatibility registry](BETA_COMPATIBILITY.md)
and `data/beta-compatibility.json`.

## Implemented

- Numbered development versions use a `-dev.N` prerelease suffix in the CLI,
  main menu, Windows version strings and package names.
- The client builds as `oxide-client`. Data folders, `HYDRA_HOME`, world metadata
  and options saved under the earlier Hydra name still load.

- Rei v1.8 minimap behavior: six zoom levels, fixed-area large map,
  per-world waypoints and death markers, Nether surface, cave mapping,
  multiplayer welcome-gated radar, smooth map movement, and selectable
  texture filtering and surface shading. The map has fixed 2x, 3x and 4x
  display scales, plus Classic and Match GUI. A compact settings hub links to dedicated
  minimap, surface and radar pages. Both map shapes have a beveled frame, and
  the surface map uses muted blue for shallow water, navy for deep water, and
  a consistent pale blue for ice. High zoom preserves
  crisp block edges. Compass letters, coordinates and the menu hint each have
  three sizes. X, Y and Z share one line. The local indicator defaults to a red
  arrow with five selectable shapes and eight colours, previous and next controls,
  and a live preview. Head Arrow circles the skin head and centres a directional
  chevron outside the ring.
  Multiplayer radar shows
  other players' heads by default and uses the ten-second fallback on servers
  that send no Rei flags. The menu, zoom, large map and waypoint keys can be
  rebound on a Minimap Controls page.
- Optional surface minimap showing loaded Overworld terrain, heading
  and coordinates. Alex skins use slim arms in first person and can be
  recognized from Hydra PNGs without Mojang model metadata.

- Saved Auto/Vulkan/DX12/OpenGL renderer preference in Video Settings, with a restart
  notice above the selector while a change is pending, a per-run `--graphics-backend`
  override, and F3 lines for the active graphics backend, CPU model and active GPU.
  An interrupted Vulkan startup
  triggers fallback on the next launch.

- Paintings light each 16-pixel segment from its own block and shade their faces
  with Beta's normals.
- Chests of any slot count open with whole rows, fixing Essentials' disposal and
  free signs.
- Dropped items of one kind merge into stacks in singleplayer and are drawn as
  one stack in multiplayer (Oxide additions; later releases merge them).
- Player footsteps discard skipped distance thresholds after flight rather than
  replaying them while standing still after landing (intentional vanilla bug fix).
- PureBDCraft HD resources: independent native painting/particle sheets and
  MCPatcher named/custom terrain/item animation strips at 20 Hz. CTM, random
  mobs, arbitrary animation properties and custom color/font properties remain
  open; see [texture packs](TEXTURE_PACKS.md).

- Grounded local-player shadows tolerate camera eye/feet round-off and remain
  visible after landing, with CPU and GPU regression coverage.

- Main-menu Minecraft version text sits at the top-left; Rust/client version
  text sits at the bottom-left.

- Oxide Settings opens Credits with contributor GitHub links and credits for
  Rei's Minimap, Minecraft and its music. Done and Escape return to Oxide Settings.

- Flint and steel plays Beta's positional ignition sound in both multiplayer
  and native singleplayer.

- Performance aligns with the Video Settings button grid in the first free row.
- Performance settings control mesh worker count, singleplayer chunk retention,
  GPU preference, clouds, entity shadows and a one-frame Low Latency queue.
- Terrain is meshed and drawn in 16-block sections: edits remesh only nearby
  sections, and sections hidden behind solid terrain are culled. F3 reports active workers and chunk data size.
- Binary greedy meshing merges equal plain-cube faces into crack-free polygons:
  36–38% fewer opaque triangles, 46–49% fewer upload bytes and 16–19% less
  mesh time. An incremental section octree rejects whole branches out of view,
  65% faster than testing each section. See
  [performance](PERFORMANCE.md#greedy-meshing-and-octree-culling).
- Adjustable world resolution and a Low-to-Ultra quality slider reduce GPU work
  while keeping the HUD and menus at window resolution. The sky, sun and moon
  keep their place at every scale.
- Each Performance control explains itself and its frame-rate effect on hover.
  Reduced particles spawn half as many at full speed.
- The standard benchmark was profiled on a Ryzen 5 3600 and RTX 3050. Water
  re-sorts while turning, section culling and singleplayer random ticks now do
  less main-thread work with identical output. See
  [performance](PERFORMANCE.md#standard-benchmark-profile--24-november-2026).
- Terrain sections share fixed-size GPU pages, so drawing rebinds buffers only
  when the page changes. The standard benchmark rose from 675 to 859 FPS on
  Vulkan and from 199 to 256 FPS on OpenGL, with identical pixels. See
  [performance](PERFORMANCE.md#shared-terrain-pages--24-november-2026).
- Apple GPUs keep hidden-surface removal for opaque terrain: faces on fully
  opaque tiles draw without the alpha test (about 200 to 320 FPS at the
  default Retina window on an M1 Pro). macOS offers Metal instead of Vulkan,
  and Low Latency applies on Metal only with VSync. See
  [performance](PERFORMANCE.md#apple-gpus-and-metal).

- Texture Packs sits beside Options in the Escape menu and returns directly
  to that menu; Controls uses the full Options-menu button width.

- Nametag glyph depth prevents distant Fast/Fancy clouds painting over nearer
  names, preserving background transparency and normal/sneaking wall occlusion.

- Refresh local and remote classic-animation perks independently of skin caches,
  retaining confirmed perk results during profile-service outages.

- Persistent Show OSM Cosmetics toggle in Multiplayer Settings, with live appearance
  reload, Mojang/default fallback and no Hydra appearance lookup while disabled.

- Opt-in per-server/player auto login, owner-only Linux disk storage without extra
  packages, Windows DPAPI and macOS Keychain password protection, explicit save
  consent and a multiplayer-dropdown password editor with typing/replacement.
  Saved logins run on join completion without movement; in-game chat stays uncensored.

- Multiplayer Settings can clear Hydra/Mojang appearance caches and reload loaded
  players safely while downloads are in flight.

- Default/resource-pack skins retain both arms and legs when appearance services
  fail, including fresh/stale disk-cache reloads; the combined cache bypasses old
  results that mistook atlas padding for modern limbs and could turn limbs black.

- Hydra skin/cloak overrides with exact-case lookups, cropped cloak support,
  independent Mojang fallback, plus the
  profile-gated classic walk checked against 288 executed Java part poses.

- Multiplayer uses singleplayer dirt bands with expandable, scrollable server
  descriptions with chevron icons, a padded lighter dirt footer and a compact Edit/Delete/Refresh/Cancel footer.

- Independent client protocol, chunks, registry and static collision; no mc173 dependency.
- Offline-mode protocol 14 join, streamed chunks, metadata/light retention and corrections.
- Alpha 1.2.6 servers (protocol 6), detected on joining, with Alpha's client-side
  inventory and containers, recipes, digging, movement and look; see [Alpha servers](ALPHA_SERVERS.md).
- Beta 1.1_02 servers (protocol 8) such as AlphaPlace: Alpha's rules with the server's
  windows, and a version setting for each saved server.
- Background chunk meshing, reusable GPU buffers, HUD/hotbar and corrected common mob cuboids/UVs.
- View frustum chunk culling, persistent water vertices, worker-prepared material
  splitting, optimized launcher and F3 frame-time display/optional CSV logging.
- F3 performance panel with rolling 1% lows/percentiles, CPU/GPU use, per-phase
  main-thread timings (Shift+F3), bottleneck and spike attribution, behind a
  toggle in Video Settings > Performance that defaults off. See
  [in-game profiling](PERFORMANCE.md#in-game-profiling-f3-panel).
- Standard benchmark: `--benchmark` runs a seeded, fixed-settings camera path
  with warmup and three timed passes. It writes a versioned JSON record with
  frame statistics, CPU/GPU/memory use, system and build metadata, and validity
  checks. Scripts run it and merge and compare records. See
  [the standard benchmark](BENCHMARK.md).
- Hidden-window frame pacing, a single HUD upload, reusable terrain visibility,
  resident cloud geometry, and on-demand stereo targets. Routine native save
  and streaming I/O runs on a bounded worker. See [performance](PERFORMANCE.md)
  for the measurements and added frame logging.
- Spread native simulation catch-up across updates after a stall. Frame logs
  time rendering setup, submission and presentation separately.
  See [Vulkan and OpenGL measurements](PERFORMANCE.md#vulkan-and-opengl-hitch-recovery).
- Use smaller Vulkan allocator blocks to reduce terrain-streaming hitches.
- Skip fully hidden terrain cubes to reduce single-core mesh build time.
  See [chunk-buffer allocation measurements](PERFORMANCE.md#vulkan-chunk-buffer-allocation).
- Shared animated cuboid corner transforms, packed water sort keys and
  fixed-size native lighting scratch. Dense native walking has measured release
  results on DX12, Vulkan and OpenGL. See [performance](PERFORMANCE.md#november-2026-release-audit).
- Use a dedicated alpha test in the Fancy water and glass depth prepass.
  The lake fixture measured lower integrated Radeon GPU time on DX12 and Vulkan.
  See [performance](PERFORMANCE.md#fancy-water-and-glass-depth-prepass).
- Depth-test sky shading behind opaque terrain. Integrated Radeon DX12 and
  Vulkan timestamp tests cover an enclosed view, a terrain-and-water view, and
  open sky. Discrete OpenGL is also measured. Sunrise and star coverage match
  the previous renderer on OpenGL and Vulkan.
  See [performance](PERFORMANCE.md#sky-shading-behind-opaque-terrain).
- Sky darkening in the terrain shader. Dusk, dawn and weather no longer remesh
  every loaded chunk; only sign chunks rebuild. Captures match the previous
  renderer on DX12, Vulkan and OpenGL.
  See [performance](PERFORMANCE.md#sky-darkening-without-remeshing).
- Classic title, multiplayer connection, pause, chat/log/history and player inventory screens.
- Hydra Java-style chat input with a blinking pipe caret and translucent white text selection.
- Java-checked Controls layout with rebindable Open Chat, flight, and camera Zoom.
  Hold Zoom and scroll to adjust magnification from 2× to 10×.
- Game controllers in the native builds, with a fixed layout.
  Video Settings puts the Cloud Height, Playermodel FOV and Brightness sliders
  above the buttons and uses standard 24-pixel rows. It also holds Smooth Zoom
  and VSync. Multiplayer Settings groups chat settings and player appearance. Oxide Settings holds the persistent
  F3 (Rust) suffix toggle. World FOV is in Options and displays Quake Pro at maximum (110).
- Linux OpenGL applies the VSync setting to the EGL window's swap interval.
- Recipe matching, 2x2/3x3 crafting clicks, armor slots and server-controlled Q item drops.
- Animated transparent water, fancy cutout leaves and extruded held sprites;
  held sprite and Fancy cloud side walls follow native HD texels rather than
  leaving gaps between vanilla-resolution slices.
- Flat/smooth lighting with persistent Video Settings, server sky/block light,
  local relighting, day/night brightness and seed-based vegetation colour maps.
- Original-client numeric brightness/climate/daylight/AO traces and GPU colour checks.
- Three-tick entity network interpolation with per-frame position/body/head/pitch blending,
  signed rotation bytes, the original head-turn limit and MathHelper animation lookup.
- 108 original entity motion ticks and 280 walking bone poses compared against Rust;
  corrected biped arm amplitude and creeper leg rotation/pivots.
- Flat living-model lighting, camera-relative model geometry and reversed depth;
  GPU checks cover near/far sheep/player layers, world occlusion and origin changes
  with a fixed comparison background.
- GPU checks for nameplate glyph and background depth against Fast and Fancy clouds.
- Walking/jumping/sneaking/step-up and profile-gated Hydra flight (R toggle, Space/Sneak vertical, Tab+wheel speed: 1�5 in unit steps, then increments of 5 up to 100).
- Water/lava movement and buoyancy, water currents, ladder climbing/holding,
  cobweb/soul sand slowdown and ice friction.
- Air bubbles, server knockback, sneak synchronization and five-tick melee input.
- Server-confirmed death/respawn UI and dimension-aware state reset.
- 240 original Java movement samples with per-tick Rust comparisons.
- Block/entity targeting, selection outline, progressive mining and crack stages.
- Java-derived hardness, tool speed/harvest matrix and environment mining penalties.
- Server-authoritative drops, durability, placement, item consumption and rejection handling.
- Immediate terrain prediction for multiplayer placement and completed mining, with edited meshes prioritized over streaming.
- Facing/support/collision placement preflight and ordinary block/entity use packets.
- Server container windows/cursor/clicks/transaction rejection and furnace progress state.
- Baseline interaction particles/audio; separate vanilla and slower Oxide hand presets.
- Numeric Beta definitions/recipes and a per-feature, per-entry compatibility inventory.

- HowManyItems 4.2.0 and SinglePlayerCommands 2.11, built in. HMI's overlay,
  search, hidden items, Cheat Mode (singleplayer directly, multiplayer through
  configured commands) and recipe viewer, with its settings screens and config file.
  SPC's commands, files, key bindings, macros and settings in native singleplayer.
  See [HowManyItems and SinglePlayerCommands](HOWMANYITEMS_AND_SPC.md).

- A browser build (WebAssembly and WebGPU) that loads the player's own jar, keeps
  worlds and settings in IndexedDB, has touch controls for phones and joins servers
  through a WebSocket bridge. See [the web build](WEB.md).

## Partial

- Exact shaped/object models and remaining entity metadata types.
- Combat/riding/death poses, flying/swimming/slime motion, airborne chicken wings,
  wolf special events, equipment/nameplates/shadows and remaining entity animation parity.
- Full placement condition coverage and exhaustive differential testing against Java.
- Sleeping camera and specialized UI transfer/drag/tooltip behavior.
- Full particle collision, effects and spatial audio parity.
- Complete movement collision parity, special-renderer lighting, weather/fog,
  entity pushing and moving pistons.
- Full survival/combat acceptance matrices, hurt/death camera and death-screen styling.
- SinglePlayerCommands' engine commands (noclip, freecam, reach, instantmine,
  block-table changes, portals, riding, cloning); see
  [HowManyItems and SinglePlayerCommands](HOWMANYITEMS_AND_SPC.md#not-reproduced).

- The web build: no audio, no threads (meshing, saving and generation share the
  game thread), no on-screen keyboard for the game's text fields, and no texture packs,
  world import, server catalogue or skin downloads. See [the web build](WEB.md).

- Alpha 1.2.6: fishing-rod wear, painting fit and mob metadata (Beta 1.1_02 has none either).

## Missing

- Legacy online-mode authentication.
- Remaining options, counting items used and depleted for the
  statistics screen.
- Local survival simulation: native singleplayer has Beta generation, decoration,
  lighting, block ticks, weather, mining, placing and McRegion saves, run in the
  game like Beta's singleplayer, with item drops, health, containers, animals,
  monsters, riding, redstone, dispensers, pistons, boats, rails, minecarts,
  paintings, fishing, and the
  Nether with its terrain, portals, ghasts and zombie pigmen. See [singleplayer](SINGLEPLAYER.md).

## Java reference workspace

- [x] Verify the unmodified Vanilla 173 MultiMC installation ([baseline](VANILLA_REFERENCE.md)).
- [x] Prepare an isolated RetroMCP v1.2 client workspace with portable JDK 8.
- [x] Capture a 156-sample original Java attack-swing trace and use Beta's eight-tick swing for first-person and player models.
- [x] Correct walking arm sway to Beta's 0.6 * PI radians per horizontal block.

See [RetroMCP reference workflow](RETROMCP_REFERENCE.md). Full visual/gameplay
parity remains separate from this verified animation-state comparison.

See [player parity and verification](PLAYER_PARITY.md) for the movement trace,
implemented client survival/combat paths and remaining coverage.
See [lighting and colour verification](LIGHTING.md) for the lighting scope and limits.
See [entity rendering and animation verification](ENTITY_RENDERING.md) for
model lighting/depth fixes, network smoothing, original bone poses and remaining gaps.

No local simulation server is required for multiplayer. The isolated Java test
server launcher exists only for verification; any compatible user-supplied
Beta 1.7.3 server can be selected with `--server host:port`.

## Developer experiments

- Hidden-feature Prism WGSL final-pass installation, per-viewport scene attachment,
  resize and validation fallback, with no menu or persisted setting. A converted
  local Solas sharpening pass ran through the native terrain renderer on Vulkan.
  Full shaderpack terrain/shadow/composite support and automatic pipeline reload
  remain open. See [experiment scope and results](PRISM_EXPERIMENT.md).

Prism standalone foundation tasks are complete for the supported Vulkan subset. Debug builds provide the final-pass artifact experiment, a multi-pass image preview and an opt-in SEUS V11 terrain pipeline. Complete shaderpack execution remains open.

## Solas/Noble pipeline work

[Compatibility plan and evidence](SHADERPACK_COMPATIBILITY.md): importer/profile/resource inventory and integer-target contracts are progressing in Prism. Full Solas/Noble terrain, shadow, compute and history execution, complete Beta material and uniform integration, and reference visual checks remain open. Existing normal-renderer fallback is retained.

### Debug shader testing controls

Implemented Video Settings → Shaders in debug builds only: local pack/artifact/bundle selection, reload/refresh/off, background conversion, maximal eligible image-pass export, numeric execution/input routing, 2D mipmaps, resize and transactional installation. Solas composite13 runs offscreen alongside final; its combination passes and full world pipeline remain open. Noble remains blocked. Release UI is excluded. See [scope and validation](DEBUG_SHADERS.md).


The conventional-pipeline prerequisite increment adds conditional draw-target
routing and scalar sampler helper lowering in Prism, disabled counts and resize
limits in Oxide. Synthetic GPU checks exercise conversion, pixels and resize;
Solas's full conventional pipeline, voxel lighting, Noble storage/compute and
Iris/OptiFine acceptance remain open. See SHADERPACK_COMPATIBILITY.md.


Debug performance correction (2026-11-21): development builds now optimize client
code/dependencies while preserving debug tools. The preview executes only final
output dependencies, caches mipmap bindings and avoids unused/private scene
images. Solas is explicitly labeled final-filter-only; full lighting/shadow/bloom
integration remains open. See [performance](PERFORMANCE.md) and [debug controls](DEBUG_SHADERS.md).

Prism configuration increment (2026-11-21): boolean constant overrides and numeric
property conditions agree; continued screens retain their options; shader source
uses a host environment filtered for source-edited options. Offline inventories
keep root and dimension stages separate and report active loader constants,
including commented declarations, scalar arithmetic and include provenance.
Full option/directive validation, custom uniforms and native full-pack execution
remain open in [PRISM_TODO.txt](PRISM_TODO.txt).

Prism option follow-up (2026-11-21) resolved conditional profile inheritance,
branch defaults, multiline scalar options and function-like GLSL conditions.
Offline inspection now reports macro-generated loader constants, selected
vector expressions and conflicts between aliases in the same stage.
[Remaining configuration and rendering work](PRISM_TODO.txt).

Prism loader configuration now covers annotated scalar macro invocations,
legacy fragment comments, and per-directory agreement reports for pack
constants. Synthetic checks cover Overworld and Nether program source
selection. The offline plan resolves directive precedence and typed shadow
properties. Prism evaluates Solas's derived uniforms with supplied inputs and
compiles and links the default and HIGH conventional program pairs through
explicit manifests. Oxide still needs live settings and uniform bindings, Beta mappings,
and render-graph execution.
[Prism checklist](PRISM_TODO.txt).

The debug ZIP preview applies pack profiles, overrides and supported
directives for the live Beta dimension. Prism exports all 32 default SEUS V11
pairs with explicit host contracts, and Oxide creates their Vulkan pipelines.
The headless shadow fixture draws a Beta block and feeds comparison depth,
raw depth, and both shadow color targets to SEUS `composite1`.
[Preview and SEUS results](SHADERPACK_COMPATIBILITY.md#live-dimensions-and-seus-v11).

The opt-in SEUS terrain pipeline extends that connection to streamed Beta
chunks. It draws opaque and cutout terrain and water, retains opaque camera
and shadow depth before translucent draws, updates view, light, and environment
uniforms, and executes the active composites and full final shader before the
HUD. Next are entities and other draw categories, complete Beta resource
mappings, and matched reference captures.
[Gameplay setup and scope](DEBUG_SHADERS.md#seus-v11-gameplay-terrain).

Oxide now presents its first-person view model over the SEUS final image and
filters the pack's bloom tiles within the base mip level. Pack lighting of the
hand and held item remains open. [Gameplay scope](DEBUG_SHADERS.md#seus-v11-gameplay-terrain).


Prism terrain mode restores the native crack pass using opaque terrain depth.
The Prism terrain bridge submits entity surfaces before water and applies
the native near-to-far order to visible terrain chunks. Even-size mip reductions
use a fixed four-sample box. Entity-specific shader programs and shadows remain
open.
