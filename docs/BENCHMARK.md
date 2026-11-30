# Standard benchmark

`--benchmark <JSON>` runs one fixed scenario and writes a versioned JSON record.
Results are only comparable when everything except the machine is held fixed, so
the run does not read the player's options, input, texture pack choice or saves.

```powershell
scripts/Run-Benchmark.ps1 -Runs 3                # Windows
```

```bash
scripts/run-benchmark.sh --runs 3                # Linux and macOS
python3 scripts/compare-benchmarks.py .local/benchmarks
```

Both scripts build `--release --locked` and write one record per run under
`.local/benchmarks/`. They take `--graphics-backend`/`-GraphicsBackend` and
`--assets`/`-Assets`, which are passed through to the client. The client exits with
0 for a valid record, 2 for an invalid or aborted record (still written) and 1 if
nothing could be written. Esc or closing the window aborts the run.

## Scenario `spawn-orbit` v1

| Part | Fixed value |
| --- | --- |
| World | New native singleplayer world in a temporary folder, deleted afterwards. Seed text `173`, Peaceful. |
| Randomness | World.rand and the other per-world randoms are seeded from `0x0B7E1A73` instead of the clock, so the spawn search, animals and weather repeat exactly. A new world cannot rain for its first 12,000 ticks. |
| Settings | Oxide's defaults: Far distance, Fancy, smooth lighting, clouds, entity shadows, all particles, 100% world resolution, Auto mesh threads, minimap on. VSync off, no frame limit, sound and music off. Only `--graphics-backend` changes them. |
| Window | 1280×720 physical pixels, not resizable, windowed. |
| Camera | 12 blocks above the player's eyes at spawn. One full yaw turn every 20 s, with the view dipping between 2° and 22° below the horizon twice per turn. The player stands still, so the loaded area does not move. |
| Loading | Wait until the world is open (180 s limit). |
| Settling | Wait until the loaded chunk count has not changed for 5 s with at most 8 meshes queued (180 s limit). Ticks keep a few remeshes going. |
| Warmup | 15 s on the path, not recorded. |
| Measurement | 3 passes of 20 s. Each pass restarts the path, so every pass covers the same views. |

Input is ignored for the whole run, and losing focus does not pause the world.
On a Ryzen 5 7600X with an RX 6900 XT (DX12), a run took about 3 minutes, most of it generating and meshing the Far-distance terrain before measurement.
A change to any value above is a new scenario version. Records from different
scenario versions must not be compared.

## Metrics

Every frame interval (redraw to redraw) of each pass is stored in
`frame_times_ms`, so aggregators can recompute anything. Summaries use these
definitions:

- `avg_fps`: frames ÷ the sum of their intervals.
- Percentiles (`p50` to `p99_9`): nearest rank over the sorted intervals.
- `low_1_fps` / `low_0_1_fps`: 1000 ÷ the mean of the slowest 1% / 0.1% of
  frames (at least one frame). The F3 panel uses the same definition.
- `stutters`: frames longer than max(2 × median, median + 5 ms), the F3 spike
  rule. `stutter_time_share` is their share of the pass time.
- `consistency.pass_avg_fps_cv`: the sample coefficient of variation of the
  passes' average FPS.
- `cpu`: process and main-thread CPU time over the pass wall time, from
  `/proc` on Linux and `GetProcessTimes` on Windows. It is unavailable on macOS.
- `gpu.busy_percent_*`: amdgpu's `gpu_busy_percent`, sampled every 0.5 s.
  This is only available on Linux with an AMD GPU. Every platform has
  `gpu_wait_share`, the share of frame time the main thread spent in surface
  acquisition and presentation. A high value means the frame is GPU- or
  display-bound.
- `phase_mean_ms`: mean main-thread time per frame in each F3 phase.
  `render_mean` gives mean visible chunks, draws, triangles and entities.
- `memory`: resident set at the start and end of measurement, its 0.5 s
  sampled maximum, and the OS peak (Linux and Windows).
- `world`: chunks loaded, meshes built, chunks generated on the game thread and
  world ticks run in each pass.

Measurement reuses the counters the client already keeps. Each frame appends
one float to a preallocated buffer and adds the existing phase times. The OS
counters are read twice a second. F3 and frame logging stay off unless asked
for, and `--frame-log` marks the record.

## Record

```text
schema, schema_version     "oxide-benchmark", 1
run_id                     unique per run; use it to de-duplicate merged records
benchmark                  scenario and version, comparability_key, hardware_key, durations, seeds
timestamp                  started_utc / finished_utc (RFC 3339, ms), started_unix_ms
timeline_s                 load, settle, measure, total
build                      version, git_revision, git_dirty, profile, opt_level, target, rustc, features
system                     os (name, version, kernel, arch), cpu (model, logical_cores), memory,
                           gpu (name, vendor/device id, type, backend, driver), power, display
configuration              effective settings, surface (size, resolved present mode, frame latency), textures, mesh workers
world                      spawn, camera position, chunks and world time at the start of measurement
results                    overall (all passes pooled), consistency, gpu, memory, passes[]
validity                   status: valid | invalid | aborted; errors[] and warnings[] of {code, detail}
```

`comparability_key` is `scenario/version/size/backend`. Only records with the
same key measure the same thing. `hardware_key` (CPU, GPU, backend and OS
name) groups runs from the same kind of machine. Unknown values are `null`,
never guessed. New fields can be added within schema version 1. Renaming,
removing or redefining a field bumps the version.

### Validity

Errors make a record `invalid` (or `aborted`): `aborted`, `debug_build`,
`alloc_stats_enabled`, `incomplete`, `settle_timeout`, `focus_lost`,
`window_occluded`, `window_minimized` and `window_resized` while measuring,
`surface_size`, `present_mode_capped` (only FIFO was available, so the display
capped the rate), `no_surface`, `insufficient_frames` (under 200 in a pass) and
`inconsistent_passes` (pass FPS CV over 10%).

Warnings keep the record valid but qualify it: `inconsistent_passes` over 3%,
`refresh_locked` (the median matches the refresh interval), `chunks_changed`,
`main_thread_generation`,
`world_behind` (under 95% of 20 ticks per second), `input_ignored`,
`frame_log_enabled`, `backend_override`, `dirty_build`, `unknown_revision`,
`on_battery`, `power_unknown`, `cpu_metrics_unavailable`, and focus or
occlusion changes while loading.

## Comparing results

`scripts/compare-benchmarks.py` reads records, folders and merged sets. It
skips unsupported schemas, records that are not valid (unless
`--include-invalid`) and duplicate `run_id`s. It prints the median FPS, 1% low
and p99 per comparability and hardware key, and the CV between runs.
`--merge set.json` writes the accepted records as one `oxide-benchmark-set`.

For trustworthy comparisons:

- Use a clean, committed build (`git_dirty: false`).
- Use mains power and a stable temperature.
- Close other GPU-heavy programs and keep the window focused and visible.
- Do at least three runs per machine, and compare medians.
- Run-to-run spread on one machine is the noise floor. A difference smaller
  than that is not a result.

## Limits

The scenario measures rendering and the running world around a fixed point. It
does not stream new terrain, travel or fight. Use `--frame-log` on a route for
those (see [performance](PERFORMANCE.md)). World generation before measurement
takes machine-dependent time, so world time and grass or water ticks at the
start of measurement differ slightly between machines. They are recorded in
`world`. Windows and macOS have no GPU utilisation counter here.
`gpu_wait_share` is the portable substitute.
