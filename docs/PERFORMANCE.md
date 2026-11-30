# Client performance audit and benchmarks

## Performance settings

Open **Options > Video Settings > Performance**. Settings are saved across
restarts. Changes apply during play except mesh threads and GPU preference.
The Graphics Quality slider spans both columns below the buttons.
Pointing at a button or the slider shows what it does and which way it moves
the frame rate, on a plate under the control (above it near the bottom edge).

| Setting | Workload and how to check it |
| --- | --- |
| Mesh Threads | Auto uses half the available logical CPUs, capped at four. Explicit values request 1–8 workers, capped by available logical CPUs. The rejoin notice appears when a world is open and its setting differs from the saved choice. Compare busy workers, dirty meshes, mesh latency and frame-time spikes while moving. |
| Local Chunks | Limits native singleplayer chunk retention. Low, Medium, High and Auto retain a normal streaming window up to 361, 529, 729 and 961 chunks respectively. The simulation radius is preserved. Saved chunks are unloaded through the existing save path. Compare **Chunk data** and process memory after streaming settles. The budget limits retained chunks rather than total process memory. Multiplayer chunk loading is server-controlled. |
| GPU | Prefers a discrete or integrated adapter on the selected backend. The restart notice appears only while the preference differs from the startup choice. Compatible adapters remain available as fallbacks. Check the active adapter and backend in F3. |
| World Resolution | Renders the native world at 100%, 85%, 70% or 55% of the window dimensions. The HUD and menus draw after upscaling at full resolution. F3 reports the active world dimensions when scaled. Anaglyph and experimental shader packs use window resolution. |
| Graphics Quality | A four-step slider from Low to Ultra. Low uses 55% world resolution, Short distance and particles Off. Medium uses 70%, Normal distance and Reduced particles. High uses 85%, Normal distance and All particles. Ultra uses 100%, Far distance and All particles. High and Ultra enable Fancy graphics, smooth lighting, clouds and entity shadows. All four enable frustum culling. After a manual adjustment, a combination outside these levels displays as Custom. |
| Render Distance, Frustum Culling | Reduce the terrain draw workload. Render Distance also controls how far native singleplayer requests chunks, subject to the simulation and retention limits. |
| Clouds, Entity Shadows | Switch off cloud mesh/draw work or projected entity shadow preparation and draws. Other sky and lighting effects remain active. |
| Frame Limit, Chunk Uploads | Limit redraw frequency or chunk uploads per frame. Lower upload limits spread staging work over more frames. Workers mesh up to eight columns ahead of uploads, so a higher limit loads terrain faster at a capped frame rate. |
| Low Latency | On (default) queues one frame for the display instead of two, so input reaches the screen a refresh sooner with VSync. Off lets the CPU prepare a frame while the GPU draws the previous one, which can hold a higher frame rate on slower machines. On Metal it applies only with VSync on; see [Apple GPUs](#apple-gpus-and-metal). |
| Particles, Animations | Reduced drops about half of all particle spawns and ticks the rest at full speed; Off spawns none. Animations Off stops animated texture updates. |
| F3 Performance Panel | Enables the expanded F3 panel and Shift+F3 phase timings. Inspect the same route before and after changing a setting. |

For results that can be compared across machines, use
[the standard benchmark](BENCHMARK.md). It fixes the world, settings, window
and camera path, and writes a JSON record.

Use a fixed route and compare the 1% low and p99 frame time. If mesh latency
climbs while every worker stays busy, try another mesh thread and check whether
the main-thread frame times rise. If chunk uploads dominate spikes, try fewer
uploads per frame. If entity or sky work dominates, compare with Entity Shadows
or Clouds off. If GPU waits dominate with VSync off, try 70% World Resolution
and compare frame time on the same route. At 70%, the world pass shades roughly
49% as many target pixels. Upscaling adds a full-window pass, and CPU simulation
and geometry preparation costs are largely unaffected.

Two alternating 1280×720 release runs per backend timed the world pass and
upscale together on the Ryzen 5 7600X integrated Radeon. Each run used 32
warm-up frames and 128 GPU timestamp samples in the same fixed lake scene.
The scene drew 82,144 opaque and 18,186 translucent triangles at both scales.
Clouds and texture animation were held out of the benchmark.

| Integrated GPU | 100% p95 | 70% p95 |
| --- | ---: | ---: |
| DX12 | 2.43–2.52 ms | 1.64–1.74 ms |
| Vulkan | 2.64–2.68 ms | 1.82–1.83 ms |

Median GPU time fell by roughly one third. This offscreen comparison covers
resolution scaling alone. It excludes gameplay, window presentation and the
preset's other settings.

The sky and the sun and moon take their view rays from the clip position, so
they cover the scaled target exactly as they cover the window.
`world_resolution_keeps_sky` compares 85%, 70% and 55% with
100% for the noon sun and the horizon. The mean channel difference is at most
0.04 on DX12, where deriving the rays from the window size gave 2.5 at 85%.

A second probe on 26 November 2026 timed whole offscreen frames at 2560×1440
(encode, submit and wait for the GPU; 300 samples after 32 warm-up frames, two
rounds) over 81 generated chunks, 86,562 terrain triangles, with Fancy clouds.

| Median frame, DX12 | 100% | 85% | 70% | 55% | 100%, Clouds off |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ryzen 5 7600X integrated Radeon | 3.69 ms | 3.25–3.27 ms | 2.46–2.48 ms | 1.82–1.85 ms | 2.25 ms |
| Radeon RX 6900 XT | 0.28–0.30 ms | 0.28–0.29 ms | 0.26–0.30 ms | 0.31 ms | 0.26–0.27 ms |

World Resolution and Clouds pay off where the GPU is the limit. On the
discrete card this scene costs the same at every scale, within the spread
between rounds, so neither setting raises its frame rate.

## In-game profiling (F3 panel)

F3 keeps Beta's layout on the left and the frame graph at the bottom. Oxide's
performance panel sits on the right, below the memory lines. It is off by
default. Turn on **Video Settings > Performance > F3 Performance Panel** (saved as
`debug_performance`). While it is off, F3 is Beta's layout only, none of the
panel's sampling runs, and Shift+F3 acts like F3. While it is on, Shift+F3 also
opens F3 and adds the main-thread breakdown. Turning the panel off discards its
samples, so turning it back on starts a new window. The panel text is rebuilt every
0.5 s, so the numbers stay readable.

| Line | Kind | Meaning |
| --- | --- | --- |
| FPS | instant + rolling | Frames counted over the last 0.5 s; the average and 1% low cover the rolling window |
| Frame | instant + rolling | The last frame's time; the average and median cover the window |
| min / p99 / max | rolling | Frame-time percentiles over the window (the last 10 s, at most 16,384 frames) |
| CPU | 0.5 s interval | Process CPU time ÷ wall time (100% = one core), and the main thread's share |
| GPU busy | 0.5 s sample | amdgpu's `gpu_busy_percent` (Linux only, matched to the adapter's PCI vendor). Hidden elsewhere |
| Peak memory | cumulative | Peak resident set (Linux `VmHWM`, Windows peak working set) |
| Mesh / Workers | last update + 1 s rate | Dirty mesh revisions, meshes accepted per second, last mesh time, dirty→ready latency, active and configured workers, and loaded chunk array size |
| Terrain | this frame | Terrain draw calls and visible terrain/water triangles |
| Culling | this frame | Visible / drawable sections, octree nodes tested, and branches rejected with the sections under them |
| Greedy | last accepted mesh | Plain-cube faces in the last meshed column and the quads they merged into |
| World | last update + 0.5 s rate | Singleplayer only: per-tick, chunk-loading and lighting time; generated chunks per second and the worker's average time per chunk. Generation that falls back to the game thread is flagged |
| Bound | 0.5 s average | Where the frame time went (see below) |
| Spikes | rolling | Frames over max(2× median, median + 5 ms) in the window, with the slowest phase of the worst one |

The 1% low is 1000 ÷ the mean of the slowest 1% of frames in the window, with
at least one frame. The window is time-based, so it covers the same span at any
frame rate. `FrameMeter::observe` only appends a sample. Sorting for the
percentiles happens only while F3 is open, twice a second, in a reused buffer.

**Phases.** A frame's time runs from one redraw to the next. That covers the
previous redraw's work, which `FrameStats` records, and the update that ran in
between. The phases are `update` (input, network, player; the chunk and
local-world parts are subtracted), `chunks` (invalidation, uploading finished
meshes, worker dispatch), `local world`, `entities`, `particles`, `signs`,
`textures`, `water sort`, `culling`, `sky`, `ui`, `minimap`, `encode`
(command encoding and submit), and the waits `acquire` and `present`. `other`
is frame time no phase measured: the event loop, OS scheduling and any frame
limiter.

**Bound** uses the 0.5 s averages:

- acquire + present > 40% of the frame: the CPU is waiting on the GPU, or on
  VSync when it is on. Turn VSync off to tell the two apart.
- busy main-thread phases > 60%: CPU bound, with the most expensive phase named.
- `other` > 40%: the frame limiter or the event loop is idle.
- otherwise: no single bottleneck.

Yellow lines need attention: 1% low below half the average, p99 above twice the
median, mesh queue over 64 or latency over 500 ms, world generation on the game
thread, phases over a quarter of the frame or peaking above 16 ms. Red marks a 1%
low below 30 fps or a world tick over its 50 ms budget.

**Overhead.** Oxide already took about 12 `Instant::now()` samples per frame;
this adds about 10 more. Terrain draw and triangle counts come from a sum over
the visible chunks during culling. Spike checks and phase totals are a few
dozen float operations, and only run while F3 is open. OS counters (`/proc` or
Win32) are read twice a second, also only while F3 is open. The rest of the
game is unchanged.

**Allocations.** `cargo build --release --features alloc-stats` wraps the
system allocator with relaxed atomic counters. F3 then shows allocations and
bytes per frame. The feature is off by default, because it costs every
allocation two atomic adds.

**GPU timings.** There are no per-pass GPU timings. The OpenGL backend, the
default on Windows and Linux, has no wgpu timestamp queries. `acquire` and
`present` measure the CPU waiting on the GPU instead.

**CSV.** `--frame-log` adds these columns at the end of each row:
`chunk_ms`, `chunk_uploads`, `particles_ms`, `visibility_ms`, `encode_ms`,
`present_ms`, `terrain_draws`, `terrain_triangles`, `water_triangles`,
`local_tick_ms`, `local_ticks`, `local_stream_ms`, `local_light_ms`,
`scene_encode_ms`, `queue_submit_ms`, `cull_nodes`, `cull_branches`,
`cull_skipped_sections`, `greedy_faces` and `greedy_quads`. Existing columns
keep their order.

## Buried terrain meshing

Chunk workers skip common terrain cubes inside a chunk when the six adjacent
blocks already hide all their faces. The check reads block IDs directly from
the snapshot and uses the existing opacity rules. Exposed blocks, special
shapes and chunk boundaries use the regular mesher. A regression test compares
vertex and index bytes against the regular cube path for enclosed stone, an
opening and a glass neighbor.

On the Ryzen 5 7600X, three alternating release runs of the seed-173 fixture
(49 chunks, five samples per run) measured **71.77–72.03 ms** median per rebuild
before the change and **34.53–34.81 ms** after, about **52% less CPU time**.
The fixture runs the mesh builder on one thread. It excludes worker scheduling,
GPU uploads and presentation, so the result measures chunk build throughput
and does not establish an FPS gain on older hardware.

## Chunk meshing and packed chunk vertices

Leaf and grass tints come from 10 octaves of climate noise. The mesher now
evaluates that noise once per column of the chunk being meshed instead of once
per tinted face. Smooth lighting reads a face's centre, four edge samples and
only the diagonals it needs once per face, instead of four samples and two
block lookups for each corner. A test compares every corner with the
per-corner function for flat and smooth lighting.

Opaque chunk geometry is uploaded as a 32-byte vertex instead of the shared
56-byte one: chunk-local positions (the high and low position parts combined),
unchanged UVs, shade and tile, and the 8-bit tint with the mode in the fourth
byte. Each section's integer origin is stored beside its vertices and read as
an instance, as the high position part (see
[shared terrain pages](#shared-terrain-pages--24-november-2026) for where they
live). Chunks with at most 65,536
vertices use 16-bit indices. A test packs every block ID and metadata and
checks exact UVs, tints, modes, shade and tiles. A dense leaf chunk
(43,200 vertices) drops from 2.68 MB to 1.51 MB of upload and VRAM. Water keeps
the shared vertex, because its persistent buffer is sorted globally. Debug
builds also upload the full vertices for the experimental shader-pack pipeline.

On the Ryzen 5 7600X, release builds of the seed-173 fixture with a six-block
leaf canopy over 49 chunks (seven samples) measured:

| Fixture | Before (ms) | Climate per column (ms) | Shared light samples (ms) |
| --- | ---: | ---: | ---: |
| Flat grass, smooth lighting | 38.9 | 33.2 | 31.4 |
| Leaf canopy, smooth lighting | 182 | 134–148 | 112 |
| Leaf canopy, flat lighting | — | 84 | 59 |

## Section meshing and occlusion culling

Columns are meshed and drawn as eight 16-block sections. Dirty tracking keeps
a section mask per column: a block or light change marks the sections within
one block of it, and singleplayer block and light writes record their
positions instead of marking the column and its eight neighbours. Workers mesh
only the masked sections and compute each one's visibility graph. Every frame,
a breadth-first walk from the camera's section skips sections hidden behind
opaque cubes (Minecraft's chunk occlusion graph). Frustum Culling Off also
switches the walk off. Above or below the world the walk is skipped.

Release measurements on the same seed-173 leaf canopy fixture (Ryzen 5 7600X):

| Measurement | Before | After |
| --- | ---: | ---: |
| Remesh for one edit in the canopy, multiplayer (one column) | 2.85 ms | 2.41 ms |
| Remesh for one singleplayer edit (nine columns before) | ~25.6 ms | ~2.4 ms |
| Sections with geometry drawn, camera at the surface (frustum excluded) | 195 | 98 |

The multiplayer saving depends on where the geometry is: this fixture keeps
almost all of it in the sections an edit touches. Water remains one sorted
draw, keyed per section.

Reproduce with `cargo test --release --locked -p oxide-client full_patch_remesh_timing -- --ignored --nocapture --test-threads=1`.

## Greedy meshing and octree culling

**Binary greedy meshing** (`mesh/greedy.rs`). Plain opaque cubes (stone,
dirt, grass, sand, gravel, ores, planks, logs, wool, bricks, netherrack and
similar blocks with fixed per-face textures) are meshed per 16-block section
from bit columns: one `u32` per row along each axis, padded with the
neighbouring blocks across each face, including adjacent chunks. A face is
visible where `cubes & !(opaque >> 1)` (or `<< 1`) is set. Visible faces are
gathered into one 16×16 bit plane per slice and direction. Rows are widened
with bit runs and grown downward while the next row has the same run.

Faces merge only when every face has the same tile, tint bits, mode, U mirroring
and the same light at all four corners. A face whose corners differ (smooth
lighting and ambient occlusion gradients) stays a single quad with its own
corner light, so shading is unchanged. Merged quads use UVs 0..size. The
terrain shader's atlas branch repeats the tile per block (`fract` above 1),
and unit faces keep their 0..1 clamp. Leaves, glass, ice, water, chests,
slabs, stairs, plants and every special shape keep the per-block path. A
plain cube beside one of them still shows the face between them. Faces never
merge across a section or chunk.

**Watertight edges.** A merged edge that passes another face's corner is a
T-junction. The GPU rasterizes the two sides of it differently and can leave
single-pixel cracks showing the sky; a first version without splitting
showed some in a GPU capture. Rectangles are therefore collected per column
and emitted after the column's other geometry. Each edge gets a vertex wherever
another vertex of the column lies on it, and at every block step on a section
or chunk face, because the neighbouring section is meshed separately. The
outline is triangulated with every vertex: as a fan from a corner whose two
edges are whole, as a strip between two split opposite edges, or as a fan from
the centre when three or four edges are split.

**Fog.** Terrain fog now uses the camera distance computed per fragment
instead of interpolating the per-vertex distance. Distance is not linear
across a quad, so a long quad would otherwise fog differently from the unit
faces beside it. Entities and other passes are unchanged.

Debug builds turn merging off while a shader pack's terrain is active, because
packs sample atlas coordinates that cannot repeat a tile.

**Tests.** Merged rectangles, as plain quads, are split back into unit faces
and must match the per-block output exactly: position, UV, tint, light, mode
and tile bits. The emitted meshes must also show the same tile, light, tint,
mode and texel in every block cell, and have no T-junctions. The scenes are
fuzzed with random light and cover smooth and flat lighting, Fast leaves,
every candidate block and metadata, snowy grass, transparent and unloaded
neighbours, section boundaries and seed-173 Beta terrain. A GPU test,
`greedy_terrain_matches_per_block_pixels`, renders five views of Beta terrain
both ways. It requires no pixel to gain or lose terrain against the sky, and
the per-block view moved by 0.0001 blocks must change at least as many pixels
as merging does: 285–4,431 against 35–339. The rest are texel choices at texel
edges.

Release, one thread, seed-173 Beta terrain from `generation::Generator` (49
chunks with caves and column skylight), seven runs each (Ryzen 5 3600):

| Lighting | Per-block | Greedy | Opaque triangles | Vertices | Upload bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Smooth | 126.8 ms | 106.2 ms (−16%) | 408,708 → 263,124 (−36%) | −47% | 28.7 → 15.4 MB (−46%) |
| Flat | 84.6 ms | 68.3 ms (−19%) | 408,708 → 253,856 (−38%) | −50% | 28.7 → 14.8 MB (−49%) |

The 196,996 plain-cube faces became 78,145 rectangles with smooth lighting and
73,030 with flat lighting. Unsplit, those rectangles would have cut triangles
by 58%; the edge splitting that keeps them crack-free costs the difference.
Most of the remaining smooth-lighting time is per-face light sampling, which
merging does not remove.

**Octree culling** (`render_scene/octree.rs`). Drawable sections are leaves of a
sparse octree over section coordinates; roots cover 16×16×16 sections and node
bounds are the union of their children's mesh bounds. Sections are inserted,
refitted and removed as meshes upload or unload, so the tree is never rebuilt.
Traversal carries a frustum plane mask and a render-distance flag. A node
wholly inside a plane, or within the distance, skips that test for its
subtree, and a node outside either drops its branch. Branch decisions use a
0.05 margin, and leaves use the old per-section test exactly. Tests compare
the visible set against that test for 1,800 random views. Between views they
apply streaming-style unloads, remeshes and far loads. The section walk then
removes occluded sections as before.

Release, 33×33 columns × 8 sections (8,712, Far distance), 512 random views,
same machine:

| | Per-section loop | Octree |
| --- | ---: | ---: |
| Time per view | 117.1 µs | 41.5 µs (−65%) |
| Bounds tests per view | 8,712 | 2,680 |
| Visible sections | 1,739 | 1,739 |

Building the octree for all 8,712 sections took 3.1 ms. In play, sections are
added one at a time as meshes arrive. Draw calls are unchanged: one per
visible section, which the OpenGL backend needs without multi-draw indirect.

Reproduce:

```bash
cargo test --release --locked -p oxide-client mesh::greedy::tests::meshing_benchmark -- --ignored --nocapture --test-threads=1
```

```bash
cargo test --release --locked -p oxide-client render_scene::octree::tests::culling_benchmark -- --ignored --nocapture --test-threads=1
```

## Apple GPUs and Metal

Apple GPUs remove hidden fragments before shading, but not for a pipeline whose
fragment shader can `discard`. The chunk shader alpha-tests every face, so
every hidden layer of terrain was shaded. Each section's triangles are now
ordered at packing time (`PackedChunk`): faces in modes 0-2 on atlas tiles with
no texel below the alpha threshold come first and draw with `fs_chunk_opaque`,
which has no `discard`. The remainder (leaves, glass, plants, torches, rails,
signs, atlas-UV models) draws afterwards with the alpha-tested pipeline. The
tile set comes from the loaded atlas (`Atlas::opaque_tiles`) and is refreshed
before a texture-pack remesh. Portal, fire, liquid and pack-animated tiles
always stay alpha-tested. Until an atlas is loaded the set is empty, which is
the previous behaviour.

`renderer::tests::terrain::opaque_pipeline_matches_alpha_test` renders
generated terrain with glass, leaves, a torch, a dandelion, a sapling, cobweb,
cactus, fence, wheat, rail, grass sides and ores from two views, with and
without the split. The captures are identical.

Metal turns `desired_maximum_frame_latency` into the layer's drawable count.
A windowed `CAMetalLayer` gets about one drawable back per display refresh, so
Low Latency's two drawables capped an uncapped 120 Hz window near 240 FPS (three
allow about 360). On Metal, Low Latency now applies only with VSync on.

Measurements: M1 Pro, 120 Hz built-in display, release build, 1280x800 window
(2560x1600 drawable), VSync off, standing at spawn on a local Beta 1.7.3 server
with view distance 10 (267 visible sections), median of the last 12 s of a 25 s
run, runs alternated.

| Build | Low Latency off | Low Latency on (default) |
| --- | ---: | ---: |
| Before | 204–205 FPS | 163–178 FPS |
| After | 306–330 FPS | 325–330 FPS |

At 854x480 (the C++ port's window), both reach the ~355 FPS drawable limit.
With terrain skipped entirely, a 1280x800 window also reached ~340 FPS, so
terrain fragment work was the limit. Two ways of drawing the hand, overlays and
HUD inside the world pass (a full-screen depth-reset draw, or one shared pass)
were measured and dropped: the first lost about 10% in game and the second
changed nothing measurable.

## Vulkan and OpenGL hitch recovery

Windows release traces showed waits inside Vulkan surface acquisition and
OpenGL presentation. On the RX 6900 XT, Vulkan acquisition reached 16.7 ms
in a traced flat-world run. OpenGL presentation repeatedly took about
10–12 ms during the flat-world walk. A separate 33.9 ms Vulkan frame interval
included a 31.1 ms game-thread update. Preferring Vulkan Mailbox with VSync
off gave mixed results across the flat and dense routes, so the experiment
was removed.

### Vulkan chunk-buffer allocation

The large game update recurred while streaming terrain at the same chunk
boundary. An opaque vertex buffer allocation took 31.9 ms. Staging its
contents took 0.05 ms. Reusing unloaded chunk buffers within an 8 MiB cache
still hit the stall. The client now requests wgpu's `MemoryUsage` hint,
reducing the allocator's device-local block range from 128–256 MiB
to 8–64 MiB. DX12 uses the same allocator block sizes and showed the same
stall (a 27.6 ms chunk phase in multiplayer, which with VSync on at 240 Hz
missed refreshes), so the hint applies to every backend.

Two uncapped Windows release walks per allocator used the same dense world,
RX 6900 XT and 960×720 window with VSync off.

| Metric | Default allocator (ms) | Smaller allocation blocks (ms) |
| --- | ---: | ---: |
| Worst game update at the chunk boundary | 31.0–47.0 | 3.6–4.1 |
| Worst frame interval during the walk | 33.9–49.5 | 17.8–21.4 |
| p99 frame interval during the walk | 6.1–6.5 | 5.9–6.1 |

In the final release build, the boundary update peaked at 3.4 ms with VSync
off and 3.8 ms with VSync on. The longest walk frames were 20.9 and 20.6 ms,
respectively. Vulkan surface acquisition still reached 16.3 ms with VSync off.

### Native singleplayer catch-up

Native singleplayer can compound a stall by running several due world ticks
in one event-loop update. The client now runs due ticks in order and yields
to the event loop after a 4 ms soft tick budget. A tick is atomic and can
exceed the budget. After a long stall, the client retains up to 500 ms of
pending deadlines.

Five isolated process suspensions per build and backend injected a 300 ms
pause while facing about 200 sheep in a native world. At 960×720 with VSync
off and no software cap, these were the largest game update durations in
the first eight redraw samples after each pause, omitting timing samples
that included the injected pause itself.

| Backend | Baseline peak range (ms) | Budgeted peak range (ms) |
| --- | ---: | ---: |
| Vulkan | 17.73–23.01 | 6.75–8.14 |
| OpenGL | 19.27–23.43 | 6.98–8.51 |

The longest subsequent frame intervals in those recovery windows increased
from 6.5–8.3 to 9.7–10.6 ms on Vulkan and from 10.9–12.8 to 13.2–14.7 ms
on OpenGL. Catch-up work is spread over several draws. Ordinary 60 FPS capped
walking did not show a consistent tail improvement in the sampled pair.
Acquisition and presentation waits still occurred with VSync on and off.
The longest OpenGL walk frame in these runs was 21.5 ms with VSync on.
These runs cover one GPU and driver.

`--frame-log` separates command encoding (`scene_encode_ms`) from queue submission
(`queue_submit_ms`). These timings complement `present_ms` and `surface_acquire_ms`.
Host times can include waiting for the driver.
The route CSVs and timing traces are in `.local/performance/spike-audit/`.

## Fancy water and glass depth prepass

Fancy water and glass used the general terrain shaders twice. The first draw
only writes depth, yet its vertex shader resolved terrain lighting and its
fragment shader ran the material and fog paths. The depth draw now transforms
positions, extracts the atlas tile from packed vertices, and checks texture
alpha. It shares the atlas sampling functions with the color draw, including
the wrapping of flowing water.

A 1280×720 release fixture drew 82,144 opaque triangles and 18,186 translucent
triangles on the Ryzen 5 7600X's integrated Radeon. Two alternating runs per
build used 32 warm-up frames and 128 GPU timestamp samples per run. A second
view used the same camera and terrain without water.

| View | Backend | Before p95 (ms) | After p95 (ms) |
| --- | --- | ---: | ---: |
| Lake | DX12 | 3.001–3.021 | 2.396–2.623 |
| Lake | Vulkan | 2.854–2.888 | 2.585–2.682 |
| Dry terrain | DX12 | 1.195–1.197 | 1.190–1.197 |
| Dry terrain | Vulkan | 1.249–1.252 | 1.238–1.248 |

Before-and-after captures matched exactly on integrated DX12, integrated
Vulkan, and discrete OpenGL for both views. The OpenGL GPU timing ranges
overlapped. GPU tests on all three backends also checked that each translucent
material lets rear water show through holes after decoding a packed atlas tile.
The measurements cover native GPU rendering in a fixed scene
with texture animation and clouds held out of the comparison. Window
presentation and gameplay frame pacing are outside the timed region.
Local captures, timing logs and the probe are in
`.local/translucent-depth-check/`.

The release build and 445 workspace tests passed. The DX12 renderer suite
passed 61 tests. The optional PureBDCraft test hit the same asset-size
assertion in both builds, before renderer creation. The installed pack
provided a 2048×2048 painting sheet where the fixture expects 4096×4096.

## Sky darkening without remeshing

Beta's sky darkening steps from 0 to 11 across each dusk and back at dawn. It
also changes as rain and thunder fade. Terrain previously baked the darkened
light into vertex shade, so each step marked every loaded chunk dirty. A
441-chunk area, a Beta server's default view distance of 10, took about 700 ms
of single-threaded meshing per step on a Ryzen 5 7600X. Each step re-uploaded
about 97 MB of meshes through the two-chunk-per-frame budget. Mesh workers are
half the CPU threads, capped at four, so dual-core machines meshed on one
worker. Lighting lagged behind the sky until the remesh finished.

Terrain vertices now keep each light sample's stored block and sky nibbles.
GPU-lit vertices store up to four samples. Atlas tiles fit in the low 8 bits of
`tile`, so the upper 24 bits hold three samples. A negative `shade` holds the
face factor and the fourth sample. The vertex stays 56 bytes. The shader applies
`max(block, sky - darkening)` with integers. It then reads an R32Float table
that holds `factor * average(brightness)` for every combination of four levels
and four factors. The CPU computes that table with the same expression and
order as the old bake. It is rewritten only when the dimension changes. A
darkness change now remeshes only chunks with sign models, which still bake
light into tint, plus any job already meshing the old value.

Release captures of a fixed 49-chunk scene with water and a torch matched the
previous renderer byte for byte on DX12, Vulkan and OpenGL. The scene covered
day, darkness 4, 8 and 11, flat lighting, rain and the Nether. Water animation
was frozen, because animation timing varies between runs even for one build.
`sky_darkening_matches_baked_light` compares shader lighting with
CPU-baked copies on all three backends. Unit tests check every table entry
against the CPU formula and prove that meshes are identical at darkness 0 and 11.

The steady-state cost of the lookup was measured on the integrated Radeon. Each
build ran three alternating 1280×720 runs.

| View | Backend | Before GPU p50 (ms) | After GPU p50 (ms) |
| --- | --- | ---: | ---: |
| Wall | DX12 | 0.962–0.989 | 0.990–1.016 |
| Wall | Vulkan | 1.037–1.062 | 1.063–1.076 |
| Terrain and water | DX12 | 1.195–1.198 | 1.217–1.229 |
| Terrain and water | Vulkan | 1.246–1.252 | 1.285–1.295 |
| Open sky | DX12 | 0.386 | 0.385–0.386 |
| Open sky | Vulkan | 0.449–0.454 | 0.448–0.455 |

The lookup adds about 2–3% to terrain GPU time on this iGPU. An extra 4-byte
vertex field cost about 8%, so the light reuses existing vertex bits. Live dusk
frame-time traces on older machines remain unmeasured. Logs and captures are
in `.local/dusk-remesh/` and `.local/sky-depth-check/`.

## Sky shading behind opaque terrain

The native renderer previously shaded the sky across the entire viewport and
ran a fullscreen sun/moon shader before submitting opaque terrain. Every pixel
covered by a solid wall discarded that work. Opaque terrain now fills the
reversed-depth buffer first. The sky, sunrise, sun, moon, and stars then draw at
a reversed depth of 1e-5 with a greater-or-equal test, so they appear only where
the depth is still cleared. That depth lies beyond all terrain, which ends near
256 blocks, while 1e-5 corresponds to about 967 blocks. The pass still draws the
sky before entities, water, and clouds so those layers can blend with it.

An earlier version placed the sky exactly at depth zero and required an equal
test. OpenGL remaps clip-space depth, so clipped sunrise and star triangles
landed a rounding error away from zero. That version drew only 6,656 of the
35,736 sunrise-fan pixels and 213 of the 1,052 star pixels in the GPU tests.
`sun_moon_and_sunrise_render` and `clouds_and_stars_render` now assert the full
coverage. The fixed sunrise, noon and midnight captures match the unmodified
renderer exactly on OpenGL and Vulkan.

GPU timestamps cover the native render pass at 1280×720 on the Ryzen 5 7600X's
integrated Radeon, using release builds. Each of two alternating runs per
implementation used 32 warm-up frames and 128 timed frames. The wall fills the
viewport. The surface view includes terrain and water. The upward view contains
only sky. The probe fixes the camera and omits moving clouds, window presentation,
and gameplay.

| View | Backend | Baseline GPU p95 (ms) | Optimized GPU p95 (ms) |
| --- | --- | ---: | ---: |
| Wall | DX12 | 1.289–1.297 | 0.988–0.989 |
| Wall | Vulkan | 1.454–1.458 | 1.072–1.074 |
| Terrain and water | DX12 | 1.369–1.374 | 1.216–1.219 |
| Terrain and water | Vulkan | 1.466–1.476 | 1.279–1.285 |
| Open sky | DX12 | 0.395 | 0.394–0.395 |
| Open sky | Vulkan | 0.463–0.466 | 0.464–0.465 |

The integrated-GPU captures matched the baseline. Water in the Vulkan
terrain-and-water view varied between runs of both builds. Discrete RX 6900 XT
samples on DX12 and OpenGL had variable sub-millisecond tails. OpenGL on Windows
exposes only the discrete adapter, so the integrated Radeon has no OpenGL row. On
the discrete GPU, OpenGL p95 was 0.161–0.211 ms against 0.207–0.208 ms for the
wall and 0.216 ms against 0.235–0.238 ms for terrain and water. Open sky measured
0.080–0.081 ms against 0.072–0.073 ms, because the sky now draws after terrain.
OpenGL captures matched the baseline byte for byte. The `renderer::tests` GPU
suite passes on DX12 and Vulkan. On
OpenGL, `entity_lighting_captures` fails its
world-space versus camera-relative entity comparison. The unmodified renderer
fails it the same way. These measurements cover GPU execution on one Windows
system. Live frame rates on other machines remain unmeasured. Logs and captures
are in `.local/sky-depth-check/`.

## November 2026 release audit

The largest measured renderer cost in the dense singleplayer fixture was CPU
preparation of visible animated entities. Each cuboid now transforms eight
shared corners before expanding them into faces with their own UVs and lighting.
Normal entity batches also skip copying the index list when there are no
additive glow triangles to extract. Model poses, flat face lighting and vertex
and index formats remain the same.

Water sorting now moves an eight-byte key per visible triangle. The high bits
order farthest first and the low bits preserve the previous order at equal
distances. The triangle index triplets stay in separate scratch storage until
the final gather. Walking still uploads the same sorted indices and zero
water vertices.

Native lighting recomputation now reuses stack storage for the current column,
block IDs and four neighboring light columns, replacing six temporary vectors
per column. Only sky updates scan for the
column height. Recompute order, boundary clamping, and queued propagation
are unchanged. The controlled release fixture drained identical block and sky
queues 32 times per implementation in alternating order and compared both light arrays
byte for byte. Median/p95 drain time was **27.109/41.015 ms** before and
**12.720/13.788 ms** after. This fixture covers full-height columns, including
Y=0 and Y=127. Its total is a queue-drain measurement across many updates.

### Windowed gameplay

Windows 11, Ryzen 5 7600X, Radeon RX 6900 XT, AMD driver 32.0.21045.29003,
31.1 GiB visible RAM. Baseline was revision `7af72c4`. Both clients were built
with Rust 1.97.1 and `cargo build --release --locked -p oxide-client`. The
960×720 runs used default Beta textures, Fancy graphics, Smooth Lighting, Normal
view distance, mute, VSync off and an uncapped frame limit. Shaders and stereo
were off. Each run got a fresh copy of the same seed-173 McRegion fixture in a
disposable settings directory. The route started stationary, then held W for six
seconds on the causeway past fenced sheep, glass and large pools. Position and
visible-entity counts were checked in the CSV. Timings are from the inner
sections of each route, excluding input transitions.

| Backend, dense native walk | FPS | Frame median, p95, p99 (ms) | Entity CPU median, p95 (ms) |
| --- | ---: | --- | --- |
| DX12 baseline | 326 | 2.807, 5.849, 8.275 | 1.905, 2.292 |
| DX12 optimized | 470 | 1.884, 2.993, 5.380 | 1.319, 1.808 |
| Vulkan baseline | 343 | 2.607, 5.451, 6.959 | 1.696, 2.178 |
| Vulkan optimized | 401 | 2.258, 4.770, 5.788 | 1.403, 1.825 |
| OpenGL baseline | 196 | 4.964, 7.539, 8.656 | 2.182, 2.649 |
| OpenGL optimized | 203 | 4.678, 8.641, 10.040 | 1.945, 2.330 |

The entity timers include model, label and shadow preparation and GPU staging
on the main thread. The renderer still uploads animated vertices and indices
every frame. In the DX12 walk that was 2.88 → 2.89 MiB per frame at the median
with approximately 170 visible sheep. The process used 1.41 → 1.38 CPU cores
on average and a 293 → 316 MiB median Windows working set. Vulkan used
247 → 246 MiB and OpenGL 221 → 220 MiB. The DX12 working set rose in the
uncapped walk. Driver staging, resident GPU memory and heap
allocation rates were outside the process working-set measurement.

DX12 walking chunk dirty-to-ready latency was 15.5/48.4 → 11.1/30.0 ms
median/p95, over 1,009 and 1,072 accepted meshes, respectively. Capture
samples the most recent accepted mesh per frame, so it can miss a completion
when two are accepted together. The fixture's world simulation and completion
counts vary across runs, and the route cannot attribute that difference solely
to the lighting change. Surface acquisition was below 0.02 ms at p99 in
this DX12 pair. The OpenGL walk showed better median entity preparation
with a worse frame-time tail in this pair. In the reverse-order OpenGL repeat,
walking p95/p99 were 7.775/13.891 ms before and 6.790/8.224 ms after. The
large tails varied between runs.
The second DX12 walking pair measured a 3.944 → 2.916 ms p95 and a
1.550 → 1.307 ms median for entity preparation.

### Frame pacing

With a 60 FPS software cap and VSync off, two DX12 walks with the retained
scheduler averaged 55.5 and 55.9 FPS, with 20.474 and 20.166 ms p95 frame
intervals. The capped title screen averaged 58.8 FPS and about half a CPU
core. It used about one full core in the uncapped DX12 sample. A deadline
experiment anchored redraws to their previous target time so small oversleeps
would stop accumulating. It averaged 60.0 FPS in both matched walks, while
the standard deviation of frame intervals grew from 1.36–1.46 ms to
2.52–2.71 ms over the same walking coordinates. Recovering time after a delay
created shorter frames, so the experiment was reverted.

Both builds captured a rapid-turn segment on the capped DX12 route. With
the retained scheduler that segment averaged 57.0–57.2 FPS and measured
20.3 ms p95 across two runs. The VSync-on pair landed in different terrain
states, so the effect of combining VSync and the software cap remains open.

### Controlled water preparation

Two alternating release pairs per backend ran the existing 81-chunk water
fixture, with 32 walking samples per run. These values include GPU buffer
staging on the CPU. They exclude drawing, GPU execution and presentation.

| Backend | Baseline median / p95 range (ms) | Optimized median / p95 range (ms) |
| --- | ---: | ---: |
| DX12 | 0.255–0.259 / 0.269–0.287 | 0.125–0.129 / 0.134–0.147 |
| Vulkan | 0.264–0.266 / 0.292–0.296 | 0.140–0.189 / 0.180–0.236 |
| OpenGL | 0.336–0.361 / 0.433–0.662 | 0.198 / 0.217–0.227 |

All six comparisons drew 24 opaque chunks in the final view, sorted 12,640
triangles and staged 151,680 index bytes without replacing the persistent
vertex buffer. The water and entity pixel comparisons passed on all three
backends.

### Live loopback multiplayer

A disposable Java Beta 1.7.3 server streamed ordinary seed-173 terrain to the
windowed DX12 client. The baseline walking trace moved about 27 blocks and
measured 0.368/0.807/1.363 ms median/p95/p99 per redraw interval. A separate
optimized run moved about nine blocks before terrain stopped the player. It
measured 0.481/2.146/4.471 ms with a 34.7 ms worst interval. The independent
spawns and terrain paths make these workload samples unsuitable for an A/B
speedup. During their walks the worker queue accepted 3,750 and 3,537 mesh
revisions. The values include remeshing for updates to already loaded chunks.
Dirty-to-ready p95 in the two samples was 40.5 and 65.5 ms. Public-server routes
with real network latency and player activity remain unmeasured.

Both builds also walked about 35 blocks across chunk boundaries on a flat
McRegion map served by Java. The baseline and optimized builds accepted 78
and 117 meshes. Their median/p95/p99 intervals were 0.304/0.629/0.913 ms and
0.301/0.597/0.888 ms. This verifies continued streaming during ordinary
movement on the isolated server.

### Original Java comparison

The original client JAR (SHA-1 `43db9b498cb67058d2e12d394e6507722e71bb45`)
ran on 64-bit Temurin 8u432 with LWJGL 2.9.4 and OpenGL. A local Java agent
requested a 960×720 viewport and logged intervals at `Display.update`. Both
title screens used the default texture pack and uncapped rendering. Java used
2.56 CPU cores and a 304 MiB working set. The optimized Oxide OpenGL title
used 1.77 cores and 132 MiB. Its redraw intervals were longer in this sample.
The title screens use different rendering paths and content.

| Title screen | FPS | Median, p95, p99 (ms) |
| --- | ---: | ---: |
| Java Beta 1.7.3 | 6,174 | 0.150, 0.280, 0.386 |
| Oxide OpenGL | 1,317 | 0.724, 0.928, 1.569 |

The stationary world comparison used copies of the same dense McRegion save
with corrected negative-coordinate entity placement, a 960×720 viewport,
Normal distance, Fancy graphics, ambient occlusion, the default texture pack,
and uncapped OpenGL. Each client faced the sheep pens from the same initial
coordinates. The windows sampled about four seconds after entering the world.
Oxide was still building chunks during these samples. Its baseline and
optimized runs accepted 471 and 845 meshes and showed 204 and 207 entities,
respectively. The engines' local simulation and terrain workloads diverged
after load.

| Dense stationary OpenGL | FPS | Median, p95, p99 (ms) | CPU cores | Process working set (MiB) |
| --- | ---: | ---: | ---: | ---: |
| Java Beta 1.7.3 | 490 | 1.940, 2.915, 3.483 | 1.81 | 353 |
| Oxide baseline | 245 | 3.705, 7.322, 7.984 | 1.38 | 181 |
| Oxide optimized | 185 | 4.962, 8.518, 13.026 | 1.66 | 225 |

Java was faster in this stationary comparison. Oxide's optimized run also
had slower intervals than its baseline while processing more mesh completions.
Matched walking with Java and steady-state measurements after streaming
settles remain open.

### Controlled GPU execution

An isolated release probe used GPU timestamps around the native render passes
in an offscreen 960×720 view of generated terrain and water. It drew 25 of 81
opaque chunks (54,668 triangles) and 5,032 translucent triangles, submitted
again in Fancy water's depth pass. Shaders, stereo, the window surface,
gameplay, and per-frame uploads were outside this timed region. Twelve warm-up
frames preceded 32 samples. CPU encoding includes encoder creation and
finishing, and CPU submission measures the submit call. The query readback
wait ran after the batch, outside all three columns.

| Adapter and backend | GPU median / p95 (ms) | Encode CPU median (ms) | Submit CPU median (ms) |
| --- | ---: | ---: | ---: |
| RX 6900 XT DX12 | 0.268 / 0.289 | 0.056 | 0.027 |
| RX 6900 XT Vulkan | 0.254 / 0.259 | 0.042 | 0.019 |
| RX 6900 XT OpenGL | 0.221 / 0.241 | 0.028 | 0.117 |
| Ryzen 7600X Radeon iGPU DX12 | 1.194 / 1.217 | 0.384 | 0.066 |
| Ryzen 7600X Radeon iGPU Vulkan | 1.281 / 1.304 | 0.363 | 0.033 |

Only the discrete adapter was exposed to the headless OpenGL probe. The iGPU
runs used a temporary adapter selection in the test build. They show a
several-fold GPU execution difference on this terrain fixture. Windowed
timings on older laptops, live GPU timestamps and GPU residency counters
remain unavailable. The entity, water and lighting changes reduce CPU work.
Their current draw counts and submitted geometry give no basis to claim lower
GPU execution time.

### Remaining costs

| Area | Finding |
| --- | --- |
| Terrain and streaming | Each visible opaque chunk still binds its reusable vertex and index buffers and issues a draw. Mesh workers retain at most nine chunk snapshots per job. Dirty snapshots can force copy-on-write when lighting or block updates arrive. Sky darkening is applied in the terrain shader; only chunks with sign models remesh at a threshold change (see [Sky darkening without remeshing](#sky-darkening-without-remeshing)). Several hundred meshes completed during short walks in the native fixture, where lighting, terrain installation and simulation share the render thread. |
| Geometry and bandwidth | Release terrain and entity vertices are 56 bytes each, with 32-bit indices. Visible animated models still regenerate and stage the whole mesh. Terrain already uses indexed quads and persistent per-chunk buffers. Compact vertex layouts or animation transforms on the GPU need pixel, memory and integrated-GPU evidence. |
| GPU passes | Native opaque terrain, entities, translucent surfaces and clouds share the world pass. Fancy water and clouds keep their depth prepasses. Hand, overlays and HUD use separate passes where their depth or blend rules require it. The default path draws directly to the surface. Shader packs and stereo add different work and were disabled for these routes. |
| Frame scheduling | Hidden and zero-size windows retain the existing 50 ms session-service deadline without redraws. Native chunks have separate streaming and upload budgets. A packet, chunk upload or lighting box can still run as an indivisible operation; their costs can land together in one frame. |
| Network | Packet reads and decompression run on I/O threads. The window thread applies packets within the existing soft 2 ms/256-packet budget. `update_cpu_ms` also includes gameplay and stream service, so a spike in that column cannot be attributed exclusively to packets. |

The archive under `.local/performance/nov-audit/` holds the raw CSVs, process
working-set and CPU samples, route settings, generated fixture definition, and
logs. The portable route procedure is to build both revisions in release mode,
copy the same save for each run, start with `--frame-log`, and compare equal
stationary and walking intervals using the coordinates to verify the route.
The route reports inverse mean frame interval as FPS and uses nearest-rank
percentiles. It samples process CPU as CPU seconds per elapsed second and
working set as resident process pages. The timing and pixel fixtures can be
run without a save.

### Verification

- Locked release build succeeded. Workspace/all-target tests passed 443 with
  94 ignored. The DX12 renderer suite passed 61 GPU checks.
- Focused water and entity pixel checks passed on DX12, Vulkan and OpenGL.
  A direct baseline/candidate DX12 capture comparison also matched every
  pixel in the frozen-background sheep animation and occlusion captures.
  Four captures with moving clouds differed by 7–17 sky pixels each.
  The native lighting probe verified byte-identical sky-light and block-light
  arrays in every pair.
- The isolated Java server grounded-player and entity-stream check passed.
  Its scripted flight check, which starts with a 10-block rise, was rejected
  for moving too quickly by the original server in both baseline and optimized
  builds.
- Workspace formatting and strict Clippy still report existing issues. See
  `delivery-fmt.log` and `delivery-clippy.log` in the local audit archive.

```powershell
cargo test --release --locked -p oxide-client dense_world_walking_service_timing -- --ignored --nocapture --test-threads=1
cargo test --locked -p oxide-client renderer::tests -- --ignored --nocapture --test-threads=1
```

## Resident cloud geometry

Fast and Fancy clouds keep one mesh on the GPU. Camera movement, cloud drift,
height offsets and weather color update through uniforms. The renderer stages a
new mesh when the mode changes, when a Fancy cloud texture changes dimensions,
or when the camera crosses a height boundary that changes which cloud faces
draw. Fancy clouds keep the native texture pack's side-wall spacing.

`--frame-log` adds `cloud_mesh_upload_bytes`. It counts staged cloud vertices
and indices and stays at zero across frames with unchanged cloud topology.
`atmosphere_ms` still includes sky setup and CPU staging. For an Oxide/Java or
backend comparison, keep resolution, view distance, cloud mode, texture pack,
VSync and frame cap matched and follow the same route.

Two paired 640×480 uncapped Windows release previews on the Radeon RX 6900 XT
(DX12) measured p95 atmosphere preparation of 0.041–0.045 ms before caching and
0.004 ms after. Full-frame p95 was 0.736–0.951 ms before and 0.642–0.664 ms after
in this preview. The first Fancy cloud frame staged 199,392 cloud mesh bytes,
with zero on subsequent frames. Each run sampled 1.6 seconds after a 400 ms
warm-up after the first frame.

The cloud pixel fixture matched the CPU-baked geometry on DX12, Vulkan and
OpenGL, including both cloud modes and HD side walls. Older laptops and live
multiplayer routes still need matched frame-time measurements.

## November 2026 client optimization

- A zero-size or fully occluded window stops scheduling frame deadlines. An
  active session continues servicing the game and network on a 50 ms
  deadline. Connection, save, import, server-list and appearance-cache workers
  can wake the window event loop on completion.
- The window builds and uploads one composed UI batch per frame. World effects
  share one vertex upload across the crack and regular-effect passes, and
  nametag index ordering reuses scratch space. Flowing water and lava generate
  their shared animated tile pixels once per animation step.
- Opaque drawing and statistics reuse the same ordered visibility list. Water
  reuses its visibility storage and retains far-to-near triangle ordering.
  Anaglyph allocates eye textures when enabled and releases them when disabled.
  Resizing an active stereo scene reuses the composite pipeline.
- Native singleplayer sends routine saves and chunk reads through one bounded
  I/O worker. Streaming retains the desired load order between chunk crossings.
  Chunk-local indexes keep sign and portal lookups scoped to the affected
  chunks. Unchanged block packets share existing mesh snapshots, and collision
  probes return up to two shapes from fixed-capacity storage.
- The frame CSV separates texture animation from water preparation and adds
  UI composition/staging time and bytes, minimap time, atmosphere preparation
  time, and surface acquisition time. These are CPU-side measurements.

Release builds before and after these changes were run on Linux with Xvfb,
Vulkan llvmpipe and a 640×480 window. CPU usage is normalized to one core and
sampled over four seconds after another window fully covered the client.

| Covered window | Before | After |
| --- | ---: | ---: |
| Main menu, uncapped | 99.99% | 0.00% |
| Main menu, 60 FPS cap | 99.74% | 0.00% |
| Loopback multiplayer, uncapped | 100.24% | 0.25% |
| Loopback multiplayer, 60 FPS cap | 100.24% | 0.00% |

The connection sent 3,368 bytes in each four-second multiplayer sample,
and drawing resumed in all four scenarios. An Openbox minimize and restore
also resumed drawing. A focused RTX 3050 Vulkan run of the 81-chunk water
fixture measured 0.530 ms median and 0.586 ms p95 for walking water preparation,
with 151,680 index bytes and zero vertex bytes staged for the final view. Full
frame times on a live multiplayer route and portal-transition latency remain
unmeasured. Global sky darkening no longer invalidates chunk meshes; see
[Sky darkening without remeshing](#sky-darkening-without-remeshing).

## Standard benchmark profile — 24 November 2026

Machine: Ryzen 5 3600, RTX 3050 (NVIDIA 580.178.04, Vulkan), 32 GB, Linux Mint
22, `spawn-orbit` v1 at 1280×720. The reported record averaged 520.8 FPS with a
153.5 FPS 1% low.

**Where the time went.** The frame is bound by the main thread, not the GPU:
the main thread was busy 97.8% of the wall time, `gpu_wait_share` was 3.4%, and
`nvidia-smi` sampled the GPU at 66% busy (50–84%) at full P0 clocks. The GPU
needs roughly 1.2 ms a frame, so CPU savings raise the frame rate until about
800 FPS on this machine. VSync was off, presentation was Immediate and the CPU
boosted normally, so configuration did not cap the result. Other desktop load
(compositor, a torrent client, browser video decode) adds run-to-run spread.

A `--frame-log` run split the frames into three kinds. Each CSV row pairs the
interval that ends at a redraw with the draw work done after it, so draw-side
columns belong to the next row's interval.

| Frames | Share of frames | Share of time | Mean interval | Extra work |
| --- | ---: | ---: | ---: | --- |
| Plain | 79.9% | 63.0% | 1.45 ms | encode 0.80 ms, culling 0.36 ms |
| Water re-sorted | 16.4% | 26.7% | 2.98 ms | water preparation 1.27 ms |
| World tick (20 Hz) | 2.8% | 7.4% | 4.79 ms | local tick 3.20 ms |

318 of the 326 slowest 1% of frames contained a world tick, and 266 of them also
re-sorted water. The camera never moves in this scenario, but turning changes
which water sections are in view, and every change re-sorted all ~56,000
visible water triangles.

A temporary timing build broke the phases down further (per frame unless noted):

| Phase | Step | Time |
| --- | --- | ---: |
| Encode | `CommandEncoder::finish` (wgpu validates and records ~900 terrain draws) | 0.465 ms |
| Encode | recording the terrain loop, two section map lookups each | 0.240 ms |
| Encode | queue submission | 0.086 ms |
| Culling | section walk: 1,225 graph lookups and 2,135 frustum tests | 0.151 ms |
| Culling | octree visit and per-section filtering | 0.146 ms |
| Culling | triangle count for statistics, one more lookup per section | 0.045 ms |
| Water | key sort, per re-sort | 0.883 ms |
| Water | key building, per re-sort | 0.237 ms |
| World tick | random block ticks, per tick (91% of the tick) | 2.84 ms |

**Changes.** Each leaves its output identical:

- Water keys are sorted by a stable radix sort on their distance bits. The
  keys were generated in triangle order, so the result is the full key sort.
- The section walk copies each row of column graphs from one ordered range
  instead of looking up every column. Culling counts the visible triangles
  while it already holds each mesh, and encoding looks each visible section up
  once for both terrain pipelines.
- Random ticks read block ids from one borrow of the chunk until they reach a
  block that ticks (`Block.tickOnLoad`). Nothing writes between those reads,
  so every id is the one the per-block lookup read.
  `world_tick::tests::batched_random_ticks_match` runs 400
  ticks over generated terrain with every block id placed where the ticks land
  and compares every block, light value and random state with the per-block
  loop. Removing an id from the list makes it fail.

**Results.** Release builds, alternating runs in one session on the same
machine (one baseline run aborted by a key press is excluded):

| Build | Average FPS | 1% low FPS | p99 frame | Water sort | Culling | Encode | Per world tick |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Baseline `5008848` | 551.8, 561.1 | 160.3, 168.1 | 5.43, 5.01 ms | 0.228 ms | 0.360 ms | 0.816 ms | 3.19 ms |
| Changed | 686.4, 659.4 | 257.8, 249.2 | 3.39, 3.52 ms | 0.155 ms | 0.266 ms | 0.755 ms | 1.24 ms |

Phase columns are the mean main-thread time per frame across both runs, and
the tick column is the local-world time per tick. The median average FPS rose
21% and the median 1% low 54%. The main thread stayed 97% busy, so the frame is
still CPU-bound.

An exact incremental water merge for turning in place was also tried and
dropped. It needs the camera at the same position as the last sort, but the
view position moves by a few hundredths of a block as the view turns (897
distinct positions in a 60 s pass), so it never ran and the water phase did
not change.

**Remaining costs**, largest first:

- Encoding is 0.75 ms a frame. Each section binds its own vertex, origin and
  index buffers before its draw, about 900 draws a frame, and wgpu validates
  and tracks every bind in `finish`. Sections now share fixed-size pages
  instead; see [shared terrain pages](#shared-terrain-pages--24-november-2026).
- Water re-sorts still cost about 0.9 ms each, on 17% of frames. Keeping the
  previous order for small view movements would change which positions sort
  the triangles, so it needs pixel checks first.
- Culling is 0.27 ms, mostly the section walk's frustum tests and the octree.
- The world tick is 1.24 ms at 20 Hz. It still lands in the slowest frames,
  but no longer dominates them.

The GPU-wait share and the GPU busy samples put the GPU limit for this scene
at roughly 800 FPS on this machine. The persistent-water pixel fixture
(`water_and_culling_match_reference`) reports
one changed pixel on this RTX 3050 with and without these changes; the other
64 renderer GPU checks passed. Records, the frame log, GPU samples, the timing
patch and the analysis scripts are in
`.local/performance/benchmark-profile-2026-11-24/`.

## Shared terrain pages — 24 November 2026

Terrain sections no longer own their GPU buffers. `renderer/chunk_pages`
sub-allocates each section's packed vertices, indices and chunk origin from
fixed-size pages: a 16 MiB vertex buffer whose last 64 KiB hold 4,096 origins,
and a 2 MiB index buffer. Pages never grow, so creating one costs no more than
the 8–64 MiB allocator blocks chosen for
[Vulkan chunk-buffer allocation](#vulkan-chunk-buffer-allocation). A section
goes, first fit, into the page of its previous mesh, then the page of a section
above, below or beside it, then the last page used, then any page, and only
then a new page. Freed ranges coalesce, and an empty page is released.
Remeshing, unloading and the texture-pack remesh all go through this path;
leaving a world drops every page.

Drawing keeps the near-to-far section order and draws every opaque range
before any alpha-tested one. The loop binds a page's vertex and index buffers
only when the next section lies in another page or uses the other index width,
and draws with a base vertex and first index. Vulkan, DX12 and Metal bind the
page's whole origin table with its vertices and pick a section's origin with
`first_instance`. OpenGL binds each section's origin from the page before its
draw instead, because wgpu's OpenGL backend emulates `first_instance` by
rebinding vertex attributes; the per-draw origin rebinds only that one
attribute. Without `DownlevelFlags::BASE_VERTEX` (OpenGL ES 3.0, WebGL 2) every
section keeps its own buffers and issues the same four commands per draw as
before.

The benchmark world fills 20 pages (360 MiB). A temporary counting build found
that consecutive draws change page about 49% of the time (about 470 switches
across 980 draws a frame), so a Vulkan frame records about 2,400 terrain
commands instead of 3,900. Spatially close sections share a page, but at a
given distance the frustum spans several pages, and the draw order may not
change.

**Results.** Release builds of the standard benchmark (`spawn-orbit` v1) on
the Ryzen 5 3600 and RTX 3050, alternating the baseline `491be4a` with the
change in one session, three runs of each build per backend:

| Backend | Build | Average FPS | 1% low FPS | p99 frame | Encode | Main thread busy |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Vulkan | Baseline | 653.9–684.7 | 250.9–269.2 | 3.32–3.46 ms | 0.750 ms | 97.5% |
| Vulkan | Shared pages | 855.7–872.2 | 310.8–315.8 | 2.71–2.76 ms | 0.440 ms | 94.3% |
| OpenGL | Baseline | 197.0–200.3 | 73.9–106.8 | 8.47–10.43 ms | 1.862 ms | 98.8% |
| OpenGL | Shared pages | 240.0–274.0 | 104.4–127.2 | 6.94–8.81 ms | 1.164 ms | 98.7% |

Encode and main-thread busy are medians of the runs' means. On Vulkan the
median average FPS rose 27% and the median 1% low 21%, and encoding fell 41%.
Culling did not change. Water re-sorts and world ticks follow the clock, so
their mean per frame fell in proportion to the higher frame rate. The GPU-wait
share rose from 4.1% to 7.7%, so the frame is now close to the GPU's limit on
this machine. On OpenGL, where queue submission replays every GL call on the
main thread, the median average FPS rose 29%, the median 1% low 24% and
encoding fell 37%; the main thread stays 99% busy there. `nvidia-smi` sampled at most 1,238–1,314 MiB of GPU
memory in use across the Vulkan baseline runs and 1,230–1,247 MiB with shared
pages, and 1,298–1,420 MiB against 1,026–1,270 MiB on OpenGL (709 MiB with
the client closed). Per-section buffers were rounded up to powers of two, so
the pages use no more memory.

**Verification.** `streamed_chunks_match_full_mesh`
streams the same 49 columns three ways: shared pages with origins picked by
instance, shared pages with origins bound per draw as on OpenGL, and
per-section buffers. Each matches the full-mesh reference exactly, keeps the
other sections' storage when a column unloads and releases every page once
all columns unload. On this RTX 3050 (Vulkan) 64 of the 65 renderer GPU checks
pass. The persistent-water fixture still reports its one changed pixel, and
both of its captures are byte-identical to the baseline build's. In the
streaming fixture (a debug build) the median upload frame also fell from
0.36 ms with per-section buffers to 0.20 ms with pages.

**Remaining costs.** Encoding is still 0.44 ms. About 1,400 of the 2,400
terrain commands are page binds, three per switch: vertices, origins and
indices. One origin table shared by every page would drop the origin bind on
Vulkan, DX12 and Metal. DX12 and Metal are not yet measured. Records, logs and
scripts are in `.local/performance/shared-terrain-pages-2026-11-24/`.

## Render threading — 25 November 2026

The renderer stays on the main thread. Meshing, packet I/O, singleplayer chunk
generation and saving already run on worker threads. Every way tried of moving
frame work off the main thread measured slower, or saved less than the
benchmark's run-to-run spread, so none was kept.

On the standard benchmark (`spawn-orbit` v1, release, Ryzen 5 3600 and RTX
3050, Vulkan, `3c6b599` with the mesh-ahead `chunk_stream` change), the main
thread is busy 93% of the time and the GPU 83%. Four runs gave 815–838 FPS and
282–300 FPS 1% lows. A 1.24 ms mean frame spends:

- 0.46 ms encoding;
- 0.27 ms culling;
- 0.14 ms preparing water. The 15% of frames that re-sort about 41,000
  triangles take 0.8 ms, and those re-sorts are the largest named cost in the
  slowest 1%;
- 0.07 ms on entity meshes and 0.05 ms on the UI.

| Approach | Measured |
| --- | --- |
| Terrain draws split across 2–4 render bundles, or 2–4 command encoders | wgpu-core 30 validates, tracks and calls the backend for a whole pass in `CommandEncoder::finish`, on one thread. Bundles are validated as they are recorded. Recording the pass directly took 0.18 ms. One bundle took 0.11 ms to record plus 0.05 ms to replay in the pass. Two to four bundles took 0.18–0.19 ms of wall time, though the slowest thread's share fell to 0.06 ms. Two to four encoders took 0.24 ms. |
| A worker thread culls and records the terrain into one bundle | Pixel-identical in 24 views. On the benchmark it ran at 590 FPS with a 233 FPS 1% low, because the main thread waited 0.69 ms a frame for it. Recording the bundle took about 0.2 ms on the worker and saved 0.11 ms of encoding. |
| The worker culls only | Frame 0.77 ms against 0.57 ms. Culling took 0.37 ms on the worker against 0.23 ms on the main thread, and the encode after it 0.29 ms against 0.23 ms: section data crosses between core caches both ways. On the main thread's SMT sibling (no cache penalty) it was 0.60 ms against 0.58 ms, because the main thread has only about 0.15 ms of independent work before it needs the visible list. On another core of the same CCX it was 0.81 ms; on the other CCX, 0.72 ms. Waking the worker took 0.01–0.04 ms on average. |
| Water re-sort on the worker while the main thread culls | 0.72 ms against 0.83 ms on frames that re-sort 61,000 triangles, with culling 40% slower under contention. Only 15% of frames re-sort, so it saves about 0.02 ms (1.3%) a frame on average, within the benchmark's spread. |

The recording limits sit in wgpu-core, which every backend shares, and the
cache costs come from the CPU, so both apply to DX12. DX12 was not measured,
because this pass ran on Linux. wgpu's
OpenGL backend replays every command at queue submit, under a context lock
that makes the context current. Recording on another thread therefore moves no
OpenGL work off the main thread.

Revisit threading if the main thread gains several milliseconds of work it can
do before encoding, or if wgpu learns to finish encoders in parallel. Records,
scripts and the reverted worker patch are in
`.local/performance/render-threading-2026-11-25/`.

## Previous dense-world pass

The 4 November 2026 report described heavy stalls while walking through builds
on os-mc.net, with better performance when standing still. Both the supplied
executable and the old PowerShell launcher ran unoptimized development builds.

The old water path matched the movement trigger: each 0.25-block displacement
cloned every loaded water mesh, rebuilt triangle centroids, globally sorted
triangles, and uploaded all vertices and indices again. It did no geometry work
while stationary. The renderer also submitted every loaded opaque chunk,
including chunks outside the camera view. Splitting mesh materials duplicated
the shared vertices of every quad into separate triangles on the window thread.

The subsequent [dense sign-text fix](SIGN_TEXT_PERFORMANCE.md) addresses actual
text layout and upload costs. Its 5,184-sign fixture has four populated lines
per sign and measures the cached text path separately from water preparation.

## Changes

- Water vertices live in a persistent GPU arena. Chunk changes upload that
  chunk's vertices; walking only sorts and uploads visible triangle indices.
  Free ranges coalesce and are reused on unload/reload. A world reset releases
  the water buffers. Growing the arena can still require copying live vertices.
- Triangle centers are calculated once during background chunk preparation.
  Scratch storage is reused. Global far-to-near triangle order is retained,
  including stable ties across chunks.
- Opaque and water geometry use conservative bounds against all six view
  frustum planes. Opaque chunks render near to far to reduce overdraw.
- Material splitting preserves shared vertices. Splitting, triangle preparation
  and bounds calculation run on the existing bounded background mesh workers.
- `Start-Client.ps1` uses `--release` by default. `-DebugBuild` selects the
  unoptimized development build when needed. On Windows the executable's main
  thread gets an 8 MiB stack (`build.rs`): the debug build overflowed the
  default 1 MiB while starting the renderer, and the local world's nested
  fluid ticks run on that thread.
- F3 toggles FPS, average frame time, 95th-percentile frame time, visible/loaded
  chunk counts, water preparation time and coordinates. `--fps` enables it on
  startup. These are measured frame intervals, not network tick rates.

## Measurements

The repeatable fixture has 81 loaded chunks, 5,184 **sign blocks**, and a
continuous water layer. The historical measurement predates sign text rendering,
and the fixture has no sign-text packets; this is a dense block/water workload,
not a text-layout benchmark or a recording of the
reported server area. Measurements used the Radeon RX 6900 XT through Vulkan.

The initial unoptimized old path measured 39.153 ms median / 52.646 ms p95 per
walking transparency update. An early fixed development build measured 6.564 ms
median / 8.810 ms p95. The optimized, same-process comparison reconstructs the
old preparation algorithm alongside the new path:

| Release build, 32 samples | Median CPU time | p95 CPU time |
| --- | ---: | ---: |
| Old walking preparation | 3.136 ms | 3.740 ms |
| New walking preparation | 0.264 ms | 1.447 ms |
| New stationary preparation | 0.001 ms | 0.002 ms |

The final viewpoint draws 20 of 81 opaque chunks and sorts 10,464 water
triangles. Its sorted index upload is 125,568 bytes; walking uploads **zero water
vertices**. Values measure transparency CPU preparation and buffer staging,
excluding GPU execution, drawing, networking and entity mesh work. They do not
establish a corresponding FPS multiplier or verify the exact os-mc.net area.
Local JSON results are saved under `.local/performance/dense-world-{profile}.json`.

GPU tests compare the previous global-water reference with the new streamed,
culled path pixel-for-pixel from three views, including underwater and turning
around. Tests also cover frustum boundaries, stable water order, arena reuse,
idle frames, vertex sharing, stale chunk rejection and frame statistics. Existing
GPU checks cover the other world, UI, hand and effect paths.

## Trying the fix

Close the previous client and start the optimized executable at
`target/release/oxide-client.exe`, or use the launcher:

```powershell
./scripts/Start-Client.ps1 -Server os-mc.net -Username YourName -ShowFps
```

To record a route with stationary, turning and walking sections:

```powershell
./scripts/Start-Client.ps1 -Server os-mc.net -Username YourName -ShowFps -FrameLog .local/performance/os-mc.csv
```

The optional buffered CSV includes each frame interval, redraw wall time,
client update CPU time, water preparation time, chunk counts, index upload
bytes and camera coordinates. `redraw_wall_ms` includes any wait during frame
acquisition/presentation; it is not a pure GPU timer. Logging is disabled unless
requested. The 120-frame rolling display refreshes twice a second.

## Reproduce

```powershell
cargo test --locked --workspace --all-targets
cargo test --release --locked -p oxide-client dense_world_walking_service_timing -- --ignored --nocapture --test-threads=1
cargo test --locked -p oxide-client water_and_culling_match_reference -- --ignored --nocapture --test-threads=1
cargo clippy --locked -p oxide-client --all-targets --no-deps -- -D warnings
```

The later [performance acceptance pass](PERFORMANCE_ACCEPTANCE.md) culls
offscreen entities before mesh construction and adds entity/latency/memory
profiling. Entities beyond Beta's render range (64 average box edges; 10x for
other players, 4x for thrown objects and fishing hooks) are also skipped. Visible animated entities still rebuild per frame; extremely dense
visible geometry remains a possible cost. The new frame log can distinguish
those from transparency, network application and terrain arrival costs on a
real server route.


## Debug-build correction — 21 November 2026

The development profile now uses `opt-level = 1` for Oxide and `opt-level = 3`
for dependencies. Debug symbols, assertions, overflow checks and the debug shader
menu remain enabled. This also applies to the inherited test profile. Optimized
code is less convenient to step through; to reproduce fully unoptimized behavior,
use `cargo --config 'profile.dev.opt-level=0' --config 'profile.dev.package."*".opt-level=0' run -p oxide-client`. Release settings are unchanged.

On the local NVIDIA RTX 3050 Vulkan adapter, the same 81-chunk/5,184-sign fixture
measured walking transparency preparation at **11.330 ms median / 13.261 ms p95**
before this profile change and **1.252 ms median / 1.975 ms p95** afterward
(32 samples each, about 9.0x lower median CPU service time). Visible geometry and
uploads were identical: 24/81 opaque chunks, 12,640 water triangles, 151,680 index
bytes and no walking vertex uploads. These are CPU preparation/staging timings,
not full-frame FPS or GPU execution measurements. Another interactive client was
running during both measurements; this is local evidence, not a controlled
end-to-end server-route benchmark. Raw logs and JSON are ignored under
`.local/performance-task-{baseline,optimized}.*` and `.local/performance/`.

The debug shader graph previously executed disconnected image passes and created
mipmap bind groups during every frame. It now traverses backward from the final
output, preserves input order/remapping, skips disconnected branches entirely,
and builds mipmap bindings only when installing/resizing images. Only inputs
requesting mipmaps receive mip chains. Intermediate outputs and the native input
are shared with passes, avoiding private per-pass scene textures and the unused
final-output image. Frame encoding allocates neither bind groups nor a set of
already-generated mipmaps. Off continues to draw directly to the normal target.

For Solas this removes composite13 and its mip generation from every frame:
only final reaches the screen. At Beta macros (`MC_VERSION=10703`) with the
local pack defaults, that final is a passthrough: the GPU comparison changed
0/64,000 pixels. Sharpening is guarded by `MC_VERSION >= 11200`, and chromatic
aberration is off. Solas lighting, shadows and bloom remain
unimplemented; the menu identifies the selection as a preview and reports
`Final filter only; pack lighting/shadows unavailable` before its counts. See
[debug shader scope](DEBUG_SHADERS.md) and [compatibility gaps](SHADERPACK_COMPATIBILITY.md).

Validation: workspace/all-target CPU tests **438 passed, 89 ignored**; the full
Prism artifact/debug shader GPU suite **5 passed** with both local artifact/pack
paths supplied. The broad renderer GPU suite returned **58 passed, 2 failed**:
`entity_lighting_captures` and
`nameplates_keep_depth_against_clouds`, the same failures documented before this
change. Workspace format and strict Clippy still fail on existing formatting/
lint debt; the changed shader modules pass targeted rustfmt and have no reported
Clippy diagnostics. Logs are under ignored `.local/performance-task-*.log`.
Debug executable build and release test-compilation check also passed.


## SEUS V11 terrain frame cost

Oxide draws visible opaque chunks near to far to reduce terrain overdraw. A mip
whose dimensions are exactly half its source uses four fixed samples. Odd or
single-pixel extents retain the extent-aware box. Entities submitted with
opaque geometry also avoid the native fullscreen depth restore when cracks
are absent.

The SEUS fixture on a Vulkan RTX 3050 measured a median of **4.647 ms** before
the chunk-order and mip changes and **4.455 ms** afterward. Both runs timed
frame encode, queue submission, and GPU completion for 21 frames after eight
warm-up frames, with a 1280×800 image and 1024 shadow resolution. The
comparison uses the controlled fixture and excludes buffer readback and
presentation. Logs are in `.local/prism-entity-water/`.

Run with a local copy of the shader pack.

```sh
OXIDE_TEST_SEUS_ZIP="/path/to/SEUS-v11.0.zip" OXIDE_TEST_SEUS_TIMING=1 \
  cargo test --locked -p oxide-client seus_terrain_renders_chunks -- --ignored --nocapture
```
