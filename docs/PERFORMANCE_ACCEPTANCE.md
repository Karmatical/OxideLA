# Performance and acceptance evidence

For current native singleplayer and release measurements, see the
[November 2026 performance audit](PERFORMANCE.md#november-2026-release-audit).

This is the execution ledger for the 4 November 2026 optimization checklist.
It does **not** declare full Java parity. Oxide implements a multiplayer client;
singleplayer simulation, vanilla terrain generation and McRegion save I/O are
absent. A diagnostic preview cannot pass survival or save acceptance.

| Requested criterion | Implementation and remaining scope |
| --- | --- |
| Frame time, chunk latency, memory, entity profiling | Implemented in F3 and `--frame-log`. See measurement definitions below. |
| Chunk frustum culling and fewer entity rebuilds | Existing six-plane terrain/water culling retained. Entities now use conservative relative-coordinate bounds **before** cuboid construction and light sampling. Visible animated entities still rebuild per frame. |
| Bounded queues, cancellation, stale rejection, cleanup | Mesh result queue is explicitly bounded to worker count. Invalidated/unloaded jobs cooperatively stop between columns. Network full-queue sends observe cancellation; connection drop shuts down sockets and joins both I/O threads. A closed event queue exposes worker shutdown even if a final disconnect event could not be queued. World clear releases world mesh buffers and resets counters. Limits below remain explicit. |
| Exploration, dimensions, dense builds, large mob counts | Automated 64-jump, alternating-dimension worker stress; 4,096-mob rendering fixture; existing dense-sign/water benchmarks; live Java boundary-streaming run. These do not establish hours-long gameplay or portal travel acceptance. |
| Backends and window/display configurations | `WGPU_BACKEND=vulkan` or `dx12` selects the compiled backend. GPU comparisons cover landscape, portrait, tiny and restored targets. A hidden native-surface test exercises presentation and reconfiguration. Windows, Wayland, fullscreen and mixed-DPI monitor acceptance require those environments. |
| Deterministic Java/Rust generation, physics, inventories, ticks | Existing 240 movement samples and entity/swing tick traces retained; 5,148 original-Java crafting inventory grids added. Full collision, inventory transaction state machines and world ticks remain incomplete. Vanilla generation has no Rust implementation to compare. |
| Screenshots: blocks, mobs, GUI, lighting, animation | GPU regression/oracle tests and captures cover these paths; entity culling is compared to unculled rendering pixel for pixel. `compare-screenshots.py` compares a complete supplied Java/Rust capture manifest. A full original-Java screenshot set is still missing. |
| Redstone, pistons, fluids, vehicles, saves regression worlds | Five deterministic disposable McRegion worlds are generated from `data/regression-scenes.json`. Acceptance checks Java loading and Java save/reload through received block/sign/vehicle state. Interactive mechanics and Java → Rust → Java disk save compatibility remain separate. |
| Complete registry coverage | `audit-parity.py` audits all 516 namespaced entries, exact definitions, all 16 block metadata values and declared statuses. Runtime smoke tests visit all registered block states and item icons. The Java crafting grids visit every recipe. Partial entity/gameplay behavior remains labeled partial. |
| Remaining reference-client differences | Known differences are recorded in the compatibility catalog, generated audit's `unresolved` list, `BETA_COMPATIBILITY.md`, feature documents and `TODO.txt`. An audit of declared coverage does not prove every unknown discrepancy has been discovered. |
| Repeatable singleplayer/multiplayer acceptance before parity | The runner records multiplayer tests and fixture reloads with logs and hashes. It always records `parity: false`; singleplayer and complete original-client acceptance remain unavailable. |

## Run on Linux

```bash
scripts/start-client.sh --fps --frame-log .local/performance/linux-route.csv
# Add --server host:port --username Name to join directly.
```

The launcher builds/runs with `--release --locked` from the project root, passing
all client options through. This avoids accidentally benchmarking debug code.
Compare the same resolution, assets, Smooth Lighting, animation preset, server,
route and frame cap on both machines. No FPS equivalence with a friend's Windows
machine is established by the local microbenchmarks.

## Repeatable acceptance

```bash
python3 scripts/run-acceptance.py --gpu vulkan \
  --java-client-jar /path/to/unmodified-b1.7.3-client.jar \
  --server-jar /path/to/unmodified-b1.7.3-server.jar
```

The runner writes a unique directory under `.local/acceptance/`: `report.json`,
each command's log, Java fixture server logs, pristine generated worlds and
copied working worlds. It records tracked and untracked source hashes, platform,
revision, working diff and supplied JAR hashes. It runs formatting, clippy,
release unit tests, registry audit, Java crafting regeneration, GPU checks,
multiplayer crafting/armor/chat, death/respawn, walking, chunk streaming and
place/mine/container acceptance. It grants fixture items only to its own
disposable Java server. All test users are opped only in that directory.

Each generated regression world is opened twice with the Java server, with a
clean save/stop between launches. Existing server installations and user worlds
are not used. A failing startup, test or comparison remains a failure in the
report. Absence of a singleplayer implementation is never recorded as a pass.

Python 3 and a JDK 11+ are needed for the Java trace. Pillow is needed only for
the optional PNG comparison. Set `OXIDE_ASSETS` to original Beta assets for GPU
tests, or configure `.local/assets-path.txt` / `.local/reference-path.txt`.
Individual GPU tests also write review captures to `.local/screenshots/` and
benchmark JSON to `.local/performance/` or `.local/reference/`.

On Windows use `--gpu dx12` and repeat with `--gpu vulkan` when the driver
supports it. On Linux the native test defaults to X11; set
`OXIDE_TEST_DISPLAY=wayland` from an actual Wayland session to exercise Wayland.
GL and Metal are not compiled backends in this package. The hidden native probe
tests surface API operation and a zero-size resize guard; it does not establish
visible window-manager minimize/restore, fullscreen or mixed-DPI behavior.

## Profiling definitions

The frame log records `scene_encode_ms`, `queue_submit_ms`, and `present_ms`.
These are host durations for command encoding and finishing, queue submission,
and the presentation call. They complement `surface_acquire_ms`. GPU or
display-driver waits can appear in the host calls.

The CSV retains its existing leading columns and adds:

- `entity_mesh_ms`: remote/preview and optional third-person model build,
  nameplate build, and entity/nameplate buffer staging CPU time; excludes GPU execution.
- `entities`, `visible_entities`: tracked remote/preview entities and those whose
  conservative bounds survive culling and invisibility. They exclude the local
  third-person model and do not count nameplates as entities.
- `entity_mesh_bytes`: entity vertex/index bytes staged that frame, excluding labels.
- `chunk_pending`, `chunk_running`: coalesced dirty entries (including running
  revisions) and mesh workers whose result has not yet been received. Meshes waiting
  for upload do not keep a worker busy.
- `chunk_latency_ms`: latest accepted chunk's first dirty notification through
  ready-to-upload on the window thread, including scheduling/result-drain wait.
  It excludes network transit, packet decompression and GPU completion.
- `chunk_mesh_ms`: latest accepted worker's mesh construction/material preparation.
- `chunk_accepted`, `chunk_discarded`: cumulative accepted/stale-or-cancelled results
  for the current stream, not per-frame increments.
- `chunk_payload_bytes`: live loaded block/nibble array lengths (81,920 per chunk).
  This excludes map/allocator overhead, snapshots, signs, meshes and GPU memory.
- `rss_bytes`: Linux process resident memory sampled once per second from
  `/proc/self/status`. The field is empty on other platforms, not a fabricated zero.
- Sign CPU preparation time and glyph upload bytes.

The buffered CSV flushes once a second and on normal close. `frame_ms` measures
successive redraw intervals. `redraw_wall_ms` includes presentation/acquisition
waits. Neither is a GPU timestamp. Chunk values retain the most recent accepted
sample until another chunk completes; use `chunk_accepted` to identify new samples.

## Queue and resource bounds

| Resource | Bound / termination |
| --- | --- |
| Meshing | 1–4 workers on Auto or up to 8 when configured, capped by available logical CPUs; one job per busy worker; completed channel sized to worker count; running jobs plus meshes waiting for upload limited to the worker count plus eight; immutable snapshots retain at most nine chunks per job. Pending revisions scale with loaded dirty chunks. |
| Stale meshes | Revision match required after cancellation. Unload/reload at identical coordinates and dimension resets cannot accept obsolete revisions. Drop cancels and joins mesh workers. Material splitting of an already completed mesh can finish before cancellation is observed. |
| Network | 64 outgoing commands; 128 incoming packets; worker sends retry with cancellation checks; 30 s socket read and 3 s write timeouts; shutdown unblocks reads/writes and joins threads. Main-thread command overflow is reported; redundant movement can be dropped. |
| Login | Single-result connection task; cancellation rejects its result. DNS resolution and a TCP connect attempt are OS calls, not instantaneously interruptible; each TCP address has a 5 s timeout. |
| Appearances | Two workers, 32 queued names, 32 results, 64 live player slots, capped image decode and 8 s global HTTP timeout. Generation checks reject results for reused slots. Drop cancels queued work; an active HTTP operation can finish within its timeout. |
| Entities/effects | At most 4,096 tracked entities; particle/effect paths have existing lifetime/count caps. Offscreen models emit no mesh; visible animated geometry remains proportional to visible entity count. |
| GPU | Chunk unload removes draw buffers; water ranges coalesce/reuse; world clear releases water, chunk, sign, entity, label, particle and effect batches. Driver reclamation can lag queued GPU work. |

## Original-Java screenshot manifest

Capture both clients with identical state and record a pair per category:

```json
{
  "pairs": [{
    "id": "stone-noon",
    "category": "blocks",
    "reference": "java/stone-noon.png",
    "candidate": "rust/stone-noon.png",
    "state": {
      "seed": 173, "camera": [8, 66, 16, 180, 0], "tick": 120,
      "viewport": [640, 480], "assets_sha256": "actual asset digest",
      "settings": {"smooth_lighting": true, "animation": "vanilla"}
    }
  }]
}
```

```bash
python3 scripts/compare-screenshots.py captures/manifest.json --output .local/comparison
```

The full manifest must include `blocks`, `mobs`, `gui`, `lighting`, `animation`.
Missing files/state/categories, size mismatches and changed pixels fail by
default. There is no rescaling or automatic baseline replacement. Optional pixel
tolerance/fraction must be explicit and are recorded. Capture provenance is
asserted by the caller; comparing Rust with itself cannot establish Java parity.

## Known remaining differences

The generated registry audit currently lists 364 entries with at least one
partial/missing feature (460 feature-status declarations). Their identities and
individual feature statuses are retained rather than collapsing them into an
overall "complete" flag. Refer to `BETA_COMPATIBILITY.md` and the relevant feature
documents for behavior-level explanations.

The remaining broad areas are local generation/simulation/saves; online-mode
authentication; entity pushing and moving pistons; full mob AI/equipment/special
animations; remaining inventory/furnace/tooltips; original cape and hand details;
sleeping/riding/death poses; lava/environment/fog/weather; full particles and
spatial audio. Development flight, diagnostic tools and server-confirmed
world/inventory updates remain documented intentional differences. Full parity requires resolving or explicitly accepting these limits
and completing original-client gameplay acceptance.

## Results from 4 November 2026

The final core/multiplayer run is
`.local/acceptance/complete-validation-2026-11-04/report.json`:
formatting and clippy passed, 124 regular Rust tests passed, all five live Java
multiplayer scenarios passed, and all ten regression-world initial-load/reload
checks passed. Saved-state checks read chest stack counts, diamond-pickaxe damage,
wool metadata and sign text through the client both before and after Java saves.
Pristine fixture manifests matched byte for byte across two independent generations.

The GPU/oracle run is `.local/acceptance/final-2026-11-04/gpu.log`: all 25 GPU tests
passed on the NVIDIA GeForce RTX 3050 through Vulkan, including the hidden native
X11 surface probe at scale factor 1. That run also regenerated the 5,148-row Java
crafting trace byte for byte. Its later saved-chest test had a test-setup movement
error; the final run above fixes the approach to use normal player movement and
passes both saved-state checks. Earlier failed runs remain in their own reports.
No production rendering code changed after the passing GPU run. A final network-only change also detects closed event queues after draining pending packets; its regression test and all live checks passed in the final run.

In the release 4,096-pig fixture with one visible pig, a single full mesh build
took 111.444 ms and the culled build took 0.283 ms; emitted vertices fell from
589,824 to 144. These are same-process CPU construction measurements, not FPS
or a general speedup for scenes where many mobs are visible. GPU comparisons
preserved exact pixels across camera views, animation phases and resized targets.

The PNG comparator separately passed exact-match, one-pixel rejection, explicit
threshold and missing-category rejection checks using synthetic captures. Those
checks verify the comparison tool; no complete original-Java screenshot capture
set was supplied or certified. Windows/DX12, native Wayland, fullscreen, mixed DPI,
full mechanics and singleplayer acceptance remain open as listed above.
