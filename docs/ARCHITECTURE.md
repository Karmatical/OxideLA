# Architecture

Oxide is an independent Rust Beta 1.7.3 client using winit and wgpu. There are no
server-project crates or local path dependencies. Server sessions speak protocol
14 directly, or Alpha 1.2.6's protocol 6 and Beta 1.1_02's protocol 8 ([Alpha servers](ALPHA_SERVERS.md)); game resources are loaded from the user's installation. The
optional research repositories in `upstreams.lock.json` are not build inputs.

## Source layout

`crates/oxide-client/src` groups the modules into one folder per area. Each folder's
`mod.rs` only lists its modules, and `main.rs` re-exports them, so code names a module
by itself (`crate::mesh`, not `crate::render::mesh`). A new module goes in the matching
folder and gets one line in that `mod.rs`.

| Folder | Modules |
| --- | --- |
| `src/` | `main` (options, startup, the `App` state), `app` (the running client), `assets`, `settings`, `benchmark`, `fs` (files: `std::fs` natively, an in-memory tree saved to IndexedDB on the web), `web` (the browser build's entry, [web build](WEB.md)) |
| `world/` | `block`, `registry`, `chunk`, `terrain`, `biome`, `lighting`, `geometry`, `shapes` |
| `net/` | `wire`, `protocol`, `network`, `servers`, `server_directory`, `auto_login` |
| `gameplay/` | `player`, `camera`, `flight`, `movement_environment`, `targeting`, `interactions`, `placement`, `inventory`, `crafting`, `item_names`, `swing`, `damage_feedback`, `statistics`, `commands` |
| `entity/` | `entities`, `entity_pose`, `mob_animation`, `projectile`, `drop_physics`, `player_appearance` |
| `render/` | `renderer`, `render_scene`, `mesh`, `chunk_stream`, `sky`, `fluid`, `lava`, `texture_animation`, `item_animation`, `frame_metrics`, `debug_shaders`, `prism_postprocess` |
| `visuals/` | `entity_mesh`, `model_box`, `object_mesh`, `special_blocks`, `first_person`, `equipment`, `entity_shadows`, `nameplates`, `pistons`, `spawners`, `view_overlays`, `ambient_particles`, `effects`, `visual_effects`, `weather`, `lightning` |
| `ui/` | `gui`, `hud`, `menus`, `debug_overlay`, `minimap`, `clipboard`, `chat_links`, `item_browser`, `recipe_viewer`, `key_names` |
| `audio/` | `audio_assets`, `legacy_vorbis`, `sound_rules`, `spatial_audio`, `world_audio` |
| `simulation/` | `local_world`, `world_entities`, `world_mobs`, `world_tiles`, `world_tick`, `world_pistons`, `world_portals`, `pathfinding`, `block_update`, `light_queue`, `redstone`, `rails` |
| `worldgen/` | `generation`, `decoration`, `nether` |
| `save/` | `nbt`, `region_file`, `world_save`, `singleplayer` |

A large module keeps its types in `<module>.rs` and the rest in `<module>/`: each child
file starts with `use super::*;` and holds one part of the work, usually as another
`impl` block of the parent's type. Unit tests are never inline: they go in
`<module>/tests.rs` (`src/tests.rs` for `main.rs`), declared with `#[cfg(test)] mod tests;`.

| Module | Child files |
| --- | --- |
| `app` | `events` (winit's event dispatch and `about_to_wait`), `input` (mouse, wheel and key handlers), `frame` (`redraw` and the steps of one frame), `menu` (menu actions and keys, world and pack lists, connecting), `game` (the tick in a world), `items` (HowManyItems in the game), `commands` (SinglePlayerCommands in the game), `benchmarking`, `gamepad` (game controllers, native only), `touch` (touch controls, web only) |
| `renderer` | `setup` (device and pipelines), `chunks` (terrain sections, water, visibility), `dynamic` (entities, labels, sign text, hand, instruments), `frame` (camera and passes), `atmosphere`, `stereo`, `chunk_pages`, `scene_scale`, `vulkan_startup`, the Prism files, the shaders, and `tests/` by what they draw |
| `local_world` | `chunks` (chunk provider), `clicks` (digging, placing, using), `life` (the player's health, sleep, pickup), `entity_ticks`, `projectiles`, `spawning`, `tiles` (tile entities and windows), `level` (what block rules and mobs ask of the world), `vehicles`, `minecarts`, `fishing`, `generating`, `saving`, `commands` (SinglePlayerCommands' world actions and per-tick settings) |
| `network` | `poll` (the receive loop and `apply`, one packet at a time), `local` (the session over a singleplayer world), `commands` (SinglePlayerCommands run on that session), `websocket` (the web build's connection through a WebSocket bridge), `alpha` (an Alpha 1.2.6 server's client-side inventory, containers and item use) |
| `protocol` | `alpha` (Alpha 1.2.6's packets), `beta11` (Beta 1.1_02's) |
| `gui` | `draw` (`build_layers` and one `draw_*` method per screen), `layout` (`buttons` and one `*_buttons` function per screen), `input` (text fields, clicks, drags), `server_list` |
| `world_mobs` | `ai`, `movement`, `damage` |
| `entity_mesh` | `models` (the mob models) |

## Modules

| Module | Responsibility |
| --- | --- |
| `block`, `registry` | Beta numeric IDs and checked-in vanilla runtime data |
| `chunk`, `terrain` | Independent X/Z/Y chunk arrays, packed nibbles, streamed updates and diagnostic preview |
| `wire`, `protocol` | Java primitive/string encoding and exact protocol 14 packet framing, and protocols 6 and 8 for Alpha 1.2.6 and Beta 1.1_02 |
| `network` | TCP threads, bounded packet queues, session, canonical world/inventory/sleep/container updates |
| `geometry`, `shapes` | AABBs, clipping, static block collision, metadata selection bounds |
| `targeting` | Eye rays, separate block/entity reach, nearest visible hit |
| `interactions`, `placement` | Fixed-tick mining/input commands and placement preflight |
| `effects` | Bounded debris, cracks/outline mesh, local legacy Ogg audio |
| `ambient_particles` | Fixed-tick random-display probes, torch/fire/portal effects, interpolated and bounded particle geometry |
| `player`, `camera`, `flight` | Fixed-tick movement, static collision, view interpolation, profile-gated Hydra flight |
| `inventory`, `crafting` | Server slots/cursor transactions, recipe matching, armor and ingredient consumption |
| `gui`, `hud`, `first_person` | Native menus/chat, vanilla panels, hand/equip and vanilla/Oxide animation presets |
| `fluid` | Beta still/flow water cellular texture animation |
| `texture_animation` | Original fire cellular textures and deterministic 32-frame portal swirl |
| `lighting`, `biome`, `settings` | Beta light tables/AO, the GPU terrain light table, relighting, seed-based climate/colour maps, persistent Smooth Lighting |
| `entities`, `entity_mesh` | Entity lifecycle, interpolation, metadata and baseline models |
| `model_box` | Java cuboid vertices, skin rectangles, mirrored winding and UV insets, independent of terrain face order |
| `special_blocks`, `object_mesh` | Numeric original RenderBlocks geometry, neighbour variants, signs/text, vehicles, projectiles, paintings and item entities |
| `player_appearance` | Bounded background Hydra/Mojang appearance lookup, override precedence, caches and classic-walk profile flags |
| `auto_login` | Explicit login-save consent, endpoint/account scope, owner-only Linux files, Windows DPAPI, macOS Keychain and join-triggered single attempts |
| `assets` | Archive, texture-pack and enabled jar-mod resource resolution |
| `mesh`, `chunk_stream` | Terrain geometry, binary greedy meshing of plain cubes (`mesh/greedy`), ordering of each section's opaque-tile faces before its alpha-tested ones, and bounded asynchronous meshing of dirty 16-block chunk sections |
| `renderer`, `terrain.wgsl` | Reused GPU buffers, terrain sections in shared fixed-size pages (`renderer/chunk_pages`), world/effects/hand/HUD passes and snapshots |
| `render_scene` | Mesh bounds, view frustum tests, the incremental section octree (`render_scene/octree`), section visibility graphs and the occlusion walk, persistent water vertex ranges and global visible-triangle sorting |
| `frame_metrics` | Rolling frame times; CSV chunk latency/queues, entity work, loaded payload and Linux RSS |
| `benchmark` | The standard `--benchmark` scenario: seeded temporary world, fixed settings and camera path, per-pass frame statistics, system probes (`benchmark/system`) and the versioned JSON record with validity rules (`benchmark/report`) |
| `singleplayer`, `local_world` | World folders; the native singleplayer world, ticked on the game thread with no server (`local_world/vehicles`: boats; `local_world/minecarts`; `local_world/fishing`; `local_world/generating`: chunk generation on a worker thread; `local_world/saving`: ordered chunk and level I/O) |
| `world_entities`, `world_mobs`, `pathfinding`, `world_tiles` | Singleplayer items, falling blocks, lit TNT, arrows, snowballs, eggs, animals and monsters and their paths; chests, furnaces, dispensers, note blocks, jukeboxes and moving pistons |
| `generation`, `decoration` | Beta terrain from the seed, then population: lakes, dungeons, ores, trees, plants, springs, snow |
| `light_queue`, `block_update`, `world_tick` | Beta's lighting queue, block updates with scheduled ticks, random ticks and weather |
| `redstone` | Power between blocks, wire, torches, repeaters, pressure plates, and doors, trapdoors, TNT, note blocks and dispensers under power |
| `rails` | Rails joining and bending to their neighbours, powered rails passing power along, detector rails |
| `nether`, `world_portals` | Singleplayer Nether terrain and decoration; portals lighting and breaking, and the Teleporter |
| `world_pistons` | Singleplayer pistons: pushing, pulling and the head; `local_world` ticks the moving blocks and `pistons` draws them |
| `nbt`, `region_file`, `world_save` | NBT, McRegion files, `level.dat` with the singleplayer player, chunk NBT |
| `item_browser`, `recipe_viewer` | HowManyItems: the item overlay, its config file and icons, and the recipe viewer's crafting and smelting tabs |
| `commands` | SinglePlayerCommands: parsing, aliases, renames, bindings, macros, settings and waypoint files ([HowManyItems and SinglePlayerCommands](HOWMANYITEMS_AND_SPC.md)) |
| `key_names` | LWJGL key numbers and names, for config files that store keys that way |
| `main`, `app` | Options and startup; the event loop, controls and coordination |

Chunks use Arc copy-on-write so mesh workers retain immutable snapshots while
server updates continue. Meshing uses 1–4 workers on Auto. A worker takes its next job as soon as its
result arrives, and running jobs plus meshes waiting for upload stay within the worker count plus eight; invalidated jobs
cooperatively cancel between columns. Dirty edge changes
invalidate adjacent chunks. Revisions reject stale worker results, including
unload/reload races. GPU uploads have per-frame budgets. See
[chunk streaming](CHUNK_STREAMING.md) for the algorithm; historical fixed-seed
mc173 timings in that document describe the old research generator, not the
current diagnostic preview.

World and inventory authority belong to the server. Oxide does not run a server
simulation to determine multiplayer results. Native singleplayer has no server:
like Beta's own singleplayer, its world runs in the game (see
[singleplayer](SINGLEPLAYER.md)). Input emits vanilla packets and
feedback; received chunk/block/slot updates are canonical. See
[interactions](INTERACTIONS.md) and [compatibility](BETA_COMPATIBILITY.md).

The world pass draws opaque/cutout terrain and entities, followed by camera-sorted
alpha water and portals without depth writes; depth-tested alpha passes draw
outline/cracks/debris and camera-relative ambient particles. The hand pass clears depth; the HUD pass has no world
depth. Container screens use the same UI textures, integer scaling and server
inventory model. Dynamic buffers are retained and cleared by draw count.
Water vertices retain their GPU addresses across movement; only visible sorted
indices change. Chunk material splitting and triangle centers are prepared by
mesh workers. See [performance measurements](PERFORMANCE.md).
Sign text has separate persistent chunk-local GPU batches and per-chunk text
revisions. Movement changes origin uniforms; server text/orientation or font
changes rebuild only affected batches. Builds are limited to two chunks per
frame, with view/range/back-face culling. See
[sign-text performance](SIGN_TEXT_PERFORMANCE.md).

Resource precedence remains explicit `--assets`, `OXIDE_ASSETS`, ignored
`.local/assets-path.txt` in the launch directory, then conventional local paths,
then the embedded texture archive. Overrides layer over embedded art so missing
GUI/font/skin images stay available. The [texture pack picker](TEXTURE_PACKS.md) layers the selected ZIP over this
base, applies pack fonts and their glyph widths, keeps classpath instrument sources,
and persists Oxide's own selection.
`menus` supplies the Beta scrolling list; `gui` emits immediate selection actions
and remembers the caller, including in-game Options. Switching updates the active
terrain color maps and invalidates streamed chunk meshes without replacing the
session.
Paintings and particles use independent 2D textures, preserving their native sizes
without expanding the mob/armor array. Legacy MCPatcher strips are decoded and
scaled at pack load; the renderer uploads their current frames at 20 Hz after
procedural animation, with explicit tile overrides taking precedence.
Texture changes replace GPU resources/bindings on the existing device and window
surface. UI array layers retain the largest loaded resolution, and shader lookups
and instrument uploads use that size. Local installation assets and Java references
are read only. The "Default" texture pack is not in the repository: the client
downloads `textures.zip` and `textures.json` from os-mc.net into `assets/` in the data
folder on first launch, checks the zip against the manifest's `bundle_sha256`, and reuses
that copy afterwards without the network. With no copy and no connection (or with
`--offline`), the title screen is replaced by a missing-textures screen until a texture
pack with `terrain.png` is added. Game JARs are not included.

See [performance acceptance](PERFORMANCE_ACCEPTANCE.md) for entity culling before
mesh construction, network cancellation/teardown, regression worlds and the
remaining singleplayer/Java acceptance limits.

Windows and Linux builds enable the wgpu OpenGL backend (WGL on Windows,
EGL on Linux). macOS builds enable Metal. The launcher
sets absolute `OXIDE_HOME` for persistent game data; standalone builds use native
per-user data directories, independent of the compilation checkout. See
[release builds](RELEASING.md) for packaging and the native platform matrix.

The debug-only Prism final-pass experiment consumes a validated WGSL artifact
using the existing wgpu device. A separate scene attachment feeds a final filter
before the HUD. Invalid loads retain the normal renderer. See
[the developer experiment](PRISM_EXPERIMENT.md) for the ABI and Vulkan evidence.

Full Solas/Noble work follows [the compatibility gates](SHADERPACK_COMPATIBILITY.md). Minecraft pack conventions remain in standalone Prism's prism-minecraft adapter; Oxide must own Beta scene data and geometry submission. Offline plans and integer MRT contracts do not add native full-pack execution.

Debug-only `debug_shaders` discovers local packs, converts supported fullscreen stages on a worker through the separate Prism CLI, and owns transactional preview graphs with per-pass images, input routing and 2D mip generation. The renderer executes only the graph dependencies of the final image before HUD. Mipmap bindings are cached at installation/resize; mip chains exist only for sampled inputs that request them. Passes share their graph input instead of allocating private scene textures. Release builds exclude this module, its GUI screen and controls. See [debug controls](DEBUG_SHADERS.md).

The opt-in SEUS terrain path uses explicit Prism program contracts. Oxide
links the reflected programs against its GPU layouts, submits streamed opaque
and translucent meshes, and owns the camera and shadow depth copies, G-buffers,
composites and final presentation. [Gameplay terrain scope](DEBUG_SHADERS.md#seus-v11-gameplay-terrain).

Development builds optimize client code at level 1 and dependencies at level 3,
retaining debug assertions, symbols and debug shader controls. See [performance measurements](PERFORMANCE.md).
