# Pulse

![Pulse 0.1.0 CPU timings, pregeneration and profiler commands, HUD and shader support](../../docs/pulse.png)

Pulse 0.1.0 batches lighting and chunk updates, reports frame and tick times and prepares terrain ahead of players. Install the same version on the host and all clients. Use Minecraft 26.4.1 on Horizon `nightly-2026-12-25-0342a42`.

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

[Download the interactive report](https://github.com/Arkazzae/HorizonMods/raw/refs/heads/main/docs/pulse/0.1.0-m5/report.html) and open it locally to compare frame times and screenshots. The [raw measurements (ZIP)](../../docs/pulse/0.1.0-m5/measurements.zip) cover all seven pairs, 14 launches and 12,374 frames.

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

The chart records the [previous Pulse build](https://github.com/Arkazzae/HorizonMods/tree/3a014c9d3f7e8fc2981ddd406db256a3b9563d65/mods/pulse). It compares four operations on an Apple M5 running macOS 27.0, using Rust 1.99.1 with `-O` and Horizon `0342a42`. Each bar pair uses its own Horizon baseline. Times are medians of 16 timed runs after one warm-up, with the running order alternating. The chart rounds times to hundredths of a microsecond. The ratios use the original timings.

| Operation | Batch | Horizon | With Pulse | Speedup |
| --- | --- | ---: | ---: | ---: |
| Decode a light packet | Block light changed in all 215 sections | 116,682.3 ns | 72,265.9 ns | 1.61× |
| Mark sections for rebuild | 215 changed sections in a column and their neighbors | 5,608.3 ns | 1,052.9 ns | 5.33× |
| Collect LOD columns | 4,096 light edits, 64 consecutive edits per column | 7,255.9 ns | 1,261.5 ns | 5.75× |
| Clean up server tables | 64 neighboring chunks unloaded, 3,072 entries across three tables | 123,290.2 ns | 3,863.1 ns | 31.91× |

Batch size matters. With one chunk unloaded and the same 3,072 entries, cleanup took 3,176.7 ns on Horizon and 3,194.6 ns with Pulse (0.99×). Both paths include the cost of copying the tables. The section test ends before mesh construction. The [benchmark](#build-and-test) runs without rendering or ticking a world, so in-game FPS, TPS and chunk generation rates remain unmeasured.

### Preparing a frame in tall worlds

This run used the same Apple M5, macOS 27.0, Rust and Horizon revisions as the chart. The times measure CPU work in isolation. The shader rows simulate the active pack name and replay geometry data without executing WGSL. The coverage test builds the set of full-detail columns passed to Horizon's planner. MerryChristmasCraft handles its island coverage separately.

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

## Read the HUD

The first line shows local FPS and the 95th percentile of frame times over the last sample, up to 2,048 frames. The second shows local process memory (RSS) and the particle count (FX). On Linux and Android, `~` marks an estimate from `/proc/self/statm`. The HUD and `/pulse stats` use this counter to avoid scanning every memory mapping on the render or server thread. The server sends a small summary about once a second. A stale server reading disappears after four seconds. F1 and F3 hide the panel.

- **TPS** counts ticks over elapsed time, capped at the configured rate. **MSPT** is the engine's recent average tick duration. At 20 TPS the budget is 50 ms.
- The server's **p95** uses up to 100 completed ticks. Around 95% of the measured ticks took at most that long. A high p95 alongside a low mean suggests intermittent slow ticks.
- **GEN** counts processed chunks, including existing terrain. It shows average chunks per active second or `II` while paused.

Anyone can use `/pulse` or `/pulse stats` to see the server's numbers, including server process memory. The integrated server shares its process with the client.

## Profile a slowdown

The following controls need operator level 2 or cheats in single player. Start a recording just before reproducing the problem.

```text
/pulse profile start
/pulse profile report
/pulse profile stop
```

The default recording lasts 200 ticks, roughly ten seconds at 20 TPS. To record a shorter interval, pass a duration from 1 to 200 ticks, for example `/pulse profile start 5`. Read the report during or after the recording. Use `stop` to end it early. The command shows a preview. Run `/pulse profile report` again for the final hook timings after Horizon drains the buffers. Only one recording can run at a time. A new recording replaces the previous report.

Pulse lists up to three expensive mod hooks, the costliest tick stage, mob type, block entity type and chunk by block entity time. Completed recordings show averages per tick. Times can overlap. The summary stays local.

Horizon collects up to 4,096 calls per thread before it drains the buffers every ten ticks or at the end of a recording. While recording or when calls are missing, Pulse shows the mean time per recorded hook call and the sample count (`n`). Other rows still show time per tick. If calls are missing, try `/pulse profile start 1` during the slowdown and read the report again. Even one tick can overflow on a busy thread.

## Pregenerate chunks

```text
/pulse pregen start 256
/pulse pregen status
/pulse pregen pause
/pulse pregen resume
/pulse pregen cancel
```

The first command prepares a square of 33 × 33 chunks in the execution dimension. The radius is **in blocks**, from 16 to 8192, rounded down to whole chunks. The center defaults to the current position, or world spawn from the console. To choose another center, use e.g. `/pulse pregen start 256 -512 128` for X = −512, Z = 128. Pulse checks the entire square against the world border before starting. Check free disk space before requesting a large area.

Pulse uses Horizon's asynchronous chunk requests. It holds up to 192 tickets, with at most 32 pending, and schedules at most eight requests per tick. It stops submitting new work when average tick cost reaches 80% of the tick budget or the host has no time left. Loaded chunks get another 40 ticks for lighting before release. Horizon handles saving. Completion counts released requests and does not verify each chunk on disk.

Use `/pulse pregen status` to see how many requests are pending and how many loaded chunks are waiting for lighting or their turn to be released. If the last tick hit the load threshold, ran out of time or encountered a refused request, the command explains the delay. The public `/pulse stats` output stays compact.

At or above 80% load, Pulse checks each request every tick for the first eight ticks, then once every four ticks. A ready chunk can take up to three extra ticks to be noticed under load. The 40-tick hold begins on detection. Pulse checks all outstanding requests as soon as load falls and always checks a ticket on its timeout tick. In a simulated queue of 32 older requests still pending after 100 overloaded ticks, this reduced status calls from 3,200 to 800.

Only one Pulse task runs at a time. Pause releases its tickets. Resume retries the unfinished part. A refused, missing or timed-out request never advances the cursor. Repeated refusals or a stall pause the job. Cancellation keeps generated terrain. On a clean shutdown, the world stores the released prefix in `horizon-mod-data/pulse/pregen.txt`. After reopening, the task stays paused until `/pulse pregen resume`. Pulse rechecks the border, requests unfinished terrain again and measures speed from the new session. A crash can lose the cursor. In that case repeat the same center and radius.

Pulse works independently of Horizon's built-in `/pregen` switch. Use one generator at a time, especially when MerryChristmasCraft is still building its island.

## Rendering and server work

Pulse leaves graphics, simulation distance and render distance unchanged. Settings in **Options → Mods → Config → Pulse** control the HUD, six standard optimizations, the GPU profiler and three experimental options. The profiler and the experiments default to off. The retired adaptive settings and `/pulse view` have no effect. Skyreach's independent distant terrain settings still apply.

- **Rain and snow** are grouped by column before Pulse builds a single vertex buffer in Horizon's rain-first order. Pulse reuses the precipitation type for a wet biome only while the block position, biome temperature and frozen modifier match. It reads roof height, biome and light every frame so building a shelter still changes where rain falls.
- **GPU occlusion checks on camera motion** give Horizon's occlusion system another chance to find hidden terrain after a turn of 45° horizontally or 35° vertically, a 12-block climb or drop, or 24 blocks of horizontal travel. This happens at most once per 12 frames when the previous hidden share was below 10%. The original rendering path still decides whether the device, scene and draw count qualify. The flag is restored after the draw, including on an error. A probe costs GPU time in an open scene.
- **Incremental light remeshing** compares incoming light with the column after pending local light edits have run. It skips unchanged sections and leaves a fully repeated packet out of the decoder. Up to eight changed sections use exact two-block mesh borders, even in a tall packet. An interior change can mark one section instead of 27. Boundary changes also mark adjacent sections. The ninth change switches to [packed decoding](#repeated-light-packets). Unexpected channel lengths fall back to Horizon's decoder. Dense packets, custom section geometry and custom tint callbacks use conservative remesh masks. Turning this setting off restores the stock layer decoder.
- **Vertical upload priority** predicts up to eight ticks ahead in worlds over 32 sections tall. During a climb or fall of 0.5–5 blocks per tick the priority center of a queued batch moves at most one section. The upload byte budget, update count, pending meshes and view radius stay intact. Small immediate batches bypass the queue.
- When **Vertical upload priority** is on and the loaded columns are unchanged, Pulse updates queued distances in place in tall worlds. A different chunk map, stale heap entries, a large incoming batch or excess capacity triggers Horizon's regular rebuild. Without a byte limit, queued sections go straight to the normal upload call without a second lookup.

### Shaders and distant terrain

These features run on the stock Horizon build. Pulse checks the running pack's manifest name each frame. Both **Skyreach** and **Scarry Christmas** work with their normal and ray-tracing variants. Neither pack is required.

- **Optimize Skyreach and Scarry Christmas on GPU** is on by default. Change `shader_gpu` and reload the pack or restart the client. On Horizon's loading worker, Pulse checks the validated pack ID, version, shared code and individual file revisions before changing WGSL in memory. It leaves the installed files and manifest untouched. An unknown revision keeps its original code.
  - Terrain and far tiles check whether water or vegetation moves before calculating wind and weather. Above the highest possible cloud shadow the shader skips both shadow texture reads. Distant reflections check the end of the pack's own fade before decoding the surface.
  - In Skyreach, each 8×8 group shares up to 49 decoded Weatherfront cells. Each pixel still takes the same 16 samples in the same order. A different workgroup size keeps the original shader.
  - Fog reuses noise at the same point along a ray. In Skyreach, an upward ray can stop above the mist when sunbeams are off. Fully shaded samples still contribute fog. Lamp halos and waterfall spray run separately. The 4×4 filter evaluates all 16 taps in the original order, skipping the ambient occlusion read for sky pixels that never use it. The sample positions, step counts, LOD coverage and render distances stay unchanged.
  - Skyreach checks the previous frame before blending it with the current one. Pulse finds the closest and farthest of the same 16 samples in packed form, then decodes just those two distances. The age and colour filters stay unchanged.
  - On macOS, Pulse also inlines the two known aggregate initializers in the standard packs to avoid Metal rejecting their global constructors. This compatibility fix remains active with `shader_gpu` off. It requires both original lighting files, so it leaves custom lighting and ray tracing variants alone.
- **Faster entity lighting setup for Skyreach and Scarry Christmas** appends material IDs in draw order when the previous model ends before the new geometry. Pulse checks the CPU and GPU posed vertex streams separately. Overlapping ranges and stale marks go through Horizon's full search. The setting is on by default. Other packs use Horizon's normal path.
- **Coordinate terrain and LOD uploads** reserves time for pending distant tiles when one of these packs is active and the last frame took at least 8 ms of CPU encoding. It caps the automatic near queue at 1.5 ms on that frame. This can move some uploads to later frames. It leaves manual budgets, immediate batches, joins, teleports and queues of 128 or more sections alone. It never removes queued meshes, changes shader options or moves the LOD boundary.
- **GPU timing for Skyreach and Scarry Christmas** asks Horizon to time shader passes while the Pulse HUD is visible. Hiding the HUD with F1 or opening the debug overlay suspends Pulse sampling on the next client tick. It keeps Horizon's sampling interval and any existing F3 or capture timing. After the first samples, the GPU line shows the pass with the highest median time, in milliseconds. The line stays hidden if timestamp queries are unavailable or the pack has no readings. With threaded submission, **Submit p95** shows the 95th percentile of the time the game thread spent waiting for the previous submission before calling the renderer. It includes frames with zero wait and samples up to 2048 frames per second. This can include driver and display delays. GPU pass times can overlap the wait. Timing adds overhead, so turn it off after a diagnosis.
- **Skyreach + Weatherfront** appears when the active Skyreach shader receives Weatherfront's versioned weather data. Pulse reads the marker without writing to the shader parameters. The packs keep control of fog, shadows, light grids and weather.
- **LOD** shows the active tile count. **cache** counts ready entries and **Q** counts near sections queued for upload. An arrow means a far-tile upload is pending. On the MerryChristmasCraft island the label is **MCC LOD**. Pulse samples after the island's planner has put the LOD back. It skips distance and zoom queries while that planner holds the LOD, so the island can select its own altitude band. Other shader packs keep Horizon's normal queue budget.
- When Horizon hands off between full-detail columns and far tiles, Pulse reserves space using the last full-detail count, capped by the current view and resident columns. It still checks each section mask and the current radius. MerryChristmasCraft keeps its separate island planner and altitude bands.
- For local light edits Pulse combines consecutive changes to one column. When a large edit alternates between neighboring columns on multiple floors, it remembers up to 64 exact column coordinates for that batch. Collisions go to the original destination set. This works with either LOD planner, including sources that request every arrival.

### Shared and server optimizations

- A light update to a tall column (over 32 sections) enumerates populated bits in the packet masks. Empty light layers still clear old light. Missing layers still leave it alone. Full light packets use a wider comparison when checking a constant layer.
- For the conservative path, Pulse combines the changed sections and their vertical neighbors in one bit mask. It adds that mask to each of nine columns. At 215 changed sections that takes nine map updates in place of 5,787. All previously dirty sections stay dirty. The same geometry is scheduled and the engine still receives the original change list.
- On a batch unload, the server filters comparator outputs, hoppers and moving pistons once each. For eight or more removals and at least 32 table entries, Pulse uses a 512-byte bit mask if the coordinates fit inside 64 × 64 chunks. Each bit marks one exact column. Sparse gaps stay loaded. Wider batches use a hash set. Single removals keep the direct comparison. The benchmark checks the surviving entries and piston order in 210 batches, including duplicates and negative coordinates.
- A lightning rod search checks only sections intersecting its inclusive vertical radius of 128 blocks, at most 17 per column. Exact distance, surface height and tie order are preserved.
- Pregeneration tracks at most 32 pending slots separately from the 192 held tickets. Ready tickets wait the full 40 ticks and leave in order.

### Tall levels

MerryChristmasCraft uses 215 sections per column, from Y −2032 through 1407. Pulse uses actual column heights and packet offsets, including padding. This works independently of MerryChristmasCraft's two distant terrain bands. Pulse makes no assumptions about sealed floors, underground sky or how fast the camera can move.

### Experimental controls on stock Horizon

Pulse 0.1.0 ships all three options in the native archive. Enable them individually in **Options → Mods → Config → Pulse**. They require the normal launcher step to compile native mods for `0342a42`. Use the same camera path with each switch on and off to check frame time and visual consistency.

- **Refined GPU Hi-Z test** uses Horizon's existing device, bind groups and depth pyramid. It installs compute shaders for section boxes and GPU-driven boxes. When coarse depth contains a mixture of covered and open cells, the shader checks at most 12 finer cells. A hole or a depth tie keeps the box visible. The **Pulse Hi-Z** line indicates that at least one replacement pipeline is installed. Horizon still chooses when to run it. Raster-only devices keep their original path. Validation, allocation or driver errors during creation leave the original pipeline in place. Turn the option off to restore it. Compiling a pipeline may briefly stall the first frame.
- **Vertical mesh job priority** works before upload. While climbing or falling in a tall world it gives earlier turns to the current height and the next two sections along the path. Only already queued, full mesh jobs in the leading column with the same priority can trade turns. Pulse skips busy locks, queues over 64 jobs, stationary players and teleports. The standard vertical upload switch controls a later stage separately.
- **Fast deferred section visibility** uses Horizon's worker pool for up to four pending visibility jobs per handoff. Only a section that Horizon already allows to defer qualifies. Pulse computes the same 36 face connections, caches the last result per worker by exact open-cell bits and returns it with the original sequence number. Normal stale-result checks still apply. The engine's own mesh timing counter does not include jobs run by the Pulse worker source. Full vertex generation stays with Horizon.

### What still requires an engine build

The [native mixin API](https://github.com/horizon-rust/horizon/blob/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/docs/modding/src/concepts/native-route/2-mixins.md) exposes the frame and upload callbacks. Pulse uses those callbacks to access existing compute pipelines and queued jobs. The full mesh worker calls `mesh_reusing` directly and the scheduler selects sections inside `submit_mesh_candidates`. Those functions have no replacement entry in this SDK.

The optional [terrain patch](engine/terrain.patch) also reuses unchanged slabs inside a full mesh and promotes sections before job admission. The [visibility patch](engine/visibility.patch) applies the faster connectivity calculation to full meshes as well. These deeper changes are specific to a separately compiled engine. Neither patch is a prerequisite for installing Pulse.

## Build and test

Install Rust 1.99.1 and the [pinned Horizon mod CLI](../skyreach#build-on-linux). Run from the repository root.

```sh
tools/pulse pack
tools/pulse test
tools/pulse bench /path/to/horizon-at-0342a42
```

The shader regression tests use the Skyreach sources in this checkout. They verify the filter order, animation gates, file revision guards and Metal fallback. An intentional change to those shaders needs a review of the corresponding Pulse revision markers.

The script copies the shared settings module, fetches the pinned SDK as needed and checks the package. This CLI writes the source archive before reporting that native replacements need the launcher. The pack step accepts only that specific diagnostic and validates a freshly written archive. Copy `dist/pulse.hmod` into the instance's `horizon-native-mods` folder, replacing any older Pulse. Enable and build native mods in the launcher. For a separate local test installation, `tools/pulse native` calls the launcher's native builder. Dedicated hosts need a [native server export](https://github.com/horizon-rust/horizon/blob/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/docs/modding/src/how-to/native-mods/12-standalone-server-export.md) with Pulse. Each of the eight fingerprinted overrides needs exclusive access to its function. Review and recompile them before updating Horizon.

To test the two Pulse compute pipelines against stock Horizon code, set `PULSE` to the absolute path of this directory and use a separate clean Horizon source checkout at `0342a42`. The [test patch](engine/hi-z-tests.patch) changes tests only. It checks installation, restoration and output on a real adapter. The test binary is only for development.

```sh
git apply --check "$PULSE/engine/hi-z-tests.patch"
git apply "$PULSE/engine/hi-z-tests.patch"
PULSE_HIZ="$PULSE/mod/src/native/hi_z.rs" HORIZON_GPU_TESTS_REQUIRE_ADAPTER=1 \
  cargo +1.99.1 test --locked -p horizon-client-render --lib -- hiz_ --nocapture
git apply -R "$PULSE/engine/hi-z-tests.patch"
```

To test both optional patches from an unmodified Horizon checkout at `0342a42`, set `PULSE` to the absolute path of this directory and run the following. The GPU tests require a compatible adapter.

```sh
git apply --check "$PULSE/engine/visibility.patch" "$PULSE/engine/terrain.patch"
git apply "$PULSE/engine/visibility.patch" "$PULSE/engine/terrain.patch"
HORIZON_GPU_TESTS_REQUIRE_ADAPTER=1 cargo +1.99.1 test --locked -p horizon-client-render --lib -- \
  pulse_ hiz_ order_column_sections row_masks_match submit_mesh_candidates visibility_tests pending_uploads
```

The benchmark uses a temporary copy of the pinned SDK source for the visibility patch. Timings are medians after one warm-up, alternating order. No frames, shaders or server ticks run during these tests.

- The upload test uses Horizon's heap, slab and index with a synthetic column grid and mesh buffers. It compares all uploads, replacements and leftovers under count and byte limits. The timed rows move the origin through 64 heights with fixed membership and no arrivals.
- The entity test replays both vertex streams through the pinned run merger and checks all material IDs, including cut-backs and empty models. Each timed batch submits 512 runs with a simulated active pack name.
- The LOD coverage test moves the view by a chunk over a grid of full 215-section columns. Separate checks cover partial columns, teleports and shrinking views. The LOD edit rows use 4,096 edits. A run stays in one column for the given number of edits. A cycle visits that many columns in turn.
- The remaining tests compare visibility masks, light values, remesh lists, block data and piston order. The unload test includes cloning the tables on both sides.

For an in-game check, use a disposable save. Compare the same seed, position, camera path, time, weather, resolution and hardware with Pulse disabled and enabled. Keep Skyreach settings fixed. When moving a detached camera between scenes, move the player with it and wait for uploads to finish. A room outside the player’s full render distance can lose torches and show coarse shadows even with Pulse disabled. Visit the surface, a vertical shaft, the lowest and highest sections and a cave. Toggle lights across section boundaries, check chunk reloads with hoppers and pistons, and compare screenshots, frame p95, TPS and tick p95. Run a small pregen, pause, verify that the count stays put, resume, save and reopen the world. Check the engine patch separately.

With an English test world running and commands enabled, run `python3 mods/pulse/tests/check_profile.py --socket /path/to/ctl.sock` with `horizon-ctl` on your PATH. It stops a recording early and checks that a one-tick capture can start immediately.

To check compatibility, enter a clear Skyreach scene, add Weatherfront and then switch the shader pack off. Check the weather label against the active weather source. In MerryChristmasCraft, follow a lift between the surface and Inner Earth and return. Look for an accurate LOD count when tiles return. Compare manual upload limits with automatic scheduling and verify that a growing queue drains after motion stops. Enable GPU timing on a device with timestamps, capture the same scene twice and verify that disabling the profiler leaves the normal F3 timing controls intact.
