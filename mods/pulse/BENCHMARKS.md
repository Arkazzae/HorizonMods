# Pulse benchmarks

[Pulse guide](README.md) · [In-game GPU test](#in-game-gpu-test) · [CPU microbenchmarks](#cpu-microbenchmarks)

## With and without Pulse

On an Apple M5, the final pair of runs for each shader pack gave a combined **27.90 → 29.93 FPS (+7.3%)**. During flight the difference was **+9.5%**. With the camera still, Skyreach fell from 27.01 to 26.39 FPS (−2.3%) and Scarry Christmas rose from 25.16 to 25.76 FPS (+2.4%).

Each row starts with the game without Pulse and ends with [Pulse 0.1.0 at `e5947ea`](https://github.com/Arkazzae/HorizonMods/tree/e5947ea7767f9321c9cd81b861ce2fa8495631f3/mods/pulse) with its default HUD. Only the second configuration loaded `libpulse.dylib`.

| Full route | FPS | Mean frame (ms) | P95 frame (ms) | Mean GPU (ms) | FPS change |
| --- | ---: | ---: | ---: | ---: | ---: |
| Skyreach | 28.21 → 29.64 | 35.45 → 33.73 | 39.78 → 38.94 | 35.45 → 33.67 | +5.1% |
| Scarry Christmas | 27.59 → 30.22 | 36.25 → 33.09 | 40.78 → 39.20 | 36.24 → 33.05 | +9.5% |
| Both packs | 27.90 → 29.93 | 35.84 → 33.41 | 40.52 → 39.13 | 35.84 → 33.36 | +7.3% |

Both clients ran stock Horizon `0342a42` offscreen on Metal with the same MerryChristmasCraft island save, native 2560×1440, render and simulation distances of 12 chunks and full LOD at 48. Each run included 8 seconds at rest, 12 seconds climbing from Y 1028 to 1132 and 12 seconds returning. Both clients used the same Metal compatibility fix for two WGSL constants. The Skyreach snapshot predates the new snow banks.

The table uses Skyreach pair 4 and Scarry Christmas pair 3. Both checked background CPU load before each segment. Earlier pairs had larger differences in system load or starting LOD tile counts. Background activity still varied during the final runs, so some of the difference may come from other processes. Combined FPS uses total frames divided by total frame time.

[Download the archived interactive report](https://github.com/Arkazzae/HorizonMods/raw/dc30468528ace99fc435f4d3b48a8d93a11785e6/docs/pulse/0.1.0-m5/report.html) and open it locally to compare frame times and screenshots. The [raw measurements (ZIP)](https://github.com/Arkazzae/HorizonMods/raw/dc30468528ace99fc435f4d3b48a8d93a11785e6/docs/pulse/0.1.0-m5/measurements.zip) cover all seven pairs, 14 launches and 12,374 frames.

## In-game GPU test

On an Apple M5, Skyreach averaged **29.44 → 30.84 FPS** (+4.8%) over two runs per build. GPU time fell from 33.92 to 32.37 ms per frame. The first Scarry Christmas comparison had substantially more background work on the older build. Its FPS difference includes that change in load.

Each row compares [the previous Pulse 0.1.0](https://github.com/Arkazzae/HorizonMods/tree/361f702609d2296ada9c4fb4a6d2c7af1040c012/mods/pulse) with the GPU update. Both sides include Pulse. The second run reverses the order of the builds for each pack.

| Pack | Run | FPS | Mean frame (ms) | P95 frame (ms) | Mean GPU (ms) | FPS change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Skyreach | 1 | 29.46 → 31.01 | 33.95 → 32.25 | 37.61 → 36.07 | 33.89 → 32.20 | +5.3% |
| Skyreach | 2 | 29.42 → 30.67 | 33.99 → 32.60 | 37.12 → 36.38 | 33.94 → 32.55 | +4.3% |
| Scarry Christmas | 1 | 23.94 → 30.73 | 41.78 → 32.54 | 68.41 → 38.47 | 41.73 → 32.50 | +28.4% |
| Scarry Christmas | 2 | 29.64 → 31.03 | 33.74 → 32.23 | 39.45 → 37.84 | 33.68 → 32.19 | +4.7% |

- Stock Horizon `0342a42`, optimized native mods, macOS 27, Metal, offscreen client and integrated server. Native 2560×1440, no VSync, frame generation or dynamic resolution. Render and simulation distance 12 chunks, full LOD at 48. Both builds used the same Skyreach and MerryChristmasCraft binaries, with matching inline WGSL initializers for Metal. The timed Skyreach snapshot predates the new snow banks. A separate compatibility run with Skyreach `634fc27` loaded all 30 shader passes and full LOD at 48.
- Restore the same copy of `merrychristmascraft:island` (seed 24, 215 sections high) at time 6000, clear weather. Warm up by flying both ways. Measure 8 seconds at (0, 1028, −72), 12 seconds to (0, 1132, 72) and 12 seconds back, with pitch 26° and yaw 0° outbound, 180° returning. Take screenshots and GPU pass samples outside the timed intervals.
- FPS is total frames divided by total frame time. P95 uses all frames in a run. These are measurements of one route on one machine. Both builds logged the same missing MCC `bauble_cap` sprite. Other worlds, hardware and ray tracing need separate tests.

## CPU microbenchmarks

The table records the [previous Pulse build](https://github.com/Arkazzae/HorizonMods/tree/3a014c9d3f7e8fc2981ddd406db256a3b9563d65/mods/pulse). It compares four operations on an Apple M5 running macOS 27.0, using Rust 1.99.1 with `-O` and Horizon `0342a42`. Each row uses its own Horizon baseline. Times are medians of 16 timed runs after one warm-up, with the running order alternating. The ratios use the original timings.

| Operation | Batch | Horizon | With Pulse | Speedup |
| --- | --- | ---: | ---: | ---: |
| Decode a light packet | Block light changed in all 215 sections | 116,682.3 ns | 72,265.9 ns | 1.61× |
| Mark sections for rebuild | 215 changed sections in a column and their neighbors | 5,608.3 ns | 1,052.9 ns | 5.33× |
| Collect LOD columns | 4,096 light edits, 64 consecutive edits per column | 7,255.9 ns | 1,261.5 ns | 5.75× |
| Clean up server tables | 64 neighboring chunks unloaded, 3,072 entries across three tables | 123,290.2 ns | 3,863.1 ns | 31.91× |

Batch size matters. With one chunk unloaded and the same 3,072 entries, cleanup took 3,176.7 ns on Horizon and 3,194.6 ns with Pulse (0.99×). Both paths include the cost of copying the tables. Horizon `a397cae` filters each table once by itself when three or more chunks unload. Against that version, the 64-chunk cleanup took 8,082.4 ns on Horizon and 4,908.1 ns with Pulse (1.65×) on Linux x86-64. The section test ends before mesh construction. The [benchmark](README.md#build-and-test) runs without rendering or ticking a world, so it measures neither in-game FPS nor server tick or chunk generation rates.

### Preparing a frame in tall worlds

This run used the same Apple M5, macOS 27.0, Rust and Horizon revisions as the table above. The times measure CPU work in isolation. The shader rows simulate the active pack name and replay geometry data without executing WGSL. The coverage test builds the set of full-detail columns passed to Horizon's planner. MerryChristmasCraft handles its island coverage separately.

| Work per batch | Horizon | With Pulse | Speedup |
| --- | ---: | ---: | ---: |
| Reorder 215 queued sections | 616.2 ns | 246.7 ns | 2.50× |
| Reorder 3,440 queued sections | 11,436.8 ns | 4,302.4 ns | 2.66× |
| Reorder 13,760 queued sections | 55,640.9 ns | 16,746.1 ns | 3.32× |
| Prepare 512 entity runs for Skyreach | 16,977.7 ns | 5,645.8 ns | 3.01× |
| Prepare 512 entity runs for Scarry Christmas | 16,962.4 ns | 5,745.4 ns | 2.95× |
| Build LOD coverage at a radius of 32 chunks | 36,030.8 ns | 16,926.0 ns | 2.13× |
| Build LOD coverage at a radius of 64 chunks | 134,693.3 ns | 68,122.9 ns | 1.98× |
| Collect 4,096 edits cycling through 32 columns | 6,534.0 ns | 1,833.8 ns | 3.56× |
| Collect 4,096 scattered edits | 8,849.5 ns | 8,617.2 ns | 1.03× |

The checks compared 1,040 pairs of entity tables, 180 upload queues, 64 LOD coverage sets and 70 edit batches. A separate 430-step climb and descent through all 215 sections kept upload order identical at the same priority center, including mesh replacements and an unload. These checks cover data sent to the renderer. Frame rate and pixel output still need an in-game comparison.

### Repeated light packets

The packet test ends before marking sections. The fixture shares an initially dark column between two owners. It sends full 2,048-byte light layers and changes the last block-light byte in the selected sections. The dense test omits sky data in alternating sections. The comparison includes copying the layer list, copying shared section references on mutation and decoding the packet. It excludes network parsing, block palettes and world bookkeeping.

| Sections changed out of 215 | Horizon | With Pulse |
| ---: | ---: | ---: |
| 0 | 29.94 µs | 14.43 µs |
| 1 | 31.05 µs | 16.20 µs |
| 215 | 116.68 µs | 72.27 µs |

Unchanged updates keep the original shared chunk. For dense updates Pulse builds the engine's light palettes directly from the packed sky and block channels. This avoids merging the two into a 4,096-byte buffer and splitting them again. The benchmark checks the light values and the exact list of changed sections across 112 packets, including mixed storage, missing channels and dimensions without sky light. It also checks that invalid layer lengths leave the original sections intact before fallback.
