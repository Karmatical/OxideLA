# Chunk streaming

The former interactive path rebuilt every loaded chunk and replaced one large
GPU mesh whenever terrain changed, at most once per 250 ms. Both meshing and
upload ran on the window thread. With 49 chunks, the CPU rebuild alone took
about 0.87 seconds in a development build on this machine.

The server viewer now uses:

- A pool of background mesh workers with one job per worker and no unbounded
  job backlog. Auto uses half the available logical CPUs, capped at four.
  Performance settings can request up to eight for the next world. A worker
  is free again once its result arrives, so finished meshes queue for upload
  while workers continue: at most eight columns beyond the worker count are
  meshing or waiting at once.
- Immutable Arc snapshots of the target chunk and eight horizontal neighbors
  (including diagonals for smooth lighting). Incoming
  world updates use copy-on-write. Collision still reads the current terrain.
- One dirty revision and 16-block section mask per affected chunk,
  nearby-first scheduling, and stale result rejection for updates and
  unload/reload at the same coordinates. A job meshes only its masked
  sections; pending masks merge into the next job.
- Block and light changes dirty the sections within one block of them, so an
  edit usually remeshes one or two sections. Chunk-edge invalidation lets
  neighboring chunks remove or restore shared faces. New, unloaded and
  whole-chunk changes remesh every section.
- Buried terrain cubes with six opaque neighbors inside the same chunk skip
  model construction and face processing.
- Reusable GPU buffers per section; unchanged sections keep their buffers.
  Unloads immediately remove that chunk's draw entries.
- A visibility graph per section (which faces connect through blocks that are
  not opaque cubes) and a breadth-first walk from the camera's section that
  never turns back towards the camera and enters only sections in view.
  Sections it does not reach are not drawn.
- At most two uploads per event-loop pass, with soft 2 ms CPU staging and 4 MiB
  byte limits. A single upload is atomic and can exceed either soft limit.
- A soft 2 ms / 256-packet application budget per event-loop pass. A packet is
  atomic. Full aligned chunk packets bulk-copy IDs and all three nibble arrays;
  partial regions keep the general decoder. Network reads, decompression, and
  outgoing packets continue on their existing threads.

Initial server chunks appear progressively after the window opens. Static
generated previews and windowless snapshots still build a complete mesh before
rendering. GPU calls remain on the window thread.

Vulkan uses smaller blocks for device-local memory suballocation. This reduced
a repeatable opaque vertex-buffer allocation stall during the
[dense-world walk](PERFORMANCE.md#vulkan-chunk-buffer-allocation).

## Checks on 4 November 2026

Manual local measurements used the locked, unoptimized Cargo test profile. GPU
checks selected the Radeon RX 6900 XT through Vulkan. They are diagnostic CPU
timings, not an FPS benchmark or a guarantee about frame latency on other machines.

| Work measured | Workload | Observed CPU time |
| --- | --- | --- |
| Previous window-thread whole-patch remesh | Seed 173, 49 chunks, five runs | Median 868.63 ms; range 828.13-918.70 ms; excludes GPU upload |
| New window-thread dispatch and GPU upload staging | Same generated seed/49 chunks, four mesh workers | Upload-frame median 0.170 ms, p95 0.312 ms; maximum across all service calls 0.538 ms |
| New live packet application, dispatch, result drain | mc173 seed 9999; 96-block flight; 200 service calls | Median 0.029 ms, p95 0.227 ms, max 0.440 ms; 36 new chunk coordinates and 107 accepted meshes |

Background meshing time is excluded from the new window-thread measurements.
The GPU staging check excludes drawing, entities, network application, and GPU
execution time; the live check excludes GPU work and entity mesh generation.
These measurements demonstrate that the expensive whole-world CPU rebuild has
left the window thread. They do not measure total chunk arrival latency or
establish a corresponding FPS multiplier.

The 49-chunk GPU check compared every output pixel against the complete combined
mesh and matched exactly. It also checked chunk clearing, restoring an unchanged
render, and preservation of other chunks' GPU buffers. CPU tests cover dirty
boundaries at negative coordinates, full-chunk array contents, immutable
snapshots, coalescing, bounded jobs, priority, and stale update/unload/reload jobs.
The loopback test checks an actual unload packet and neighbor invalidation.

The real server accepted the 96-block flight and continued streaming. Its pinned
implementation only sends chunk arrivals, so unload handling is verified by the
loopback, worker, and GPU tests. A separate six-second walking test still finished
on solid ground after this change.

## Reproduce

```powershell
cargo test --locked --workspace --all-targets
cargo test --locked -p oxide-client renderer::tests -- --ignored --nocapture --test-threads=1
# Requires scripts/Start-TestServer.ps1 in another terminal:
cargo test --locked -p oxide-client real_server_ -- --ignored --nocapture --test-threads=1
# Keeps the former synchronous path as a CPU diagnostic:
cargo test --locked -p oxide-client full_patch_remesh_timing -- --ignored --nocapture --test-threads=1
cargo clippy --locked -p oxide-client --all-targets --no-deps -- -D warnings
cargo fmt -p oxide-client -- --check
```

The later [dense-world performance pass](PERFORMANCE.md) adds frustum culling,
persistent water vertices, background material preparation and optional frame
traces. The [performance acceptance pass](PERFORMANCE_ACCEPTANCE.md) adds cooperative
chunk-job cancellation, dirty-to-ready latency counters and offscreen entity
culling before mesh construction. A slow
server or network can still delay terrain arrival; walking holds position while
required terrain is unavailable. Other Beta gameplay and visual parity items
remain in [ROADMAP.md](ROADMAP.md).
