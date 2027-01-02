# Skyreach visual regression tests

Run [the automated tests](README.md#build-on-linux) first. Use a disposable
world for the scenes below. Several commands replace large areas of terrain.
Run shell commands from the repository root unless a scene says otherwise.

- [Coast and ice](#test-scene), [places with their own air](#places-with-their-own-air), [sand](#sand-at-the-waterline), [snow banks](#snow-banks) and [dimensions](#dimension-changes)
- [Clouds](#clouds-through-openings), [water optics](#water-optics), [waterfalls](#spray-regression) and [lava](#lava-flow-regression)
- [Hand lighting and camera motion](#hand-lighting-and-camera-motion), [lamps](#lamp-regression), [the edge of the lamp map](#the-edge-of-the-lamp-map), [redstone torches](#redstone-torches-behind-a-fence) and [light leaks](#light-around-a-corner)
- [Stained glass](#stained-glass), [beams in a hall](#beams-in-a-long-hall), [coloured crystals](#light-through-crystals), [fulgurite](#reflected-light-from-fulgurite), [mirrors](#beams-from-mirrors), [skylight](#daylight-in-a-tunnel), [pits](#the-sky-over-a-pit) and [fog](#fog-in-custom-dimensions)
- [Ray tracing above distant terrain](#ray-tracing-above-distant-terrain), [hidden terrain](#terrain-hidden-behind-terrain) and [lamp rays on leaves](#lamp-rays-in-a-thicket)
- [Rain in a tunnel and snow at a platform edge](#weather-on-sheltered-stone-and-snow-banks)

## Test scene

On seed 24, look west from 928, 71, -388 at time 11800 for the coast in the
README. For the ice test, put ice, packed ice and blue ice side by side under
an open sky. Cracks and snow should cross both joins. For LOD, compare clear
weather with a thunderstorm in a snowy biome after 11 seconds.

For sheltered ice, extend a roof over half of the same three strips. Move
under the roof and check that the cracks stay in place as the snow fades.

Start with both fluid switches off on the shader pack's **Experimental**
page. Check the swell, reflections and visible sand at the lake. Inspect a
stepped stream from both sides. The outline should follow the blocks and
the animated streaks should travel down the faces. Look through the moving
water at straight seams in a brick wall. The seams should stay straight
across the slopes and the vertical faces, including beyond 30 blocks.
From 7 to 22 blocks away the seams across the current should fade into
the water. The ones along it should stay in place.

Compare a cascade over at least eight steps from 60, 35, 20 and 7 blocks,
then move towards it without stopping. From 20 blocks on it should read as
falling water. Faint streaks should run down the treads and the risers in
one line and no stripes of the steps should show. The stream should not
become brighter or darker on the way. Let a second stream fall freely in
front of a lake with a sandy bed. The water of the lake should stay
visible behind it, without pale patches.
Lava should use the animated block texture. Turn on **Rounded streams
and waterfalls** alone and keep **Water quality** at **Realistic**.
The lake and lava should look
the same. Let an 11-block-wide sheet fall 18 blocks into a pool. View
it from 20 blocks away and then from the side. Check that the pool stays
visible through the moving strands and that foam spreads outside the sheet.
Look down across the top corner and check that each strand continues over
the lip. Follow it into the pool and check for straight lines in the foam.
Repeat with a two-block drop. It should have little spray. Look away and
back again to check that old patches of foam do not linger.

With the same switch on, let one stream run down at least eight steps,
turn a corner halfway and end in a pool, and let another cross six level
blocks before it drops four blocks off a ledge. View them from 7, 20, 35
and 60 blocks, then move towards them and fly past without stopping. The
slope should keep its streaks and its colour all the way. Look for
stripes of the steps, a dark line at each step, loose triangles at the
bend and a ring that travels over the water 14 to 22 blocks from the
camera. The level stream should stay clear, with no band across it.

Turn **Rounded streams and waterfalls** off and **Experimental lava** on.
The stream should return to its block outline and all spray should clear.
View a lava stream from the front and from above. The folds should move
downhill and continue into the pool. Check both faces of an outside
corner, then watch the crust turn on the level surface. Place magma blocks
and a campfire nearby to check that neither takes on the flowing pattern.
Enable both effects together and then disable both. Check that the two
switches remain independent after reloading the world.

### Approaching distant terrain

Use seed 24, clear weather, time 4150, render distance 6 and LOD distance
128 with Full far detail and zoom detail enabled. Leave adaptive range on.
Compare two fresh launches with **Experimental → Terrain detail ahead**
off and on. A profile containing only the old `travel_detail = true` must
start with the experiment off.

1. In spectator mode run `tp @s -130 133 -10 -151 8`. Wait for the shader
   and at least 99% of `lod.detail_target_columns` in `lod.refined_samples`.
   Hold forward for nine seconds. Record the moving view, starting and
   ending `horizon-ctl status` and the final coordinates.
2. Compare the change in `lod.mesh_jobs_queued` and `lod.target_tiles`.
   By default, starting a walk should avoid a sudden increase of hundreds
   of target tiles. Both runs should keep the effective 96-chunk range.
   Check for gaps, grass appearing in straight rows, bright seams, and
   trails along the skyline. Check the same route with Pulse enabled.
3. Stop, turn in place and take one sideways step. After outstanding jobs
   settle the target tile count should remain stable. Walk ten blocks
   sideways. Only the experiment should reorient the finer area.
   A spyglass should refine the view
   even when looking back. Repeat with Reduced to check the normal budget.
4. On foot, check tall grass in the wind and with waving off. The halves
   must stay together. Watch for grass height changes during a lightning
   strike. With LOD off or the pack alone, grass keeps its full height.

### Two-chunk surface comparison

Use a copy of the seed 24 world in single player, clear weather, time
4150, Full far detail, Skyreach, Weatherfront and Pulse. Set the normal
render distance to 2. Wait for the shader pack and terrain before each
capture. Repeat with render distance 12 and then 2 from the same poses.
Keep the player at the camera for the streaming comparison.

| Spectator teleport | What to compare |
| --- | --- |
| `tp @s -306 107 -452 -55 15` | Flowers, tall grass, birch leaves, shade at the foot of the oak |
| `tp @s -364 115 -367 -55 15` | Thin snow over dirt, water colour across the river and spruce crowns |
| `tp @s -115 105 -56 -153 15` | Snow edges and shadows across the slope |
| `tp @s 43.5 77 -1358.7 -74 5` | Meadow with pumpkins, acacia and scattered flowers at time 1400 |
| `tp @s 270.77 90 -1098.7 179 9` | Long tree shadows and the ridge behind the river at time 1150 |

1. At RD 2 check `horizon-ctl memory`. When standing still in this area
   the client should still hold 49 columns including the neighbour ring.
   Up to 504 extra level-zero surfaces fit between the 5×5 near square
   and the 23×23 surface square. The two inner rows can hold 24 more
   meshes at RD 2. On reversal up to three outer rows may still be cached.
   The integrated server can hold 841 columns including the
   generation margins here. With Reduced, check the extra area is released
   after the two-second timeout and normal streaming unloads.
2. Fly from `-306 85 -452 -55 0` with `horizon-ctl move forward 9`.
   Check for a whole field pulsing at a chunk crossing, water turning
   flat blue and shadows from trees that disappeared. Turn around and
   wait for outstanding work to finish.
3. In a disposable world, place and remove a tree four chunks away
   with commands while keeping the player still. Check the crown, trunk
   and ground shadow update together. Switch to Reduced detail and back,
   then change dimensions and check for stale geometry.
4. Fly forward through the meadow for seven seconds at time 1400. Record
   the moving camera and check the same route again with a fixed camera.
   The last blades should taper away before a row of tiles changes.
   For a closer look at the new outer rows, return to the meadow pose,
   set time to 6000 and use
   `horizon-ctl camera pose 43.5 78.62 -1358.7 -70 2 --fov 10`.
   The upper terrace below the trees should show grass and flowers.
   Move forward for five seconds with the camera fixed. Check that the
   grass fills in smoothly and run `horizon-ctl camera off` afterwards.
5. At the river, pan across the skyline with the sun low and move back
   and forth across a chunk boundary. Check that the shadow stays on the
   same side of each tree. Disable LOD, then re-enable it and check that
   no old silhouettes remain. Run `uv run mods/skyreach/shaders/tools/check_lighting.py`
   for a GPU comparison with a known ridge and two camera origins.
6. Look at a tower or a mountain 300 to 1,500 blocks away at time 1000,
   from its shaded side. The shadow should start at the foot of the
   blocker and end in a soft tip, without gaps. Walk into it: a mountain
   outside the shadow map should shade the ground around you as well, with
   no ring of light around the camera. Run `time set 11000`. Within a
   second the shadow should lie on the other side. Let the time run and
   check that it grows without jumps. Watch a tower against the rising
   sun from time 23150 to 23450. The light in the air and the sun's path
   on the water should come up slowly. A tower that stands in a lake should
   cut its whole shape out of the sun's path on the water. Then fly
   backwards and up from a snowy slope, 200 blocks in five seconds. No
   patch of it may turn from sunlit to shaded from one frame to the next.
7. Use `tp @s 304.96362 106.30784 -1408.07127 55.867615 1.050012` at
   times 3091, 6000, 11000 and 12000. Compare the shaded forest on the
   left and the island across the river. Both should retain relief while
   the horizon fades. Fly up 40 blocks and back. Look for an opaque veil
   following the camera. Repeat with low and high mist quality, then with
   rain to confirm the denser weather still obscures distant hills.

### Cave below the mineshaft

Use the same seed and settings in spectator mode. At time 214101, run
`tp @s 549.20023 -35.97845 -939.21965 -173.10367 -0.9`. Compare RD 2 to
RD 12. The lava should continue up the left slope, the mine supports
should reach the rock and the far wall should close the chamber. Look
for a grey opening or black void at the edge of the near chunks.

At RD 12, teleport to `549.20023 148 -939.21965` and return to RD 2.
Let the surface settle. Repeat the underground teleport without moving
sideways. The existing tiles should gain the cave walls while the client
still has 49 columns. Fly forward for four seconds, reverse and check
both sides of the handoff. Return to the surface and check the canopy.

### Distant cave lights

#### Lichen during a flight

Use a disposable copy of the seed 24 world in spectator mode at RD 2,
1705 × 835, with the HUD hidden. Run `time set 271268` and
`tp @s 516.23748 22.13385 -1579.31726 268.79718 11.55008`. The eye is
inside stone. The view through the back of the rock is intentional for
this test. Wait for the chunks and lighting to settle, then run

```sh
python3 mods/skyreach/shaders/tools/check_lamp_approach.py rd2 --socket /path/to/ctl.sock
```

Repeat at RD 12 with a separate output directory. With Pulse installed,
repeat once with its `shader_gpu` option disabled. The script moves only
the camera, returns to the player and checks the same three patches of
stone beside the submerged lichen. Neither the engine tint grid moving
at X 496 nor the local visibility fade near X 507–517 should switch the
lamp colour or cause a sudden change in brightness. Omit `--socket` to
recheck existing captures.

#### Lichen and lava below the mineshaft

In the mineshaft cave at time 239393, use the default lamp options, turn off
the HUD and capture at 1705 × 835. Run
`tp @s 545.68038 -37.47351 -938.59657 12.89638 -0.3` and set the camera
with `camera pose 545.68038 -35.85351 -938.59657 12.89638 -0.3 --fov 66`.
Wait for the meshes and exposure to settle at each render distance.

```sh
python3 mods/skyreach/shaders/tools/check_lamp_lod.py rd2.png rd12.png
```

At RD 2 move the camera to `541.31266 -35.85351 -919.52294`, keeping its
angles and field of view. Capture again after moving the player directly
below the camera at Y −37.47351. Keep both lichen patches green and the
lava orange as the near mesh takes over. Check for stripes in the lava
light and repeat in reverse. Run `camera off` to return to the player.

### Jungle flight and canopy shadows

In a copy of the same world, use spectator mode at RD 2 and Full detail.
Set clear weather, freeze time at 4237 and start at
`tp @s 467.726 156.25 -1453.085 7.646 10.5`. Fly forward across the river
and back. Check the tall trunks on the left skyline and the small trees
on the point by the water. Repeat after reopening the world.

To separate a change of mesh from camera motion, use
`horizon-ctl camera pose 467.726 157.87 -1453.085 7.646 22 --fov 70`.
Move the player with `horizon-ctl tp` while keeping the camera there.
For steps 0 through 63 and back, set X to 468 minus half the step
rounded down, Y to 156.25 and Z to −1453 plus four times the step.
Capture each pose at 1440×810. Watch for extra crowns above the river
and blocks of shadow disappearing under the trees as the near mesh
takes over. Run `horizon-ctl camera off` afterwards. A first visit to
unexplored terrain may still refine a preview when generation finishes.

### Jungle light

On the same seed, visit `414 75 -1193 72 8` at times 1000, 5600 and
15100. Compare the sunlit leaves with the shaded trunks and check that
the river remains visible between them. At `391.5 77 -1197.5 -55 0`,
face the sunrise and check that shafts break at the leaves. Fly up
above Y 120 and back down. The extra haze should ease away above the
crowns, and diving should immediately restore the underwater palette.

### Places with their own air

On seed 24 in clear weather, compare **Biome atmosphere** off and on from
these eyes (`horizon-ctl camera pose`, with the player at the same spot).
Give the terrain time to load first.

| Dimension | Pose | With the option on |
| --- | --- | --- |
| Overworld | `3850.5 69.02 760.5 30 4` | Pale gold horizon, deep blue overhead, the nearest 60 blocks clear |
| Overworld | `3850.5 69.02 760.5 300 2` | The far shore fades into the same dust as the sky, without a pink band |
| Overworld | `3062.5 124 -1048 5 -4` | Pale garden: white mist behind the nearest trunks |
| Nether | `90.5 68.1 -7.5 285 2` | Crimson forest: red air, lava and glowstone stay bright |
| Nether | `80.5 37.62 172.5 240 3` | Basalt deltas: grey ash, lava orange up to where it fades |
| Nether | `561.5 71.1 270.5 190 0` | Soul sand valley: cold and wide, lava falls orange |
| Nether | `67.5 43.62 63.5 315 0` | Nether wastes: rusty air, shimmer over the lava |
| Nether | `-71.5 42.1 -157.5 10 -2` | Warped forest: dark plum air, turquoise plants |

1. At the first pose take times 1500, 6000, 11500 and 18000. Morning and
   evening are golden, noon pale and the night cold and clear. The sand
   should shimmer in the distance at 6000 only. In the garden repeat with
   times 12600 and 18000 and in rain. The mist should stay as bright as
   the sky.
2. With Weatherfront, run `weather thunder` in the desert and wait until
   the sandstorm is there. Off and on should look the same. Run `weather
   clear` and watch the desert's air return within a few seconds.
3. In spectator mode fly west from `3770 84 760 90 4` across the beach into
   the forest. The air should change over about five seconds without a
   jump. Repeat from `3830 84 780 135 4` over the river, where the dust
   should stay, and in the Nether from `66 63 110 191 0` into the crimson
   forest.
4. Set render distance 4 and LOD distance 0. The land should end in dust
   and not in clear air.
5. Look at a wall in a closed house, a lamp in a cave below the desert and
   the bed of the river from under water. They should match the picture
   with the option off. Show the HUD and hold an item in front of hot air.
   Neither may bend.
6. In the snowy plains at `-23.5 100 80.5 90 -8` go through several days in
   clear weather at times 9500, 12300 and 17000 (look east for the moon).
   On about six days in ten a thin ring with a faint red inner edge stands
   around the sun or the moon. It fades within seconds when clouds
   close in, and in a warm biome.
7. Turn the option off and compare with a build without it from the same
   poses. Set **Cloud cover** to 0, turn off **Wind in plants and water**
   and freeze the ticks, or clouds and their shade differ every time. The
   two builds should differ no more than two pictures of the same one.

### Clay and suspicious sand beside sand

Lay stripes of sand, suspicious sand, clay and gravel next to each other, one
half dry and the other under two blocks of water. Look down at them in clear
weather at time 4500. Suspicious sand should have the same brightness as sand.
Clay should be darker than sand, also under water. It used to shine on the
bed of rivers.

### Sand at the waterline

Use a disposable creative Overworld with the native mod. Hide the HUD,
empty both hands and set a 70° vertical field of view at 1280 × 720.
This raised beach checks water contact well above sea level.

Slopes, ripples and grains on sand are off for now (`SAND_BANKS` in
`snow.rs`, `LOOSE_SAND` in `sand.wgsl`). Until they are back, expect square
steps and skip the checks of the first mound, the red slope and the skirt.

```mcfunction
gamerule minecraft:advance_time false
time set 9300
weather clear
fill -23 124 -18 23 126 22 stone
fill -23 127 -18 23 127 22 sand
fill -23 128 -18 -1 128 22 water
fill 0 128 -18 22 128 22 sand
fill 23 128 -18 23 128 22 stone
fill 4 129 -18 20 129 22 sand
fill 5 130 -18 20 130 22 sand
fill 6 131 -18 20 131 22 sand
fill 7 132 -18 20 132 22 sand
fill 11 133 -18 14 133 22 red_sand
fill 12 134 -18 14 134 22 red_sand
fill 13 135 -18 14 135 22 red_sand
fill 1 129 1 2 129 3 sand
fill 1 129 8 3 129 10 sand
fill 0 129 11 2 129 16 sandstone
tp @s 2.5 129 -5.5 0 15
```

Wait for chunk meshes and exposure to settle. Take PNG screenshots from
these camera poses, then repeat with ray tracing enabled after restarting.

| File | X | Y | Z | Yaw | Pitch |
| --- | ---: | ---: | ---: | ---: | ---: |
| shore.png | 1.5 | 133 | -3 | 0 | 90 |
| offset.png | 1.75 | 133 | -3 | 0 | 90 |
| step.png | 0.1 | 132 | -3 | -48 | 24 |
| red.png | 8.5 | 133.6 | -3 | -46 | 17 |
| coast.png | 1.5 | 130.6 | -4 | 0 | 12 |
| mirror.png | -4 | 129.5 | -4 | -38 | 4 |

```sh
python3 mods/skyreach/shaders/tools/check_sand.py /path/to/screenshots
```

The check compares the wet edge to the dry beach, aligns both overhead
views and checks for dark cracks at the end of the first mound. Inspect
the red slope and the boundary with sandstone. Different materials keep
a vertical edge. Switch to rain at the coast and wait ten seconds. Check
the transition to darker sand and the reflection from the water, then
restore clear weather. Remove the near mound and check the skirt disappears.

### Snow banks

Start with **Mods → Skyreach → Experimental → Smooth snow banks** off.
Check for ordinary flat snow layers and vertical block sides at the
test site below. Enable the option and wait for the already loaded
sections to rebuild. Run the bank checks, then turn the option off.
The slopes should disappear without rejoining or editing any blocks.
Try snowfall in both modes. Snow particles should stay visible.

Use a disposable Overworld on seed 24 with the native mod, the default pack
settings and a hidden HUD. Set clear weather, freeze time and use spectator
mode. Stand at (0.5, 172, -5.5) and let the chunks load. These commands
replace blocks in the test area.

```mcfunction
time set 9950
fill -23 169 -19 23 171 24 minecraft:snow_block
fill -16 172 -14 16 178 19 minecraft:air
```

Capture 1728 × 972 screenshots with a vertical field of view of 70. Save
`top.png` at camera pose `0.5 176 -4.5 0 90` and `shift.png` at
`1 176 -4.5 0 90`. The detail should follow the ground during the move.

```mcfunction
time set 10000
fill -14 171 -14 14 171 19 minecraft:grass_block
fill -1 172 0 0 172 0 minecraft:snow_block
```

Set the camera to `0 175 -4 0 32`. Save `pair.png`, run
`setblock 0 172 0 minecraft:air`, wait two seconds and save `single.png`.
The original pair crosses a section boundary. The remaining block should
have a rounded skirt fading into grass on the newly exposed side.

```sh
python3 mods/skyreach/shaders/tools/check_snow.py /path/to/screenshots
```

Repeat with RT on and off. Check the same edge on planks, stone, a top
slab and glass. Look at a path and a bottom slab from the side to check
that the snow meets the lower surface without a gap.
Put one, three, five and seven layers in adjacent rows and
look along the steps with a lantern at one end. Check for holes at corners
and lighting seams across the banks.

On unmodified terrain at time 3510, look from
`-184.635 69.30 -225.417 -54.45 30.15`. Thin snow on grass should cover
the dirt between ledges and wrap around grass tufts. Look from
`-181 68.65 -229 -19 10` to check for gaps along the slope at eye level.
These banks change the surface mesh only. The original blocks still
determine where players can walk.

Check the side profile across the section boundary at Y 176. Run these
commands in order, waiting for the terrain to update after each one.

```mcfunction
fill -12 172 -11 11 182 10 minecraft:air
fill -12 172 -11 11 173 10 minecraft:snow_block
fill -3 174 0 2 174 6 minecraft:snow_block
fill -3 175 1 2 175 6 minecraft:snow_block
fill -3 176 2 2 176 6 minecraft:snow_block
fill -3 177 3 2 177 6 minecraft:snow_block
```

Look from `7.5 177.25 -2 55 14`. The shoulder should meet the uphill
slope without a horizontal seam. Remove the top row and check that the
lower half updates too. Then test stairs from `4.5 173.5 -2 53 15`.

```mcfunction
fill -12 172 -11 11 182 10 minecraft:air
fill -6 171 -4 6 171 9 minecraft:spruce_planks
fill -4 172 0 3 172 0 minecraft:oak_stairs[facing=south]
fill -4 172 1 3 172 4 minecraft:snow_block
```

Both treads should catch snow. Clear the last fill with air and check
that both treads are bare again.

### Falling rain and snow

Use a disposable Overworld on seed 24 with Skyreach and Weatherfront, a
hidden HUD, 1280 × 720, vertical FOV 70 and **Rain and snow** set to **High**.
Keep the player near the camera so the two sample the same biome.

```mcfunction
gamemode spectator
gamerule minecraft:advance_time false
gamerule minecraft:advance_weather false
time set 5500
tp @s 928 141 -388 90 2
fillbiome 912 132 -404 944 156 -372 minecraft:plains
weather rain
```

Set camera pose to `928 143 -388 90 0`. Wait seven seconds after each
weather command and at least two seconds after moving or placing blocks.
Take two frames about a quarter second apart for each row, named
`rain-a.png`, `rain-b.png` and so on. Keep the camera still during each pair.

| Pair | Change from the previous pair |
|---|---|
| rain | Initial view |
| glass | `fill 911 146 -405 945 146 -371 minecraft:glass` |
| roof | Repeat the fill with stone |
| desert | Repeat the fill with air, then repeat the biome command with `minecraft:desert` |
| snow | Repeat the biome command with `minecraft:snowy_plains` |
| up | Set camera pitch to −90° |
| whiteout | Return pitch to 0° and run `weather thunder` |
| clear | Run `weather clear` |

Run `python3 mods/skyreach/shaders/tools/check_precipitation.py /path/to/shots`.
The sky should contain moving highlights during precipitation, including
directly overhead. Check that the band below the glass roof stays dry.
Repeat with Weatherfront disabled to exercise the game’s precipitation data.

At camera pose `-181 68.65 -229 -14 5` with the player there, change
from rain to thunder. Watch a full gust pass across the snow. The trees
should recede into haze and reappear as the wind dies down.
Look for crystals moving nearly horizontally close to the ground and
larger flakes turning more slowly above them. Check for sudden edges
in the drifting snow along the steps on the right.

To measure the change in visibility, keep thunder active on seed 24
at time 5500. Wait seven seconds, then use a fixed pose with pitch 3°
and capture a full cycle with the HUD hidden.

```sh
horizon-ctl camera pose -181 68.65 -229 -14 3 --fov 70
horizon-ctl export start gust --size 1280x720 --fps 30 --frames 540
python3 mods/skyreach/shaders/tools/check_precipitation.py /path/to/shots --gust /path/to/exports/gust
```

In a blizzard a distant mountain disappears as a whole. Where snow falls
over a range of mountains, stand on low ground a few hundred blocks away
with distant terrain on and run `weather thunder`. Record from the first
flakes until the storm has settled, then raise the contrast, for example
with `magick frame.png -level 15%,65% out.png`. Ridges must not show as
pale shapes against the clouds or as bright lines, neither while the storm
builds nor when a gust comes or goes. Snowfall without thunder keeps its look.

With distant terrain off, stand on a cliff or fly at about y 100 in the same
storm and look along the horizon, pitch 8°, with the contrast raised as above.
The white must go over from the sky to the land without a line, also in a gust.

Start a storm with a low sun just above a ridge, for example at time 11900. The
square of the sun and the ridge should vanish together: no piece of the sun,
cut off along a ridge that can no longer be seen.

Rise through the clouds while it snows or rains, in spectator mode from y 150
to y 320. Flakes and drops should thin out towards the tops of the clouds and
be gone above them. On a peak inside a cloud it still snows. In a blizzard it
snows at every height. Repeat with **Rain and snow** set to **Vanilla**.

In clear weather compare `-181 103 -229 -14 -18` at 5500 with
`-181 110 -229 90 -17` at 11200. Check for rounded cloud tops, shaded
undersides and bright edges toward the sun. Start a snowfall and tilt
up to check the relief under thick clouds. Repeat at **Low** and **High**.

Return to the coast. Look down at the water from `922 64 -386 90 28`.
Check that drops bend the reflection, that only part of each ripple
catches the light and that the ripples fade as the rain stops.

With rain active in plains at time 8200, use `922 63.34 -386 90 14`
and FOV 48 for a close view. Record at 60 fps. Step through the first
quarter second of several impacts. A descending drop should finish at
the centre of a ripple. Small beads should rise, slow down, then fall
as the ring spreads. Check for square particles obscuring the contact.
Move sideways over the water. Streaks should tilt with the movement
while the ripples stay in place. Compare **Medium** at the same spot.
It should keep the ripples and omit the extra beads.

### Dawn opposite the sun

On seed 24 at time 23300 in clear weather, look west from
`-23.5 100 80.5 90 8`. The band of sky between the horizon and the pink
belt above it is slate blue, not teal, and distant hills fade into it.

### In the shade of a cloud

On seed 24 at time 6000 in clear weather, look from
`-1799.5 92 -639.5 108 9` and wait until a cloud covers the trees. Run
`tick freeze`. The shaded trees are much darker than those in the sun, but
keep their colour and detail. The light in the shade is neutral, not blue.
At night clouds still darken the ground. In settled weather clouds are
rare, most of them come in the two minutes after rain. To keep them there
for a test, raise `DRY_COVER` to 0.62 in a copy of the pack.

### Swamp water

On seed 24 at time 5000 in clear weather, look from
`-1799.5 92 -639.5 108 9` and from `-1830.5 64.2 -630.5 108 12`. Swamp water
should be brown-green and hide its bed within two or three blocks. Cross
into another biome: the colour changes gradually, and oceans, rivers and
warm lagoons stay blue.

Dive at `-1835.5 61.3 -632.5 108 5`. The water around the camera has the
same brown-green colour as seen from the shore and hides everything beyond
about 15 blocks. Under the sea it stays blue and clear.

### Daylight in the rain

On seed 24 run `time set 5000` and `weather rain`, wait 25 seconds and run
`tick freeze`, so that the clouds stand still. Look from
`600.5 115 568.5 280 8` over the meadow and from `488.5 84 -527.5 255 8`
over the birches, both at FOV 70. The grass should read as green and the
forest floor stay visible, much brighter than at `time set 18000`, while
the sky keeps its folds. Unfreeze and run `weather thunder`: the same
views get much darker. Repeat in the snow at `-181 110 -229 90 5`.

### Snow from inside a cloud

Find a snowy slope with a wide view and the ground below y 130. Run
`weather rain`, wait 45 seconds and freeze the simulation. Rise from
y 150 to y 420 in a held 60 FPS export, once in 270 frames and once in 90.
The snow should pass from in front of the clouds to behind them while
the cloud base goes by, with no frame in which the picture jumps, y 192
above all. Inside the cloud no thin bright line may follow the ridges
and the horizon that it hides. Repeat with `weather thunder`, with
**Weather** off in Weatherfront's settings, and without ray tracing.

### Lightning

Use the same world, resolution and field of view as for falling rain.
Keep **Less flashing** off for the first capture.

```mcfunction
time set 12000
tp @s 928 71 -388 90 2
fillbiome 912 60 -404 944 84 -372 minecraft:plains
weather thunder
```

Set camera pose to `928 72 -388 90 -11` and wait eight seconds. Start a
held 162-frame export at 30 fps. Step 72 frames, wait for the export to
hold, run `summon minecraft:lightning_bolt 879 68 -375` and step 90 frames.
Pass `--strike /path/to/export` to the precipitation check above to test
the width and movement across the sky of the main channel and its disappearance.
Check that the branches fade towards their tips, the trees hide the foot
and return strokes take the same path. Only the first stroke lights the
whole picture. The return strokes that follow within a second stir its
fading light, so the picture must not blink. With **Less flashing** on, the
strike should leave only a soft glow. Switch packs to check that Horizon
draws its own bolt again.

Strike once more while the storm is young: run `weather clear`, wait two
minutes, run `weather thunder` and summon the bolt five seconds later, so
that it rains under a sky with gaps between the clouds. During the flash
those gaps must stay smooth. No outline like a distant mountain may
appear in them, and the sun must not shine through one. In the first
frame of the flash distant land in the haze must light up all at once,
without dots on its walls or bright lines along its edges.

Repeat the capture at render distance 8 with a strike 110 blocks away.
Horizon draws bolts only up to 64 blocks there, but the Skyreach bolt and
its flash must still appear one frame after `status` reports the bolt.

### Weather on sheltered stone and snow banks

Use a fresh disposable Overworld on seed `318692349366415` with Skyreach
and Weatherfront, default graphics, Creative mode, a hidden HUD and a
70° vertical field of view. Capture 960 × 620 frames after the weather settles.
Keep the shaft behind the camera open so the viewer receives some skylight.

```mcfunction
gamerule minecraft:advance_time false
gamerule minecraft:advance_weather false
time set 11400
weather rain
fill -1 57 -28 -1 68 -28 minecraft:air
fill -1 57 -28 2 58 -28 minecraft:air
fill 2 48 -28 2 57 -28 minecraft:air
fill 2 48 -28 12 49 -28 minecraft:air
tp @s 2.3 48 -27.567 -84.9 11.4
```

Save `tunnel.png`. The ceiling should stay dark towards the back without
bright rings. Run `tp @s -0.7 57 -27.5 -90 0` and save `granite.png`.
This upper passage receives sideways daylight almost as bright as the
sky. The granite ceiling and right wall should stay dry. To check that
exposed surfaces still reflect rain, return to the first camera position
and remove the roof with `fill 2 50 -28 12 95 -28 minecraft:air`.

```mcfunction
time set 3000
gamerule minecraft:random_tick_speed 0
gamerule minecraft:max_snow_accumulation_height 3
fill -11 140 -11 11 140 11 minecraft:spruce_planks
fillbiome -12 132 -12 11 163 11 minecraft:snowy_plains
fill -11 141 -11 11 141 11 minecraft:snow[layers=3]
tp @s -10.0 141.25 -6.4 180 52
```

Save `snow.png` during snowfall. The outer strip of snow should meet the
flat layers without a vertical line through the centre of the frame.

For `concrete.png`, keep ambient occlusion on. Centre the camera between
two identical walls under an open shaft. Wait for rain to settle. Both
walls should darken smoothly at the far corners without a diagonal stripe
where the upper and lower blocks meet.

```mcfunction
time set 11400
weather rain
fill -2 56 -29 16 59 -27 minecraft:light_gray_concrete
fill -1 57 -28 -1 68 -28 minecraft:air
fill -1 57 -28 2 58 -28 minecraft:air
tp @s -0.5 57 -27.5 -90 0
```

```sh
python3 mods/skyreach/shaders/tools/check_weather_surfaces.py /path/to/screenshots
```

### Dimension changes

Use a disposable local world on seed 24, spectator mode, clear weather,
a fixed clock, hidden HUD, default shaders, eight render chunks and
automatic distant terrain. Create a test datapack with three flat worlds
in `data/skytest/dimension/`. Use this definition for `plain.json`.
For `the_nether.json` and `the_end.json`, change only the type to
`minecraft:the_nether` and `minecraft:the_end`, respectively.

```json
{
  "type": "minecraft:overworld",
  "generator": {
    "type": "minecraft:flat",
    "settings": {
      "biome": "minecraft:plains",
      "layers": [
        {"block": "minecraft:bedrock", "height": 1},
        {"block": "minecraft:stone", "height": 115},
        {"block": "minecraft:gold_block", "height": 1}
      ],
      "lakes": false, "features": false, "structure_overrides": []
    }
  }
}
```

Visit each row with `execute in <dimension> run tp @s <x> <y> 0 0 18`.
Wait for the distant tiles to load. Save `horizon-ctl status` as
`<scene>-lod.json`. For the last four rows also capture `<scene>-day.png`
at time 6000 and `<scene>-night.png` at 18000. Allow at least two seconds
after each time change.

| Scene | Dimension | X | Y |
| --- | --- | ---: | ---: |
| end | minecraft:the_end | 0 | 94 |
| nether | minecraft:the_nether | 32 | 62 |
| islands | minecraft:the_end | 1536 | 108 |
| plain | skytest:plain | 0 | 98 |
| void | skytest:the_end | 0 | 145 |
| roof | skytest:the_nether | 0 | 145 |
| back | minecraft:overworld | 300 | 120 |

At the end, nether and plain stops, build the [corner test room](#light-around-a-corner)
at midnight with the same camera. Capture `<scene>-dark.png` before
placing the lamp. Use a soul lantern for `<scene>-sealed.png` and
`<scene>-turn.png`. Remove the room and release the camera before moving on.

Run `python3 mods/skyreach/shaders/tools/check_dimensions.py /path/to/shots`
for each ray tracing setting. Check that the outer islands continue past
the normal chunk boundary and that the Overworld sky returns after the
last teleport.

### Cloud formations

Use the seed 24 world from the precipitation test. Set the time to 5250,
clear the weather, and keep the player near `-181 68 -229`. Set camera
pose to `-181 102 -229 -14 -21` with vertical FOV 70 and **Cloud cover**
at 1. Start with **Experimental → Extra cloud formations** off.
Freeze the simulation and capture the classic sky. Select Lenticularis
with the switch still off. The sky, shading and reflections should match.
Turn it on and compare **Auto** and all six fixed **Cloud formation** choices.
Unfreeze the simulation after the comparison.
Wait for the loading screen to fade before each capture.

Check the long rolls of Stratocumulus against the smaller, higher cells
of Altocumulus. For Lenticularis and Cumulonimbus, raise the camera to
180 and look sideways for separated caps and spreading anvils. Check
that a Cumulonimbus preset in clear weather leaves the ground dry.
Return to **Auto** and switch from clear to rain to thunder. Cross x
and z zero and watch the banks blend without hard cell boundaries.
At the coast look for the same formations in the reflection. Repeat
with Weatherfront off and with **Clouds** off. Restore **Clouds** and
turn **Extra cloud formations** off to get the classic sky back.

### Clouds that keep their shape

In clear weather, with Weatherfront on, face a bank of clouds near the
horizon and keep the camera still. Start a held 300-frame export at
60 FPS. The clouds should have their final shape in the first frame. By
the last one they may have drifted, but must not have shrunk or grown.
Repeat ten seconds after a teleport of 1000 blocks, while the simulation
settles there. Then fly under the clouds at 300 blocks a second. Heaps
should slide past without changing their outline.

Turn **Weather** off in Weatherfront's settings and run `time add 1d` a
few times, as after a night in bed. The light may jump, the clouds should
take a minute to follow. Look at a mountain that stands among the clouds:
no grain should lie over the rock behind them, whether the camera moves
or not. Last, run `weather thunder` and `weather clear`. Dark clouds
should gather within ten seconds and break up within twenty.

Then find a large cloud over a valley and run `tick freeze` with the
camera at y 150 below it. Rise straight up to y 420 in a held 60 FPS
export while looking at the land, once in 540 frames and once in 90.
Stop at y 170, 190, 200, 220 and 260 for a second each. Clouds should
turn into soft fog and back. Moving and settled pictures of one height
should look alike: no white specks over mist, lake or open sky, no dark
lines around blocks while the fog thickens, and no step across the land
at the height of the cloud base. From above, clouds should still lie in
front of the land. Repeat where no cloud is near the camera.

Clear the weather, stand where hills over y 206 fill the horizon and turn
**Clouds** off, so that nothing hides them. With the clock and the
simulation frozen, take settled pictures at y 165, 191, 206, 218, 235 and
260. The haze in the valley should thin out upwards. No line may run
across the hills at eye level, and the land may not get darker just above it.

### Light under passing clouds

On seed 24, move the player to `-306 107 -452` in spectator mode.
Set the camera to `-364 115 -367 -55 15` with vertical FOV 70. Clear
the weather, disable `minecraft:advance_time` and set time to 6000.
With classic clouds and **Cloud lighting** at 1, watch for 20 seconds. The
sun should stay still while shadows cross the meadow and snowy ridge.
Check the reflected light along the river for the same changes.

Run `tick freeze`, wait for the clouds to settle, and compare the same
view with **Cloud lighting** at 0 and 1. Wait for each reload to fade.
Cloud shapes should match. At 0 the local patches of shade should go
away. At 1, snow under thick cloud should look cooler. Run
`tick unfreeze` and repeat at 11200 with experimental **Stratocumulus**. Shadows
should now fall well away from the clouds overhead. Turn the camera
and check that the shadows stay with the land.

Repeat with a torch in a sealed room and with a view of the sky from
above the cloud tops. Wait ten seconds after each reload for exposure
and local light to settle. The slider should leave both views unchanged.
Check **Clouds** off,
then switch back to **Auto** in a thunderstorm. Check that the local
sky light dims under the storm without suppressing lightning flashes.

### Sun and moon behind clouds

Freeze the simulation at time 380 and find a cloud in front of the sun.
Rise from below the cloud until it hides the sun, then on through it.
Take settled pictures every five blocks. In an open sky the square should
have sharp edges and corners. The thicker the cloud in front of it, the softer
and dimmer it should get, down to a bright spot and then nothing.
Where a cloud covers half of it, only that half should be soft. Repeat
with the moon at 13200. Clouds next to it should not get a bright rim.

### Sunbeams through clouds

On seed 24, use spectator mode, clear weather, time 1480, cloud lighting
at 1 and **Moving with sunbeams**. Find a gap in the clouds near the
sun, freeze the simulation and wait for exposure to settle. Try camera
position `-360 126 -930`, pitch -30 and vertical FOV 73. Sweep yaw from
-18 to -162, then repeat at FOV 95. The shafts should converge at the
solar disc throughout the turn and continue smoothly past the edge of
the screen. Thin high clouds should keep their place against the sky.
Look away from the sun, then check noon and midnight for stray rays.
Switch to **Moving** to isolate the clouds. Unfreeze after the check.

Run `uv run mods/skyreach/shaders/tools/check_lighting.py` for the
GPU test of a narrow overhead gap at 33 solar azimuths. A ray across
the gap should light up, while the perpendicular ray stays dark.

### Clouds through openings

Use the Overworld on seed 24 at noon with a fixed clock, clear weather,
default Skyreach settings and no Weatherfront. Hide the HUD, use spectator
mode and keep the game above 60 FPS. In a disposable world, teleport to
`0.5 152 0.5`, wait for the chunks and build the room.

```mcfunction
fill -7 149 -7 7 160 7 white_concrete
fill -6 150 -6 6 159 6 air
setblock 0 150 2 lantern
```

Set `horizon-ctl camera pose 0.5 153.5 0.5 0 -25 --fov 70` and enable
`horizon-ctl gpu-passes detail`. At each step below wait two seconds,
capture `<scene>.png` and save three consecutive `horizon-ctl bench 2 raw`
results as `<scene>0.json` through `<scene>2.json`.

| Scene | Change |
| --- | --- |
| room | Leave the wall intact |
| glass | `fill -3 154 7 3 158 7 glass` |
| hole | Replace the glass with white concrete, then `setblock 0 156 7 air` |

For a second series, open the whole window, face yaw 180 for two seconds
and turn back. Capture `return.png` after 120 ms and `settled.png` a second
later. Close the window, wait two seconds, then open the single hole again.
Repeat the pair as `hole-fast.png` and `hole.png`. Seal the hole and set
pitch to -84. After two seconds, run `fill -3 160 -3 3 160 3 air` and take
the same pair as `above-fast.png` and `above.png`.

```sh
python3 mods/skyreach/shaders/tools/check_cloud_view.py /path/to/timings --reveal /path/to/second-series
```

Repeat with RT on and off. The test compares the cloud pass at the same
camera pose, then checks the exposed sky while the camera and lighting settle.
Cloud cover changes even when the day clock is stopped.

To check the first visible frame, seal the wall and set pitch to -10.
Start a held 76-frame export at 640×360 and 60 FPS. Step one frame at
a time. Before frame 18 (counting from zero), run
`fill -3 152 7 3 158 7 air`. Before frame 42 turn to yaw 180. Return to
yaw 0 before frame 60. Pass the export directory to the same script
with `--frames`. The distant horizon should be bright as soon as the
wall disappears, even while the camera is still in shade.

The same export also checks the clouds after the turn. Use a sky with
visible cloud shapes inside the window. The test compares fine grain
against broader cloud contrast in frame 40 and frames 60 through 75.
The sky pass reads the cloud buffer four times per pixel for the first
four frames after a camera cut. The sampling area shrinks as new frames
arrive. The window frame and terrain stay outside that filter.

### Clouds behind a partial roof

Use the same settings, teleport to `0 172 -5` and set
`horizon-ctl camera pose 0.5 174 -5 0 -20 --fov 70`. This puts the camera
below the clear weather cloud layer but above the bottom of storm clouds.
Build a second room and collect screenshots and timings as above.

```mcfunction
fill -7 170 -7 7 177 9 white_concrete
fill -6 171 -6 6 176 7 air
fill -7 178 -7 7 179 9 air
```

| Scene | Change |
| --- | --- |
| high | Leave the roof intact |
| gate | Set `-2 177 1` through `2 177 5` to red stained glass and the layer immediately above to `oak_fence_gate[facing=north,open=false]` |
| split | Remove the gates, restore the concrete and cut two openings with `fill -5 175 8 -4 176 9 air` and `fill 4 175 8 5 176 9 air` |

Turn to yaw 180 for a second and return. Capture `split-fast.png` after
120 ms and `split-return.png` a second later. Run
`fill -7 170 -7 7 179 9 air` and measure the `exposed` view. Pass this
series to `check_cloud_view.py --high /path/to/second-room` with RT on
and off. Both openings should show sky immediately. With a steady camera,
only the regions around openings need fresh clouds every frame. Moving
the camera or entering the cloud layer restores full updates.

### Water optics

Run the optical check with a WebGPU adapter. It checks that a calm pool
leaves the bed and post in place, compares wave refraction with Snell's law
at 64 angles and checks for stretching at the bottom of the screen. It also
measures how light on the bed varies with sun angle and viewing distance.
All four combinations of the two experimental switches should produce
the same open-water waves in calm weather and the same swell in a storm.
The vertex check also passes a moving top at lake height and four inset
side faces through the shader. All should keep their original coordinates
when rounding is off. The stream check compares 129 distances to a solid
surface. It checks opacity over a drop, the reflection at grazing angles
and the width of the contact foam at two viewing angles.

```sh
uv run mods/skyreach/shaders/tools/check_water_optics.py
```

On seed 24, use spectator mode, clear weather and time 8950. With rounded
streams off, run `tp @s 925.1 70.68 -413.95 164 10` and look through the
falls. The mossy rock should stay sharp and still. Move down the steps
and watch the bright streaks descend. At `tp @s 1438.1 142.68 74.4 131 15`
check the shallow stream at a grazing angle. Toggle **Foam** to check
the flecks over the bed disappear while the animated texture remains.

For underwater light shafts, use seed 24, clear weather, time 4600 and
high mist quality. In spectator mode run
`tp @s 1147.4058 57.209474 -64.61913 -267.898 -2.1`. Look across the
water at 77° and 42° FOV. The light shafts should move with the waves
without a band of diagonal stripes below the distant surface. Then swim
forwards for a few seconds. The shafts should be straight and soft and
stay in their place in the lake while you pass them. Smoky curtains that
change shape with every move mean the march takes too few samples. Look
across a reef over deep water too. No dark columns with straight edges
should hang below the corals, and the steps of a bed that has faded from
view should not stand in the water as rows of upright bars. Look up as
well. The bed should mirror in the surface as one soft picture
without loose dots or contour lines.

For the surface itself, fly 100 blocks above a lake at time 380 and 350
blocks above it at time 1150, with the morning sun in front of you and a
render distance of 24 or more. Move sideways. There should be one
irregular path of light and no grid or rows that repeat. From 100 blocks
up it should break into small sparks at its near end, not into smooth
white blobs. At time 6000 look
down at the open sea with `horizon-ctl camera pose 3712 200 768 315 40`.
The dark water should be even, without two sets of bright lines that cross
like a lattice, in a small window and in 4K alike. Then look across
the water from a block and a half above it. The reflections of posts
should stay upright, without thin horizontal streaks, and show the post up
to its top.

Turn **Water mirror** and ray tracing off. Stand by a swamp at time 8000
with a dark shore across the whole screen and turn slowly. Its reflection
should reach the left and right edge of the screen, without a pale bar of
sky there. In the rain the same holds for a red wall in wet stone.

Turn on **Water mirror** and look across open water at the sunrise, at
times 23330 and 23560, with hills at the end of the render distance.
The water should mirror the pale sky and its clouds, darker but in the
same hue. Check for flat orange patches with the outline of a hill. At
noon snowy peaks should keep their reflection. Place columns of white
concrete, quartz and snow by the shore. At time 12500 look at them with the
sun behind you. Above the water they are cream-coloured and the reflection
should be too, only darker, from the foot to the top of each column. With
ray tracing the same holds for what stands above the edge of the screen.
Watch the lower ends of the reflections for ten seconds while the waves
pass, from 16 blocks away and 1.7 above the water. No loose stripe may
appear past the end of a column. Lift columns of glowstone two blocks off the water in front of a wall. Each
reflection should begin with the lower edge of its column, without upright
lines above it.

Look over a lake at a castle or a cliff that starts close to you and runs on
for more than 200 blocks, at times 23640 and 6000 with a render distance of
24 or more. Move towards it just above the water. Its reflection should have
one colour from end to end and the same haze as the wall above. Look for a
dark wedge with a stepped edge that shrinks as you approach. A forest on the
far shore should be as pale in the water as it is above, and no cloud should
end in a straight line. Then look down at the water, and at a distant slope
behind the arch of a bridge. What the screen doesn't show may be softer in
the reflection, but not lit in a different colour. Repeat without ray tracing.

At time 1150 look from 100 blocks above a lake at a castle or a tall tower
against the sun, 100 to 130 blocks away. Its shadow should cross the path
of the sun in one piece, with a soft tip and no loose dark squares.

In a disposable world on seed 24, use clear weather and a raised pool
with a pale bed, dark stripes and a post crossing the surface.

```mcfunction
gamemode spectator
tp @s 0 151 -2
weather clear
time set 5000
fill -12 143 -5 12 147 17 sandstone
fill -11 145 -4 11 147 16 water
fill -11 145 -4 -2 146 16 sandstone
fill -1 145 -4 3 145 16 sandstone
fill -1 145 4 3 145 4 black_concrete
fill -1 145 7 3 145 7 black_concrete
fill 2 146 6 2 149 6 stripped_oak_log
```

Set `horizon-ctl camera pose 0.5 149.64 0 0 25 --fov 60`. With **Realistic**
water and **Waves** 0, tilt the camera up slowly. The stripes should stay
straight down to the last row of pixels. Check the sand steps on the
coast with `horizon-ctl camera pose 918 65.5 -398 18 23 --fov 70` after
teleporting to the coast above. At **Waves** 1, watch the glints and the
light on the bed move, then dive and repeat at **Waves** 0. The pattern
of sunlight should settle above and below the water.

### Waves, surf and currents of Hydroflow

Install [Hydroflow](../hydroflow) and open a new world with seed 24. Turn off
`advance_weather`, run `/weather thunder` and wait two minutes for the sea to
rise.

1. Look north from -503 75 1790. White bands should follow both sides of the
   spit and tear into patches behind the crest. No straight lines should show
   on the water further out.
2. Fly to 150 blocks above the open sea. The streaks of foam should run with
   the wind and never form a grid.
3. Clear the weather. The bands should shrink to short patches within a few
   minutes, and the sea should calm down.
4. Open a new world with seed 77 and follow the river at 261 67 -258. Threads
   of foam should travel downstream and part around a stone placed in it.

Hydroflow writes the state of the sea into `frame.mods[7].y`, the openness of
the sea into the two lowest bits of each colour of its surface, and currents
and coasts into `river_flow`. It looks for `rounded_water` to learn whether
the pack draws the foam of waterfalls. Keep those four when you change the
pack. Its tests compare `waves.wgsl` and `surf.wgsl` with their Rust copies.

### Spray regression

For the in-game water tests in this section, turn on **Experimental →
Rounded streams and waterfalls** and **Lighting and water → Foam**.
Select **Realistic** water quality.

The optional GPU check runs the pack's WGSL against synthetic streams,
slopes, section boundaries and camera medium changes. It checks the
rounded footprint of a source, both shoulders of a narrow jet just
above the pool, the landing and bank masks and foam
transport at 30 and 120 FPS. It crosses a grid boundary, dries the pool,
checks a stone divider for leaks and samples a full lava animation cycle
with the pack's `basalt.png`. It also checks the distance a fold travels
between successive steps of a lava cascade. For short cascades it builds
the packed field, checks a fork and an intermediate shelf, then probes
the surface, normals and current through eight orientations of a bend.
It also traces 256 grazing rays along a rounded rim from both sides,
first with a clear view and then with a foreground rock. With rounding
off, a thin step and a full lake should both detect the same bank.
Only the step should show the moving texture. Neither should inherit
displacement or velocity from the simulation.

```sh
uv run mods/skyreach/shaders/tools/check_fluid_flow.py
```

For a close view of runoff, use a separate stone platform in the
disposable test world. In spectator mode, move to the platform first
and let the water settle before taking the following views.

```mcfunction
tp @s 70 153 89 180 19
fill 49 143 53 94 145 94 stone
setblock 56 146 80 water
fill 81 155 80 83 155 82 stone
setblock 82 155 81 water
```

```sh
horizon-ctl camera pose 56.5 156 80.5 0 90 --fov 70
horizon-ctl camera pose 82.5 149 76 0 16 --fov 70
horizon-ctl camera pose 85.5 148.7 78.5 45 21 --fov 70
horizon-ctl command 'fill 83 146 77 84 147 78 stone'
horizon-ctl camera pose 88 155 76 44 55 --fov 70
```

Look for a continuous shoreline across diagonal block boundaries,
clear water at the toe and a current that splits around the stone.
The isolated jet should narrow in mid-air and widen into the foam
without a bright horizontal cut. Toggle **Foam** with mist still on.
The fine foam and white bursts should disappear together.

For a cascade, build a second run on the north side of the platform.

```mcfunction
fill 50 146 55 89 149 66 stone
fill 50 146 67 89 148 67 andesite
fill 50 146 68 89 147 68 stone
fill 50 146 69 89 146 69 andesite
fill 64 150 61 74 150 65 stone
fill 65 150 62 73 150 65 water
fill 65 146 72 66 147 73 stone
fill 71 146 71 72 148 72 stone
```

```sh
horizon-ctl camera pose 78 151 77 133 20 --fov 70
horizon-ctl camera pose 77.3 149.7 71.8 122 13 --fov 70
horizon-ctl camera pose 78 152 67.6 90 23 --fov 70
horizon-ctl camera pose 76 147.45 72.6 127 -5 --fov 70
```

Follow individual ripples down several steps. They should cross the
risers without reversing direction. Check the right margin for triangular
folds and the foot for an abrupt white stripe. Stone in front of the run
should still hide the water.

For a close view, use `horizon-ctl camera pose 73.8 149.6 72.3 155 18 --fov 70`.
Look for highlights moving with the folds and a distorted view of the
riverbed between them. Turn **Foam** off and back on. The reflections
and refraction should remain visible in both cases. Check again in
shadow for horizontal bands where the steps show through.

Move from the close view towards `77.3 149.7 71.8 122 13` and watch the
upper corner against the sky. The highlight should cross the first tread
without tracing a diagonal triangle. The outer edge should meet the stone
in a single curve. Look for a second bright outline over the dry steps.
Check the same corner from below at `74.8 149.4 69.5 142 6`.

To check transmission, replace the treads at x = 67–68 with red terracotta
and those at x = 70–71 with yellow terracotta, keeping the same heights.
From the front, both stripes should show through the sheet and bend with
the ripples. The foreground stone should keep its own outline. Restore
the stone and andesite before recording the motion check.

In the low view, follow the last strand alongside the stone. Its foam
should fan out into the pool without a triangular patch or a square
corner. Face the run head on for a motion check at 30 FPS. Allow the
camera to settle, then run the check once the export finishes.

```sh
horizon-ctl camera pose 70.5 152.8 78 180 21 --fov 70
horizon-ctl export start steps --size 1280x720 --fps 30 --frames 75
python3 mods/skyreach/shaders/tools/check_waterfall.py --steps exports/steps
```

The test tracks seven bands between the rocks. All should move downhill
and slow gradually at the pool. It finds both edges by comparing brightness
changes over 12 frames with those on each side of the dry steps. Contrast
in the centre sets the detection threshold in shade. The test measures
each edge against a local straight line over 16 rows. Repeating teeth at the height of each
tread should fail even when the centre moves smoothly. Look for an extra
bright patch one lane in from the left near the last tread, where water
can also spill sideways. Only the outer edge should roll over.

For irregular cascades, use a fresh disposable world in spectator mode.
The generator prints a control script. Running the script places the
ravines at X = 112 and X = 26, with sources at Y = 154. The game fills
the channels. Use a warm biome or disable random ticks in the test world
to prevent the sources from freezing. Select **Reflecting** or **Realistic**.

```sh
python3 mods/skyreach/shaders/tools/cascade_scene.py 815 | horizon-ctl script
python3 mods/skyreach/shaders/tools/cascade_scene.py 419 --wide | horizon-ctl script
```

Wait for the water to reach both pools. Watch each arm of the fork
round the stone and cross the flat shelf. Move the camera across the
8-block grid boundary at X = 24. The outline should stay attached to
the same rocks. Toggle **Foam** and check that the surface still bends.

```sh
horizon-ctl camera pose 22.3 150 73 199 11 --fov 67
horizon-ctl command 'tp @s 112 148 72 180 19'
horizon-ctl camera pose 114.7 149 76 162 12 --fov 61
horizon-ctl export start bend --size 1280x720 --fps 30 --frames 75
```

After export, run `python3 mods/skyreach/shaders/tools/check_waterfall.py --bend exports/bend`.
All eight patches should move downhill and the current should accelerate
below the ledge. Other seeds vary the widths, bends and positions of
rocks. Use the fixed probes only with seed 815.

For a naturally generated cascade, use Overworld seed 24 in Horizon
26.4.1. In spectator mode, visit the savanna and wait for the lower pool
to fill. The ledges run diagonally across the current. Look for square
patches of exposed ground, repeated white bars and a gap where the last
step meets the pool. The grass under the shallows should remain visible.

```sh
horizon-ctl command 'tp @s 1440 144 71 125 15'
horizon-ctl camera pose 1441.35 146.35 71.8 125 15 --fov 60
horizon-ctl camera pose 1439.87 145.40 70.63 96.75 25.65 --fov 72
```

For a tall fall onto a stepped slope, build a wall with stairs below it
in the disposable world and wait for the water to run down.

```mcfunction
tp @s 108 155 80 180 10
fill 100 140 40 116 170 50 stone
fill 107 170 48 109 170 50 water
fill 100 140 51 116 149 51 stone
fill 100 140 52 116 148 52 stone
fill 100 140 53 116 147 53 stone
fill 100 140 54 116 146 54 stone
fill 100 140 55 116 145 55 stone
fill 100 140 56 116 144 56 stone
```

```sh
horizon-ctl camera pose 108.5 150 88 180 0 --fov 60
horizon-ctl camera pose 111 151 65 166 14 --fov 60
```

Foam should gather at the landing and end on the first step below it.
Further down the stream should look like the fall above. Look for steps
with solid white faces, mainly from beyond 20 blocks.

For a cave in the same world, wait for the waterfall to
reach the floor after teleporting. Look up along its right edge while
moving between these views. The rounded crests should overlap without
diagonal slits through to the wall. The wall should stay visible outside
the falling sheet, including between its upper edge and the ceiling.
The water is lit like the rock beside it: dark at the bottom of the cave
by day and by night, bright near a torch, without steps where the light
from above runs out.

```sh
horizon-ctl command 'tp @s 1273.9 37.27 -163.23 -1 -19.5'
horizon-ctl camera pose 1271.6 39.4 -163.1 -13 -24 --fov 77
horizon-ctl camera pose 1273.895 38.892 -163.227 -1.048 -19.5 --fov 77
horizon-ctl camera pose 1274.7 39.15 -163.3 3 -18 --fov 77
horizon-ctl camera pose 1275.4 39.7 -164 8 -17 --fov 77
```

For a vertical curtain ending on a shelf,
the GPU test in `check_fluid_flow.py` varies the lowest sampled row over
the edge of the shelf, then repeats the scan with an adjoining shallow pool.

With **Reflecting** or **Realistic**, replay the initial spread on
the dry platform in clear weather. Wait for dry stone before exporting
and for the first 18 frames to finish before placing the source.
Watch the first two seconds from the fixed camera. The first visible
drop should grow into one rounded sheet. Check for a single-frame
cube, isolated triangles and a cross-shaped leading edge.

```sh
horizon-ctl camera pose 56.5 154.7 76.5 0 64 --fov 70
horizon-ctl command 'time set 5700'
horizon-ctl command 'fill 49 146 73 63 146 87 air'
horizon-ctl export start spread --size 1280x720 --fps 30 --frames 126 --hold
horizon-ctl export step 18
horizon-ctl export status
horizon-ctl command 'setblock 56 146 80 water'
horizon-ctl export step 108
horizon-ctl export status
python3 mods/skyreach/shaders/tools/check_water_spread.py /path/to/exports/spread
```

In the game, compare a free fall with a stream against a stepped cliff.
Look up along both sides, then move back until the whole stream fits.
Repeat in rain and under a roof. Check for light leaking through joints,
bright rows of foam and reflections of clouds in the vertical sheet.
Dip below the pool and stop just above it. The view should return to
the same air and low mist as before the dive, with no spreading veil.

In a disposable test world on seed 24, use a pool with its top water blocks
at Y 145. Put stone at (64, 163, 43) through (76, 163, 44), then place an
11-block row of water at (65, 164, 43) through (75, 164, 43). Wait for the
sheet to reach the pool. Use clear weather, time 3000, the default pack
settings and a spectator with the default field of view.

Run these commands against the offscreen test instance. Keep the camera
still during export. The check needs Pillow and the directory printed by
Horizon. It measures the change in mean brightness between frames in the
spray region. Also watch the clip to confirm the plume is visible.

```sh
horizon-ctl command 'tp @s 83 150 30 43 9'
horizon-ctl export start spray --size 1280x720 --fps 30 --frames 150
python3 mods/skyreach/shaders/tools/check_spray.py /path/to/exports/spray
```

For the front view, place the camera at `70.5 153 23 0 -5` with a vertical
field of view of 70. Keep the same pool, time and pack settings. Wait for
each export to finish before checking it. The script tracks the vertical
motion of the strands in two bands. The lower band sits below the visible
horizon and above the spray. The strands should move faster near the pool.

```sh
horizon-ctl camera pose 70.5 153 23 0 -5 --fov 70
horizon-ctl export start drop --size 1280x720 --fps 30 --frames 48
python3 mods/skyreach/shaders/tools/check_waterfall.py /path/to/exports/drop
```

Take two 1728 × 972 screenshots of the same fall. Let the view settle
after each camera move. Check that the current hides the stone ledge
and the foam flows into the pool without a dark seam. Solid banks
should still shade the water.

```sh
horizon-ctl camera pose 70.5 162 36 0 -1 --fov 70
horizon-ctl screenshot /tmp/crest.png
horizon-ctl camera pose 73.5 147.2 38.5 21 6 --fov 70
horizon-ctl screenshot /tmp/pool.png
python3 mods/skyreach/shaders/tools/check_fall_edges.py /tmp/crest.png /tmp/pool.png
```

At the second position, watch the spray rise from the pool and fall
back into the foam. Repeat with a two-block drop to check that the
spray disappears. Look from `81 154 38 53 0` to check the free end.
Its outline should move while the rest of the sheet stays connected.

### Thick waterfall regression

Use the pool, seed and lighting from the spray test. Replace the thin
sheet with a five-by-three fall. The stone rim keeps the sources from
spreading sideways. The red walls make the outline easy to measure.

```mcfunction
fill 57 146 33 83 167 55 minecraft:air
fill 67 164 40 73 164 44 minecraft:stone
fill 68 146 41 72 163 43 minecraft:water[level=8]
fill 68 164 41 72 164 43 minecraft:water
fill 45 146 57 84 170 57 minecraft:red_concrete
fill 45 146 18 45 170 56 minecraft:red_concrete
```

Check for 15 water blocks at Y 154. Let the view settle after moving
the camera, then take a 1728 × 972 screenshot.

```sh
horizon-ctl blocks 66 154 39 74 154 45
horizon-ctl camera pose 78.5 154 34.5 45 0 --fov 70
horizon-ctl screenshot /tmp/corners.png
horizon-ctl command 'fill 67 146 41 67 164 43 minecraft:stone'
horizon-ctl screenshot /tmp/bank.png
python3 mods/skyreach/shaders/tools/check_fall_corners.py /tmp/corners.png /tmp/bank.png
```

The right edge should meet the stone without a red gap. The left
edge should keep moving. Orbit the fall from yaw 18 to 88 with
lava in the pool and column. Watch for flashes along either edge.

### Lava flow regression

Turn on **Experimental → Experimental lava** for the lava flow,
landing and staircase tests.

On the same disposable seed, set clear weather and time 3000. Use the
default field of view in spectator mode. The fill commands replace blocks
in the test area. Stand at the camera position first to load the chunks.

```mcfunction
tp @s 125 150 20 0 7
fill 105 141 11 145 145 64 minecraft:stone
fill 106 144 12 144 145 63 minecraft:lava
fill 118 146 41 132 156 43 minecraft:obsidian
fill 119 146 40 131 156 40 minecraft:lava
fill 119 157 41 131 157 41 minecraft:lava
```

Wait for the pool to settle. Export with the camera still and pass the
completed export directory to the check. It uses Pillow to measure how
far the crust travels in one second. Frozen, reversed or fast-moving
patterns fail the test.

```sh
horizon-ctl export start visco --size 1280x720 --fps 30 --frames 120
python3 mods/skyreach/shaders/tools/check_lava.py /path/to/exports/visco
```

Look from `131 159 36 39 22`, then `125.5 158.6 35 0 14`. Follow
the folds across the short vertical step at the lip. Turn the camera
slowly and check that the step stays blended near both screen edges.

To check a single stream, replace the wide fall with one source above a
column of falling lava. A source in the open spreads sideways within two
seconds and invalidates this test, so keep it between stone. Check that
the middle of the stream is one block wide in the world and that both
sides curve in the picture.

```mcfunction
fill 117 146 33 133 165 45 minecraft:air
fill 124 160 39 126 160 41 minecraft:stone
fill 125 146 40 125 159 40 minecraft:lava[level=8]
fill 125 160 40 125 160 40 minecraft:lava
```

```sh
horizon-ctl camera pose 129 154 35 34 8 --fov 70
horizon-ctl blocks 124 152 39 126 152 41
horizon-ctl export start thread --size 1280x720 --fps 30 --frames 90
python3 mods/skyreach/shaders/tools/check_jet.py /path/to/exports/thread
```

### Lava from afar

With **Experimental lava** on, look on seed 24 in the Nether from
`64.5 63.1 130.5 285 0` and from `67.5 43.62 63.5 315 0`, FOV 70. Broad hot
and cooling streams should stay visible on the far shore and in the tall
falls, and fade into one orange only where they get narrower than a few
pixels. They should run on across steps in a wall of lava, without
vertical seams. Move towards a fall from 80 blocks: the fine pattern
should grow out of the broad one between 68 and 25 blocks.

### Lava landing regression

Also watch the smoke with the native mod installed. Follow a spark while
turning the camera and moving closer. Each puff should rise and fade
gradually. Check that ordinary smoke from a nearby torch stays unchanged.
On a shallow slope, follow a bright fold for eight seconds and back away
from 16 to 31 blocks. Watch for a jump at the diagonal of each quad.

Use the same spectator settings and a 1728 × 972 viewport. Start with
a single column over a lake. The stone rim keeps the source in place.

```mcfunction
tp @s 70 150 30
fill 57 146 33 83 167 55 minecraft:air
fill 50 141 12 90 145 65 minecraft:stone
fill 51 144 13 89 145 64 minecraft:lava
fill 69 164 41 71 164 43 minecraft:stone
fill 70 146 42 70 163 42 minecraft:lava[level=8]
fill 70 164 42 70 164 42 minecraft:lava
```

Look for folds spreading away from the column. Replace the lake with
stone, then allow at least seven seconds for the lava to spread before
taking the next two screenshots. Let each camera pose settle first.

```sh
horizon-ctl camera pose 74 148 39 45 19 --fov 70
horizon-ctl screenshot /tmp/jet.png
horizon-ctl command 'fill 51 144 13 89 145 64 minecraft:stone'
sleep 7
horizon-ctl screenshot /tmp/ground.png
horizon-ctl camera pose 70.5 152 40.5 0 73 --fov 70
horizon-ctl screenshot /tmp/overhead.png
python3 mods/skyreach/shaders/tools/check_lava_pool.py /tmp/jet.png /tmp/ground.png /tmp/overhead.png
```

Check the ground from `72.5 146.96 39 32 9` as well. The thin edge should
rest on the stone all the way around, without bright vertical slivers.

### Lava over steps

On a separate part of the disposable platform, build a four-step descent.
The blocks at the foot split the flow into several tongues.

```mcfunction
tp @s 70 154 78
fill 50 143 66 89 145 98 stone
fill 50 146 55 89 149 66 stone
fill 50 146 67 89 148 67 andesite
fill 50 146 68 89 147 68 stone
fill 50 146 69 89 146 69 andesite
fill 64 150 61 74 150 65 stone
fill 65 150 62 73 150 65 lava
fill 65 146 72 66 147 73 stone
fill 71 146 71 72 148 72 stone
fill 65 150 66 73 150 66 lava[level=2]
fill 65 149 67 73 150 67 lava[level=8]
fill 65 148 68 73 149 68 lava[level=8]
fill 65 147 69 73 148 69 lava[level=8]
fill 65 146 70 73 147 70 lava[level=8]
fill 65 146 71 73 146 71 lava[level=2]
```

After the flow settles, follow a dark fold from `70.5 152.8 78 180 21`,
then from the side at `77.3 149.7 71.8 122 13`. Check that it moves
downhill across the risers and blends into the crust at the foot.

### Ice seen from below

Use a disposable seed 24 world in spectator mode with the default shader
settings. Teleport first and wait for the area to load. The commands below
replace blocks. Use a fresh world for the enclosed pool test.

```mcfunction
tp @s 0 142 -9
gamerule minecraft:advance_time false
gamerule minecraft:advance_weather false
gamerule minecraft:random_tick_speed 0
weather clear
time set 5000
fill -21 135 -26 21 146 26 stone hollow
fill -20 136 -25 20 146 25 water
fill -20 146 -25 -5 146 0 packed_ice
fill -4 146 -25 4 146 0 ice
fill 5 146 -25 20 146 0 blue_ice
tp @s 0 141 -9 0 -45
```

Wait for lighting to settle. Use `horizon-ctl` for these shots, waiting for
each export to finish before moving the camera.

```text
camera pose 0.5 142.5 -8.5 0 -70 --fov 70
export start ice --size 1280x720 --fps 30 --frames 64 --no-settle
camera pose 0.5 142.5 4 0 -70 --fov 70
export start open --size 1280x720 --fps 30 --frames 64 --no-settle
```

Run `python3 mods/skyreach/shaders/tools/check_ice.py /path/to/exports/ice /path/to/exports/open`
with Pillow installed. Also swim from z = -9 to z = 6 while facing up.
Cracks should stay on the ice as the ripples appear beyond its edge.

### Enclosed pool regression

Use seed 24 with the default shader settings, clear weather, a fixed clock,
the HUD hidden and spectator mode. These commands replace blocks in the
test area. Wait for the chunks to load after the first teleport.

```mcfunction
tp @s 0 151 -10
gamerule minecraft:advance_time false
gamerule minecraft:random_tick_speed 0
weather clear
time set 6000
fillbiome -16 140 -16 15 163 15 minecraft:plains
fill -15 140 -15 15 157 15 minecraft:stone hollow
fill -14 141 -14 14 146 14 minecraft:water
fill -14 146 -14 14 146 -9 minecraft:stone
fill -6 141 0 -6 151 0 minecraft:quartz_pillar
fill 6 141 0 6 151 0 minecraft:quartz_pillar
fill -4 141 4 4 143 7 minecraft:quartz_block
fill -4 147 12 4 151 12 minecraft:quartz_block
```

Save one screenshot per row with `horizon-ctl screenshot`. Allow at least
three seconds for exposure and fog to settle after each change.

| File | Time | Camera command |
| --- | --- | --- |
| `sealed.png` | 6000 | `tp @s 0 147 -11 0 12` |
| `under.png` | 6000 | `tp @s 0 142 -7 0 0` |
| `nightunder.png` | 18000 | Same underwater position |
| `night.png` | 18000 | `tp @s 0 147 -11 0 12` |
| `dayunder.png` | 6000 | `tp @s 0 142 -7 0 0` after removing the roof |

Remove the roof with `fill -14 157 -14 14 157 14 minecraft:air`.
Run `python3 mods/skyreach/shaders/tools/check_pool.py /path/to/shots`
with Pillow installed. A closed room should look alike at noon and midnight.
The last shot checks that sunlight still reaches open water.

### Hand lighting and camera motion

For a quick check with a WebGPU adapter, run
`uv run mods/skyreach/shaders/tools/check_lighting.py`. It runs the pack's
lighting functions on artificial block and light samples, including up to
16 overlapping sources, a wall, a pack silhouette, leaf litter and a
lichen patch at different distances. It also checks the ray budget,
Ice Caves falloff, biome greens and clear daylight. The lamps run twice,
with the code for ray tracing and with the code without it. Without rays
a lantern must light a circle, although its block light forms a diamond.

For comparison in the game, use the same camera pose, seed, time, weather
and settings for each capture. Repeat with lamp shadows off, on and high.

- Approach a patch of glow lichen from 20 blocks away and walk back.
  Stop near the 16-block boundary. Check the plant and the wall separately
  for changes after stopping or turning. Repeat beside a ring of glowing
  mushrooms in Mushroom Halls and check the floor between the mushrooms.
- On seed 24 in spectator mode run
  `tp @s 1303.116096 59.33852 -24.677 38.25172 13.499925`.
  Check both patches of lichen. Light should fade across the stone
  without rectangular steps. Look along the wall from the side with
  `tp @s 1303.02 57.88 -22.5 90 0` to check the recessed corner.
- Walk across the edge of Ice Caves while facing the same distant light.
  Compare the wall and the held item with and without lava behind you.
  The local orange glow should fade while the distant light stays visible.
- Put a pack beside a crafting table. Have one player hold a torch behind
  the pack and one in front. Try each torch alone, both, one on the wall
  and several single drops versus one stack. Check skin detail, buckles
  and the shadow under the pockets, then pick up the drops.
- At dawn and midday compare the same grass with and without leaf litter
  under trees. Move the selection outline away. Check the shadow edges,
  low mist, colours on opposite sides of a biome border and distant hills.

Use a disposable creative Overworld on seed `318692349366415` at 960 × 540
and FOV 70 with default Skyreach settings. Stand at `15.65 80 -27.7` and
wait for terrain to load. Cut a tunnel with a shaft at the west end and
a recessed torch at the east end.

```mcfunction
time set 11400
gamerule minecraft:advance_time false
fill -1 57 -28 17 58 -28 air
fill -1 59 -28 -1 90 -28 air
fill 18 57 -28 19 57 -28 air
setblock 16 56 -28 torch
setblock 17 56 -28 air
tp @s 15.658 57 -27.70 91.35 6.60
give @s torch
```

On a fresh test profile, check that **Dynamic lights** starts on. Turn
it off and restart. It should stay off. Also check a profile whose
`horizon-extras.txt` exists without a `dynamicLights` entry. Lights should
start on and the rest of the profile should keep its saved preferences.

Allow one second to settle before each capture. Start with **Dynamic lights**
off in **Video Settings → Quality**. Hold the torch and save `disabled.png`.
Enable the setting and save `held.png`. Select an empty slot for `empty.png`,
put a torch in the offhand for `offhand.png`, then clear it for `removed.png`.
Keep the placed torch in the floor throughout the test.

With both hands empty, use `horizon-ctl camera pose X 58.62 -27.7 91.35 6.60 --fov 70`
at X = 15.99 and 16.01. Save `15.99.png` and `16.01.png`. Move back across
X = 16 and check that the far wall stays steady as the light grid shifts.
Repeat with ray tracing on and off in separate folders.

```sh
python3 mods/skyreach/shaders/tools/check_held_light.py /path/to/shots
```

#### Moving shadows at a partition

Keep the same resolution and world, enable **Dynamic lights**, hide the HUD
and clear the offhand. Build a test room with an opening on one side.

```mcfunction
time set 18000
fill -8 170 -7 8 177 6 white_concrete
fill -7 171 -6 7 176 5 air
fill -7 171 0 0 176 0 white_concrete
tp @s 1.5 171 -2.5 0 0
```

Set `horizon-ctl camera pose 0.5 173.5 1.5 0 10 --fov 70` and leave the
camera there while the player moves. Wait seven seconds for the ambient
light to settle after leaving the tunnel, then a second after each change.
Save `dark.png` with empty hands and `gap.png` with a torch in the main hand.
Keep holding the torch. Run `fill 1 171 0 7 176 0 BLOCK` with each of
`white_concrete`, `glass` and `red_stained_glass`, saving `closed.png`,
`glass.png` and `red.png` respectively. Reopen the gap with `air`.

Move the player with `tp @s X 171 -2.5 0 0` for X = 0.49, 0.51, 0.99,
1.01, 1.37, 1.41, 1.49 and 1.51. Name each shot after X, e.g. `1.37.png`.
The shadow should move smoothly across the rear wall.

Return the player to X = 1.5 and seal the gap with white concrete.
Use `setblock -4 171 4 BLOCK` for `torch`, `soul_lantern` and
`redstone_torch`. For each block, take `BLOCK-off.png` with empty hands
and `BLOCK-on.png` holding the torch. The lamp on the camera side of
the wall should look the same in both shots, in brightness and in hue.
Repeat with RT on and off.

```sh
python3 mods/skyreach/shaders/tools/check_moving_shadows.py /path/to/shots
```

### Particles in the shade

At time 12300 stand in the shade of a tree and run
`particle minecraft:dust{color:[1.0,1.0,1.0],scale:1.5} ~ ~ ~4 1 0.4 1 0 90 force`.
The motes should be as dim and blue as the ground around them. In the sun they
should be bright and warm. Repeat with **Shadows** off: they should be bright
in both places.

### Lamp regression

Use a disposable world on seed 24, the default shader settings, ray tracing
on and the HUD hidden. Stand inside the test area. These commands replace
the blocks in it. Set the camera with
`horizon-ctl camera pose 0.5 174 -5.5 0 7 --fov 70`.

```mcfunction
gamerule minecraft:advance_time false
time set 18000
fill -7 170 -7 7 179 11 minecraft:white_concrete
fill -6 171 -6 6 176 4 minecraft:air
fill -6 171 8 6 176 10 minecraft:air
fill -1 173 5 1 175 7 minecraft:air
fill -1 173 8 1 175 8 minecraft:sea_lantern
```

Wait three seconds. Capture `panel.png` and `repeat.png` a third of a second
apart without moving. Close the window and add a glass partition.

```mcfunction
fill -1 173 5 1 175 7 minecraft:white_concrete
fill 5 171 -6 5 176 4 minecraft:tinted_glass
setblock 1 171 1 minecraft:redstone_torch
```

1. Capture `off.png` with only the redstone torch in the room.
2. Run `fill 6 173 -1 6 174 1 minecraft:sea_lantern`. Wait three seconds
   and capture `tinted.png`. The white wall should stay dark.
3. Remove the torch and run `fill 5 171 -6 5 176 4 minecraft:glass`. Wait three seconds and
   capture `clear.png`. The wall should brighten.

Run `python3 mods/skyreach/shaders/tools/check_lamps.py /path/to/shots`.
Repeat without RT. Turn **Coloured lamps** down to zero and check that
**Light from the lamps' side** still changes the shading around the torch.

For entity lighting, stand beside a soul lantern with a spider in an
enclosed room. Compare the same camera at times 3000, 6000, 9000 and
18000. The spider's eyes should glow throughout. The lantern should light
the same side of your hand at every hour. Repeat under a clear sky to
check the shadow edge at noon.

### A lantern on pale rock

Sand, sandstone and the travertine of Deepwild's hot springs are as pale as
snow in their textures, so a lantern used to light a cave of them up like a
screen. Build this room anywhere below ground and look at its far wall with
Hide GUI on, 15 blocks away:

```text
fill -14 -27 -14 14 -14 14 minecraft:stone
fill -12 -25 -12 12 -16 12 minecraft:air
fill -12 -25 13 -5 -16 13 minecraft:sandstone
fill 5 -25 13 12 -16 13 deepwild:travertine
setblock -6 -25 9 minecraft:lantern
setblock 6 -25 9 minecraft:lantern
```

Both walls should be clearly paler than the stone between them, with every
layer of the texture to be seen right behind the lanterns. Replace a part of
a wall with `bone_block`, `calcite`, `quartz_bricks`, `end_stone_bricks` and
`white_wool`. They stay the brightest blocks of the room, but the joints of
the bricks and the threads of the wool have to be seen behind the lantern too.
In daylight none of them looks any different. Carry a lantern into a
sandstone cave at night: the walls must not run together into one yellow
area.

### Lamps behind a pool wall

On the same disposable seed with time fixed at 18000 and the HUD hidden,
set the camera with `horizon-ctl camera pose 0.5 174 -5.5 0 20 --fov 70`.
Build a pool with one dry block for a redstone torch.

```mcfunction
fill -7 169 -7 7 179 11 minecraft:white_concrete
fill -6 171 -6 6 176 4 minecraft:air
fill 5 171 -6 5 176 4 minecraft:white_concrete
fill -5 170 -4 4 170 3 minecraft:water
setblock 1 170 1 minecraft:white_concrete
setblock 1 171 1 minecraft:redstone_torch
```

Save `wet-torch.png`, then run each row in order and save `wet-<name>.png`.
Wait three seconds after each change. The lamps should only light the
pool through ordinary glass.

| Name | Command |
| --- | --- |
| six | `fill 6 173 -1 6 174 1 minecraft:sea_lantern` |
| twelve | `fill 6 172 -1 6 175 1 minecraft:sea_lantern` |
| twenty | `fill 6 172 -2 6 175 2 minecraft:sea_lantern` |
| panel | `fill 6 172 -3 6 175 2 minecraft:sea_lantern` |
| tint | `fill 5 171 -6 5 176 4 minecraft:tinted_glass` |
| glass | `fill 5 171 -6 5 176 4 minecraft:glass` |

Rebuild the room with white concrete in place of water. Repeat with
`dry-` in place of `wet-`, including `dry-torch.png`. Run
`python3 mods/skyreach/shaders/tools/check_partition.py /path/to/shots`.
Repeat with ray tracing off.

Look at the bottom of the back wall and the water in front of the torch.
The red light should reach the left corner and fade smoothly. A soft
shadow under the island is expected with ray tracing. The check measures
the red channel minus green in the corner and along two strips, so a sharp
edge cannot hide in the average colour of the whole pool.

To compare the same wave phases, rebuild the wet room above. Keep
temporal smoothing on. After three seconds, record the torch alone.

```sh
horizon-ctl export start torch --size 640x360 --fps 30 --frames 210
```

After the export finishes, apply the `twelve` command, wait three seconds
and export again with `twelve` as the name. Repeat for `panel` and `tint`
in that order. Run
`python3 mods/skyreach/shaders/tools/check_pool_shadow.py /path/to/exports --rt`.
Repeat without `--rt` on a separate set of exports with ray tracing off.
The check skips the first second, compares the wall and the shadow at
matching times, and measures the penumbra. A missing shadow fails the
traced check even if every frame looks the same.

### Redstone torches behind a fence

Keep the pool camera, midnight and the hidden HUD. Set the output to
1728×972. Start with a dry room.

```mcfunction
fill -7 169 -7 7 179 11 minecraft:white_concrete
fill -6 171 -6 6 176 4 minecraft:air
fill -3 172 6 2 175 6 minecraft:air
```

For each scene, clear the previous torches with
`fill -5 171 1 5 171 1 minecraft:air`. Place redstone torches at
`(x, 171, 1)` and fill from `(-5, 171, 0)` to `(5, 171, 0)` with the
block in the last column.

| Scene | Torch x coordinates | Block |
| --- | --- | --- |
| pair | −2, 2 | air |
| five | −4, −2, 0, 2, 4 | air |
| bars | −4, −2, 0, 2, 4 | iron_bars |
| oak | −4, −2, 0, 2, 4 | oak_fence |
| single | 0 | oak_fence |

Wait two seconds. Take two screenshots a quarter second apart, e.g.
`oak0.png` and `oak1.png`. Run `fill -3 172 6 2 175 6 minecraft:sea_lantern`
behind the wall and repeat for `oakP0.png` and `oakP1.png`. Replace the
panel with air before the next scene. Run
`python3 mods/skyreach/shaders/tools/check_torch_row.py /path/to/shots`
on each set, with ray tracing on and off. Check for stripes where the
lights meet and a circular edge across the shadow of the fence.

### Moving past redstone torches

With temporal smoothing enabled, nearby groups of unobstructed redstone
torches use at most two shadow rays per flame. Single torches and groups
behind partial blocks keep their previous sampling budget. Check that the
floor stays lit as the camera crosses the light grid and that a mob can
still cast a shadow.

Use the same dry room at midnight with the panel off. Enable entity
shadows. Start with the five torches from the `five` scene above.

| Scene | Change from the previous scene |
| --- | --- |
| open | Leave the space in front of the torches empty. |
| half | `fill -5 171 0 0 171 0 minecraft:oak_fence` |
| crowd | Replace the fence with air and summon the pig below. |
| entity | Keep the pig and only the centre torch at x = 0. |

```mcfunction
summon minecraft:pig 0.5 171 -0.5 {NoAI:1b,Silent:1b,Tags:["skyreach_sample"]}
```

Run the check after each change, replacing `SCENE` with the row name.

```sh
python3 mods/skyreach/shaders/tools/check_torch_motion.py SCENE --socket /path/to/ctl.sock --rt
```

The check records 180 frames at 640×360. It compares floor brightness
at rest and at matching positions on the return trip. With ray tracing,
`entity` and `crowd` also compare the shadows of the pig's legs with the
surrounding floor. Omit `--rt` when testing without ray tracing. To replay a recording,
replace `--socket /path/to/ctl.sock` with `--export /path/to/frames`.

### Steady lights and flames

Use the pool camera at midnight. Reset the room and put a single light
on the dry floor.

```mcfunction
fill -7 169 -7 7 179 11 minecraft:white_concrete
fill -6 171 -6 6 176 4 minecraft:air
fill 5 171 -6 5 176 4 minecraft:white_concrete
setblock 1 171 1 minecraft:sea_lantern
```

With **Light from the lamps' side** on and **Less flashing** off, wait
three seconds and run
`horizon-ctl export start sea_lantern --size 640x360 --fps 30 --frames 324`.
After each export finishes, replace the light and repeat with the block
name as the export name. Use `glowstone`, `redstone_torch`, `torch` and
`soul_lantern`. Run
`python3 mods/skyreach/shaders/tools/check_lamp_pulse.py /path/to/exports`.
Repeat with ray tracing on.

The first three sources should hold steady. With a torch or soul lantern,
the left wall and floor should brighten together. Each flame has a phase
based on its block position. Nearby flames contribute in proportion to
the light that gets past obstacles. Outside the local grid the light
stays steady. Regular lanterns share a material with glowstone and lit
redstone lamps, so they also stay steady.

### Approaching a lamp and a shadow

Use an empty area of a disposable world in spectator mode, clear weather,
default shader settings, ray tracing off and a 16:9 window with the HUD
hidden. Wait for the chunks after teleporting. These commands replace blocks.

```mcfunction
tp @s 0 174 -12
gamerule minecraft:advance_time false
time set 18000
fill -12 168 -38 12 181 8 white_concrete hollow
fill -11 169 -37 11 180 7 air
setblock -4 174 5 sea_lantern
setblock 4 174 5 lantern
fill -3 170 6 -3 175 6 stone
fill 3 170 6 3 175 6 stone
```

Wait four seconds. With Pillow installed and `horizon-ctl` on PATH, run
`python3 mods/skyreach/shaders/tools/check_lamp_range.py distance --socket /path/to/ctl.sock`.
The camera backs away and zooms in to keep the back wall the same size.
Watch the shadow between the pillars and both pools of light. Omit the
socket to repeat the measurement on an existing capture.

### The edge of the lamp map

The map of lamps ends 40 blocks from the camera. Use an empty area of a
disposable world in spectator mode, clear weather, default shader settings,
ray tracing on and a 16:9 window with the HUD hidden. Wait for the chunks
after teleporting. These commands replace blocks.

```mcfunction
tp @s 0 255 -20
gamerule minecraft:advance_time false
time set 18000
fill -9 247 -46 9 263 9 white_concrete hollow
setblock -6 249 4 lantern
fill 4 252 10 9 258 14 white_concrete hollow
setblock 6 255 11 lantern
```

Wait four seconds. With Pillow installed and `horizon-ctl` on PATH, run
`python3 mods/skyreach/shaders/tools/check_lamp_edge.py edge --socket /path/to/ctl.sock`.
The camera backs away from 20 to 54 blocks and zooms in. The pool of light
above the lantern shrinks slowly past 40 blocks and never goes out at once.
The wall in front of the second lantern stays dark. Then fly along a hall
with pillars and lamps: no pillar may light up at once on the way in.

### Walking between two lamps

In an empty part of the same test world, turn ray tracing off and keep
**Coloured lamps** and **Light from the lamps' side** at their defaults.
Use a 16:9 view. These commands replace blocks in the room.

```mcfunction
tp @s 8 172 0
time set 18000
fill -4 170 -14 22 179 15 minecraft:white_concrete
fill -3 171 -13 21 178 14 minecraft:air
setblock 15 171 -8 minecraft:soul_lantern
setblock 15 171 8 minecraft:lantern
```

The two lamps are exactly 16 blocks apart. The old shader stored only
one of them and switched the colour of the whole wall at Z 0.5.
Capture a short crossing and return after the light has settled.

```sh
mkdir -p midpoint
for step in 0 1 2; do
    z=0.4
    if [ "$step" = 1 ]; then z=0.6; fi
    horizon-ctl camera pose 0.5 173 "$z" -90 4 --fov 70
    sleep 3
    horizon-ctl screenshot "$PWD/midpoint/frame_$step.png"
done
python3 mods/skyreach/shaders/tools/check_lamp_motion.py midpoint
```

Repeat with ray tracing on. The walls and the ceiling must not show an
outline with steps where the block light of a lantern ends, and no dark
ring may run around the light on the floor. For a continuous pass, use
the same check on a Horizon export taken while moving from Z 0 to 1 and
back in 0.025-block steps. Use `--skip N` to omit the first N frames of warm-up.

### Turning past lamps

Use a fresh disposable world on seed 24, spectator mode, clear weather,
a fixed clock at midnight and default Skyreach settings. Start Horizon
offscreen with a control socket. These commands replace blocks in the
test area. Wait for the chunks to load after teleporting.

```mcfunction
tp @s 2 172 1
fill -5 170 -4 12 177 15 minecraft:white_concrete
fill -4 171 -3 11 176 12 minecraft:air
setblock 0 171 8 minecraft:soul_lantern
setblock 3 171 8 minecraft:lantern
```

With Pillow installed and `horizon-ctl` on PATH, run the following command.
The camera turns until only one lantern is visible, then turns back.
Both lamps share a four-block cell. Watch for a sudden change on the wall.

```sh
python3 mods/skyreach/shaders/tools/check_lamp_turn.py pair --socket /path/to/ctl.sock
```

Add one redstone torch at a time. Run the same turn after each command,
using `three` and then `four` in place of `pair`. Add `--rt` for all three
recordings with ray tracing on.

```mcfunction
setblock -2 171 4 minecraft:redstone_torch
setblock -3 171 4 minecraft:redstone_torch
```

Watch the right wall as the torch tips enter the frame. With ray
tracing on, the blue shadow should stay smooth even when a dim torch
uses a ray that would have sampled the warm lantern.

With ray tracing off, check that the wall keeps its colour on the
return turn. A torch can match the block light at the wall even when
brighter lamps reach it diagonally. Skyreach compares the torch with
the light that gets past nearby obstacles. The test follows a patch at
(-4, 172.5, 6) from 14° to 43° and compares it at each matching angle.

To test **Lamp shadows** on **High**, keep both torches, add two
more at the back and run the turn with `six --rt`. Use `six` without
`--rt` to check the same scene with ray tracing off.

```mcfunction
setblock -2 171 12 minecraft:redstone_torch
setblock -3 171 12 minecraft:redstone_torch
```

Return to default settings. Replace the room with a row of three lamps
and two more by the far wall.

```mcfunction
tp @s 11 172 0
fill -3 170 -21 34 179 21 minecraft:white_concrete
fill -2 171 -20 33 178 20 minecraft:air
setblock 28 171 -6 minecraft:soul_lantern
setblock 28 171 6 minecraft:lantern
setblock 12 171 -16 minecraft:lantern
setblock 12 171 0 minecraft:lantern
setblock 12 171 16 minecraft:lantern
```

```sh
python3 mods/skyreach/shaders/tools/check_lamp_turn.py row --socket /path/to/ctl.sock
```

Watch the ceiling above the right lamp on both passes. The light should
already reach it when the lantern first enters the frame. In the smaller
room the two colours should blend across the ceiling and rear wall.
When looking straight down the larger room, check the ceiling between
the centre and right lanterns. A diagonal dark line can stay put even
when the light is steady. The row test compares that strip with the
ceiling on either side of it on both passes.

The checks compare the ceiling, wall and floor at the same camera angle
on the outward and return turns. They also track the far wall at 30 fps.
The pair test measures the change in red minus blue over ten pixels
across the two pools of light. Use `--export /path/to/frames` in place
of `--socket` to recheck a recording. Repeat with ray tracing on.

For the traced pair, add `--rt` to the check. The soul lantern partly
blocks the warm light. Follow the lower right wall as it enters the
frame. The shadow should stay blue without a scatter of bright dots.
The check follows the same patch through both turns and measures noise
in the red channel, where the warm light makes the largest difference.
It also checks the shadow on the floor behind the soul lantern so losing
the shadow cannot pass as a reduction in noise.

The native mod indexes emitters from rendered sections at every render
distance, including when LOD is off. Detailed far tiles supply sources
for columns outside the full meshes. The receiving face's block light
anchors the brightness. The emitter list supplies colour, incidence
and a bounded adjustment for weak sources along diagonals. Where a
source is missing, the shader uses Horizon's grid only for the tint.
In every dimension it checks the blocks between a surface and nearby
lanterns, torches, sea lanterns, glowstone, lit redstone lamps, glow
lichen, small glowcaps and chanterelles. An 88-block cube stores direct
light, its direction and light reflected from nearby surfaces. A 16-block
border on each side supplies lamps that shine into the cube. The central
40-block cube also tracks moving light and daylight.
Each eight-block region tracks up to 32 regular sources and eight
redstone torches. A panel behind a wall can fill all 24 slots in
Horizon's light list. Skyreach keeps the strongest visible local lamp
or, when the regular lamps are blocked, the group of nearby redstone
torches. Without ray tracing, each cell uses the torches with an open
path to it. With ray tracing, shadows are tested per pixel. The group
shares the existing ray budget with the other light sources.

When the pack loads, the native mod divides each slab and stair into
eight half-size cubes using the block state's outline. This also covers
waterlogged steps. The shader checks which parts of an opening line up
between a lamp and a surface.

For fences, gates, bars, doors and trapdoors, Skyreach measures coverage
on a 16 × 16 grid from each axis. It samples holes in the loaded texture
once when the pack loads. A beam crossing two adjacent rails in one
block of travel splits its attenuation between them according to the
distance travelled in each. A door or trapdoor also records which side
of the block it covers. Light can pass over a horizontal trapdoor and
through the holes in an upright one. These shadows approximate the
total open area, so individual holes have no matching spots of light.
Animated textures use the frame available at load time. Resource packs
that replace lamp sprites or change model shapes can give different results.
Beyond the grid, light can still cross a thin wall.

With **Light from the lamps' side** enabled, each open cell receives
light from its six neighbours once per frame. A solid face reflects some
light back into the room. Skyreach estimates reflectance from the block
material. For example, white concrete reflects more light than black
concrete, and red wool tints the light red. Unrecognised walls use a
neutral grey. Reflections take a few frames to settle after a change.

### Two lit rooms

Use the same world settings as the turn test. Start with two rooms
separated by one block of white concrete.

```mcfunction
tp @s 0 172 -5
fill -7 170 -7 11 177 6 minecraft:white_concrete
fill -6 171 -6 4 176 4 minecraft:air
fill 6 171 -6 10 176 4 minecraft:air
setblock 0 171 1 minecraft:lantern
```

Set the camera with `horizon-ctl camera pose 0.5 174 -5.5 0 9 --fov 70`.
Hide the HUD. Wait at least two seconds after each change and capture
`lantern-<scene>.png` at 16:9.

| Scene | Change |
| --- | --- |
| alone | Initial room |
| single | `setblock 6 171 1 minecraft:soul_lantern` |
| panel | `fill 6 172 -2 6 175 2 minecraft:sea_lantern` |
| tint | `fill 5 171 -6 5 176 4 minecraft:tinted_glass` |
| clear | `fill 5 171 -6 5 176 4 minecraft:glass` |
| closed | `fill 5 171 -6 5 176 4 minecraft:white_concrete` |

Empty the second room with `fill 6 171 -6 10 176 4 minecraft:air`.
Swap the lantern types and repeat with `soul_lantern-<scene>.png`.
Run `python3 mods/skyreach/shaders/tools/check_lamp_rooms.py /path/to/shots`
for each ray tracing setting. Only the clear glass should let the panel
change the colour of the floor, rear wall and ceiling.

### Light around a corner

Use the camera and settings from the two-room test. Build a partition
that hides the lantern from the camera. Save the first shot as `night.png`.

```mcfunction
tp @s 0 172 -5
fill -7 170 -7 10 177 7 minecraft:white_concrete
fill -6 171 -6 9 176 6 minecraft:air
fill 3 171 -6 3 176 6 minecraft:white_concrete
```

Save each shot as `warm-<scene>.png` after the light settles.
For the `turn` scene, take a second shot about a third of a second
later with the suffix `-turn-1.png`. Keep the camera still.

| Scene | Change |
| --- | --- |
| sealed | `setblock 5 171 2 minecraft:lantern` |
| turn | `fill 3 171 3 3 176 6 minecraft:air` |
| black | `fill -6 171 7 9 176 7 minecraft:black_concrete` |
| red | `fill -6 171 7 9 176 7 minecraft:red_concrete` |
| white | `fill -6 171 7 9 176 7 minecraft:white_concrete` |

Remove the partition with `fill 3 171 -6 3 176 6 minecraft:air`, then
rebuild it. Repeat the table with a soul lantern and the prefix `cool-`.
Remove and rebuild the partition again and save `closed.png`.

Run `python3 mods/skyreach/shaders/tools/check_lamp_bounce.py /path/to/shots`
with each set of captures. The shaded side of the partition should pick
up the wall colour only while the gap is open. Check the floor and
ceiling for sharp steps along the edge of the light.

### Light through slabs and stairs

Use the same world settings and camera as the corner test. Run the
native mod so both the block outlines and the shader are installed.
Build a white room with a sea lantern behind a partition.

```mcfunction
tp @s 0 172 -5
fill -7 170 -7 7 177 9 minecraft:white_concrete
fill -6 171 -6 6 176 7 minecraft:air
fill -6 171 2 6 176 2 minecraft:white_concrete
setblock 0 173 4 minecraft:sea_lantern
```

Run `fill -3 173 2 3 173 2 minecraft:<block>` for each row in order.
Wait two seconds and save each view as `<scene>.png`.

| Scene | Block |
| --- | --- |
| solid | `stone` |
| bottom | `stone_slab[type=bottom]` |
| top | `stone_slab[type=top]` |
| stairs | `stone_stairs[facing=east,half=bottom]` |
| open | `air` |
| closed | `stone` |

Build a second partition immediately behind the first. Save `aligned.png`.

```mcfunction
fill -3 173 2 3 173 2 minecraft:stone_slab[type=bottom]
fill -6 171 3 6 176 3 minecraft:white_concrete
fill -3 173 3 3 173 3 minecraft:stone_slab[type=bottom]
```

Repeat the last command with `type=top` and save `opposite.png`.
Remove the second partition with `fill -6 171 3 6 176 3 minecraft:air`.
Use the first partition's command with `stone_slab[type=double]` for
`double.png` and `stone_slab[type=bottom,waterlogged=true]` for `wet.png`.
Run `python3 mods/skyreach/shaders/tools/check_lamp_shapes.py /path/to/shots`
for each ray tracing setting. It measures the wall above the slit, away
from the visible lamp.

### Light through gates

Start with the same room and camera as the slab test, with a single
partition. Run `fill -3 173 2 3 173 2 minecraft:<block>` for each row.
Wait two seconds before saving each `<scene>.png`.

| Scene | Block |
| --- | --- |
| stone | `stone` |
| fence | `oak_fence` |
| closed | `oak_fence_gate[facing=north,open=false]` |
| opened | `oak_fence_gate[facing=north,open=true]` |
| again | `oak_fence_gate[facing=north,open=false]` |
| side | `oak_fence_gate[facing=east,open=false]` |
| air | `air` |

Run `python3 mods/skyreach/shaders/tools/check_lamp_gates.py /path/to/shots`
with each set of captures. Light should pass between the rails of the
closed gates and increase when the gates open or turn sideways.

### Shadows at rail joints

Rebuild the slab test room with a single partition at Z 2. At midnight,
set `horizon-ctl camera pose 0.5 176.5 -1.5 0 90 --fov 70` for a 16:9
view of the floor. Use `fill -6 171 2 6 176 2 minecraft:<block>` for
each row. Wait at least 1.5 seconds and save each `<scene>.png`.

| Scene | Block |
| --- | --- |
| stone | `stone` |
| air | `air` |
| bars | `iron_bars` |
| fence | `oak_fence` |
| closed | `oak_fence_gate[facing=north,open=false]` |
| opened | `oak_fence_gate[facing=north,open=true]` |
| shut | `oak_fence_gate[facing=north,open=false]` |
| solid | `spruce_trapdoor[facing=north,open=true]` |
| cutout | `oak_trapdoor[facing=north,open=true]` |

Before opening the gates, save three more views of the closed gates
at 320 ms intervals as `still0.png` through `still2.png`. Run
`python3 mods/skyreach/shaders/tools/check_lamp_rails.py /path/to/shots`.
Repeat with ray tracing on and pass `--rt` to the script. Only the traced
view should show individual posts in the pool of light.

### Light through bars and panels

Use the same room and camera as the gate test. Run
`fill -3 173 2 3 173 2 minecraft:<block>` in order and save each
`<scene>.png` after two seconds.

| Scene | Block |
| --- | --- |
| stone | `stone` |
| bars | `iron_bars` |
| copper | `copper_bars` |
| pane | `glass_pane` |
| blue | `blue_stained_glass_pane` |
| tinted | `tinted_glass` |
| oak | `oak_trapdoor[facing=north,open=true]` |
| iron | `iron_trapdoor[facing=north,open=true]` |
| solid | `spruce_trapdoor[facing=north,open=true]` |
| rear | `spruce_trapdoor[facing=south,open=true]` |
| flat | `spruce_trapdoor[half=bottom,open=false]` |
| top | `spruce_trapdoor[half=top,open=false]` |
| air | `air` |
| again | `iron_bars` |

After `bars.png`, take four more shots about 0.3 seconds apart as
`still0.png` through `still3.png`. Turn the camera to yaw 145 for a
second. Return to yaw 0, wait two seconds and save `return.png`.

Next, place both halves of a row of spruce doors. Save `door.png`.

```mcfunction
fill -3 173 2 3 173 2 minecraft:spruce_door[half=lower,facing=north,open=false] strict
fill -3 174 2 3 174 2 minecraft:spruce_door[half=upper,facing=north,open=false] strict
```

In both commands replace `open=false` with `open=true,hinge=left` for
`left.png`, then `open=true,hinge=right` for `right.png`. Repeat the
closed commands for `shut.png`. Clear the opening with
`fill -3 173 2 3 174 2 minecraft:air` and save `wide.png`.
Restore the upper row with `fill -3 174 2 3 174 2 minecraft:white_concrete`.
Use the original slit command with `iron_bars[waterlogged=true]` for
`wet.png`, then `iron_bars` for `dry.png` after the water drains.

Run `python3 mods/skyreach/shaders/tools/check_lamp_panels.py /path/to/shots`
for both ray tracing settings. It measures the wall above the opening,
checks both hinge directions and compares the light before and after the turn.

### Light through adjoining trapdoors

Use the [rail joint room](#shadows-at-rail-joints) and its overhead
camera. Replace the whole partition with `fill -6 171 2 6 176 2 <block>`.
Wait two seconds before saving each view as `<scene>.png`.

| Scene | Block |
| --- | --- |
| stone | `stone` |
| air | `air` |
| north | `oak_trapdoor[facing=north,open=true]` |
| south | `oak_trapdoor[facing=south,open=true]` |
| iron | `iron_trapdoor[facing=north,open=true]` |
| solid | `spruce_trapdoor[facing=north,open=true]` |
| rear | `spruce_trapdoor[facing=south,open=true]` |
| side | `oak_trapdoor[facing=east,open=true]` |
| return | `oak_trapdoor[facing=north,open=true]` |

After `north`, leave the scene still and take three further shots
320 ms apart as `still0.png` through `still2.png`. After `return`, keep
the camera pointing down. Set camera X to -0.5, 1.5 and 0.5 in turn
and save `west.png`, `east.png` and `home.png` after 700 ms each.

Add a second layer and save `pair.png`. Remove that layer, then replace
half of the original wall with solid panels for `half.png`.

```mcfunction
fill -6 171 3 6 176 3 oak_trapdoor[facing=south,open=true]
fill -6 171 3 6 176 3 air
fill -6 171 2 -1 176 2 spruce_trapdoor[facing=north,open=true]
```

Clear the partition and move the lantern overhead.

```mcfunction
fill -6 171 2 6 176 2 air
setblock 0 173 4 air
setblock 0 175 0 sea_lantern
```

Set `horizon-ctl camera pose 0.5 172.85 0.5 0 90 --fov 70` and capture
`sky.png`. Use `fill -6 173 -6 6 173 7 <block>` with
`oak_trapdoor[half=bottom]`, `oak_trapdoor[half=top]` and
`spruce_trapdoor[half=bottom]` for `bottom.png`, `top.png` and `ceiling.png`.

Pass this series as `--wall /path/to/partition` to the panel check
above for each ray tracing setting. A diagonal crossing two panels
in the same layer should leave a smooth pool of light on the floor.
An additional layer should darken it.

### Lamp noise after a turn

Use the [trapdoor partition](#light-through-adjoining-trapdoors) in
the north configuration at midnight. With temporal smoothing on, hold
a 56-frame export at 960 × 540 and 60 FPS. Keep the camera at
`0.5 176.5 -1.5`, yaw 0 and FOV 70. Start at pitch 90. Counting from
zero, set pitch to -80 before frames 10, 24, 38 and 52. Return to 90
before frames 14, 28 and 42.

Repeat with ray tracing on and off. On a traced shadow, Skyreach reuses
the neighbours already read by temporal smoothing while the first few
frames accumulate. It checks for changes in depth and colour to keep the
edge of a block sharp. To test that edge with ray tracing on, replace
part of the floor and record just the first 28 frames of the same sequence.

```mcfunction
fill -5 170 -4 -1 170 0 birch_planks
fill -2 170 -4 -2 170 0 black_concrete
```

Run `python3 mods/skyreach/shaders/tools/check_lamp_history.py /path/to/turns`
for both recordings of the white floor. Add `--edge /path/to/planks` for
the run with ray tracing. Check the floor for diagonal bands both on the
first frame and nine frames later. The test compares fine detail one
pixel left and five down, where the old pattern repeated. It also checks
for flicker across larger patches during the first three frames, isolated
bright pixels and lost contrast at the concrete border.

### Stained glass

All 16 dyes filter nearby lamp light and direct sunlight. The colours
are pale, because much of the light passes a pane without meeting the
dye. Adjacent beams mix on the receiving surface. Clear glass stays
neutral and tinted glass blocks lamp light.

**Coloured lamps** adjusts the cast on nearby surfaces. The glass itself
keeps its colour at zero. Leave **Light from the lamps' side** enabled
for coloured lamp light.

A patch of sunlight takes its colour from the shadow map. The game draws
the texture of each pane into it, so the patch has the shape of the
window, reaches as far as the shadows do and follows custom textures.
The glow on the walls and the light of lamps come from the local 40-block
grid instead. The grid treats a pane as a whole cell, uses the vanilla dye
palette and checks up to 15 blocks towards the sun. With **Shadows** off it
also colours the sunlight.

The shadow map keeps only the sheet of glass nearest to the sun. A second
map, also seen from the sun, adds the dye of the sheets below it. Once a
frame every block of glass around the camera sends a ray towards the sun,
and the lowest sheet of each half block goes into the map. The patch on
the floor and the beam in the air both read it. The colours of the
lower sheets are complete for glass up to 44 blocks from the camera and
fade out by 56, where the scan of blocks ends. Farther away the light has
the colour of the outer sheet alone. Two touching layers of the same dye
count as one thick pane. Between the lower two of three sheets the light
also has the colour of the outer one alone.

To check the edges, build a dark room with a white floor and a stone wall
four blocks thick on the east side. Give the wall two windows of blue
glass on the outside, five blocks wide and seven high, and add a sheet of
red glass on the inside of one of them. Set the time to 1100. Both
patches on the floor should fade into the shade without a pale line
around them.

To check glass in the distance, build a white wall with windows of red
and blue glass and look at it from 300 blocks away in rain. The panes
should fade into the haze with the wall. Without the wall around them no
coloured marks may remain.

#### Checking the blend

Use the turn test settings and the native mod. Set the camera with
`horizon-ctl camera pose 0.5 174 -5 0 12 --fov 70`. Build a white room
with two sea lanterns and a clear partition.

```mcfunction
tp @s 0 172 -5
fill -7 170 -7 7 177 9 minecraft:white_concrete
fill -6 171 -6 6 176 7 minecraft:air
setblock -3 173 4 minecraft:sea_lantern
setblock 3 173 4 minecraft:sea_lantern
fill -6 171 2 6 176 2 minecraft:glass
```

Give the exposure ten seconds to settle after the lanterns light up the
dark room, then wait two seconds per change. Save `plain.png` and split
the partition.

```mcfunction
fill -6 171 2 -1 176 2 minecraft:red_stained_glass
fill 0 171 2 6 176 2 minecraft:blue_stained_glass
```

Save `split.png` and `repeat.png` half a second apart. Save `ceiling.png`
at camera pose `0.5 175 -4 0 -13 --fov 70` and return to the first pose.
Repeat the last two fills with the corresponding panes for `panes.png`,
then use lime stained glass on both sides for `green.png`. Restore the
clear partition for `again.png`.

Move the camera to `0.5 175 -4 0 45 --fov 70`. Clear the room and let
the daylight settle for four seconds before saving `sky.png`.

```mcfunction
fill -6 171 -6 6 176 7 minecraft:air
time set 6000
fill -6 177 -5 6 177 6 minecraft:glass
```

Split the roof, wait three seconds and save `skylight.png`.

```mcfunction
fill -6 177 -5 -1 177 6 minecraft:red_stained_glass
fill 0 177 -5 6 177 6 minecraft:blue_stained_glass
```

Restore the clear roof and save `skyagain.png` after three seconds.
Run `python3 mods/skyreach/shaders/tools/check_glass.py /path/to/shots`
for both ray tracing settings.

#### Daylight on the walls

Coloured daylight spreads through open faces of the local grid. Adjacent
windows can tint the same wall. The shader estimates the diffuse colour
from the strongest paths and mixes their hues over several frames.
An opaque partition stops the spread. The direct beam averages the
colour over the glass alone and takes its brightness from the shadow of
the frame, so the edge of a roof cannot add a white border.

Use the same white room, clear the interior and restore the solid roof.
Set noon and camera pose `0.5 174 -5 0 0 --fov 70`. Wait two seconds
after each fill unless noted.

```mcfunction
fill -6 171 -6 6 176 7 minecraft:air
fill -7 177 -7 7 177 9 minecraft:white_concrete
fill -3 177 -1 3 177 4 minecraft:glass
```

1. Save `plain.png`. Repeat the last fill with red stained glass for
   `red.png`. Run `fill 0 177 -1 3 177 4 minecraft:blue_stained_glass`.
   Save `split.png` and `repeat.png` half a second apart. Save `floor.png`
   at pose `0.5 175 -4 0 43 --fov 70`. Restore the clear skylight and
   save `floor_clear.png`. Return to the original pose for `clear.png`.
2. Fill the skylight with white concrete. Run
   `fill -7 172 -3 -7 175 4 minecraft:glass` for `window.png`. Repeat
   with `lime_stained_glass_pane` for `side.png`. Restore white concrete
   in that wall.
3. Build two rooms and set the camera to `2.5 174 -4 0 0 --fov 70`.

```mcfunction
fill 2 177 -3 5 177 5 minecraft:glass
fill -5 177 -3 -2 177 5 minecraft:glass
fill -1 171 -6 -1 176 7 minecraft:white_concrete
```

Save `neutral.png`. Repeat the second fill with red stained glass for
`wall.png`. Repeat the third fill with air for `joined.png`. The white
room should pick up red only after the partition disappears.
Run `python3 mods/skyreach/shaders/tools/check_glass_room.py /path/to/shots`
with ray tracing on and off. The check compares each wall with the same
wall under clear glass, because a pale red over blue shade looks grey.

#### Reflected daylight

Sunlight through coloured glass picks up the colour of the surface it
hits. A pale floor casts more light back onto nearby walls than a dark
floor. The shader estimates reflectance by material and spreads light
one cell per frame through open faces. Custom textures keep the
reflectance of the original block.

Use the white room at noon, clear weather and camera pose
`0.5 174 -5 0 0 --fov 70`. Wait two seconds after each change.

```mcfunction
fill -7 170 -7 7 177 9 minecraft:white_concrete
fill -6 171 -6 6 176 7 minecraft:air
fill -2 177 1 2 177 5 minecraft:red_stained_glass
```

Save `white.png`. Run each command below in order and save
`black.png`, `white_return.png` and `sealed.png` respectively.

```mcfunction
fill -6 170 -6 6 170 7 minecraft:black_concrete
fill -6 170 -6 6 170 7 minecraft:white_concrete
fill -2 177 1 2 177 5 minecraft:white_concrete
```

Run `python3 mods/skyreach/shaders/tools/check_glass_bounce.py /path/to/shots`
with ray tracing on and off. The check measures the same four patches
of the back wall in all four shots.

#### Screens above a skylight

A fence or trapdoor above the glass changes how much light reaches the
walls. The shader estimates the area facing the sun from the three
projections of each block. The shadow map draws the individual gaps.
A raised lid can still admit light from the sides.

Rebuild the room in **Reflected daylight** with its red skylight.
Clear the two rows above the roof with
`fill -6 178 -6 6 179 7 minecraft:air`. Keep the camera and time fixed.
Run `fill -2 178 1 2 178 5 minecraft:<block>` for each row and save
`<scene>.png` after the light settles.

| Scene | Block |
| --- | --- |
| clear | `air` |
| stone | `white_concrete` |
| solid | `spruce_trapdoor[half=bottom,open=false]` |
| upper | `spruce_trapdoor[half=top,open=false]` |
| cutout | `oak_trapdoor[half=bottom,open=false]` |
| upright | `spruce_trapdoor[facing=north,open=true]` |
| slab | `stone_slab[type=bottom]` |
| bars | `iron_bars` |
| fence | `oak_fence` |
| closed | `oak_fence_gate[facing=north,open=false]` |
| opened | `oak_fence_gate[facing=north,open=true]` |
| shut | `oak_fence_gate[facing=north,open=false]` |
| again | `air` |

After `closed.png`, take three more shots a third of a second apart
as `still0.png` through `still2.png`. Step the clock from 6000 to 7800
by 100 ticks, saving `t6000.png` through `t7800.png`. Return to noon
before opening the gates. After `again.png`, cover the underside with
`fill -2 176 1 2 176 5 minecraft:spruce_trapdoor[half=top,open=false]`
and save `undertop.png`. Clear that row, replace the red skylight with
clear glass and repeat `upper` and `cutout` as `upper_clear.png` and
`cutout_clear.png`. The dye is weakest under these two screens, so the
check compares them with clear glass.

Run `python3 mods/skyreach/shaders/tools/check_sky_screens.py /path/to/shots`
for both ray tracing settings. This checks light on the wall and floor.
Use the lamp test above to compare gates viewed from the front.

#### Narrow windows and moving sunlight

The shader keeps the direct beam and diffuse cast separate. More open
faces let in more light. Direct skylight dilutes the cast in uncovered
areas. For side lighting, the grid looks for sky outside the pane and a
frame or another block along its width. This is an approximation for
free-standing glass and unusual window shapes.

Use the white room above at noon with camera pose
`0.5 174 -5 0 0 --fov 70`. Restore all walls and the solid roof, then
clear the interior. Wait two seconds per shot. Start with a single
`setblock 0 177 1 minecraft:red_stained_glass` for `hole.png`.

1. Run `fill -3 177 -1 3 177 4 minecraft:red_stained_glass` for
   `large.png`. Add a blue layer with
   `fill -3 178 -1 3 178 4 minecraft:blue_stained_glass` for `stack.png`.
   Swap the two colours for `swap.png`. Both shots should show the same
   mauve, darker than the red alone. Replace the upper layer with air.
2. Run `fill -3 177 -1 -1 177 4 minecraft:blue_stained_glass`.
   Save `slant.png` at time 7600 and `low.png` at 8200.
3. Return to time 6000. For X from -3 to 3, run
   `fill X 177 -1 X 177 4 minecraft:<colour>_stained_glass`
   with blue at even X and red at odd X. Save `floor.png` at camera
   pose `0.5 175 -4 0 43 --fov 70`. Return to the original pose.
4. Restore the clear skylight with `fill -3 177 -1 3 177 4 minecraft:glass`.
   Run `fill 4 171 2 4 172 2 minecraft:red_stained_glass` for `decor.png`.
   Replace the post with air for `again.png`.
5. Build three pillars and save `columns.png`.

```mcfunction
fill -6 177 -5 6 177 6 minecraft:white_concrete
fill -5 177 0 -3 177 5 minecraft:lime_stained_glass
fill -1 177 0 1 177 5 minecraft:red_stained_glass
fill 3 177 0 5 177 5 minecraft:blue_stained_glass
fill -4 171 3 -4 175 3 minecraft:white_concrete
fill 0 171 3 0 175 3 minecraft:white_concrete
fill 4 171 3 4 175 3 minecraft:white_concrete
```

Run `python3 mods/skyreach/shaders/tools/check_apertures.py /path/to/shots`
on both sets of captures.

#### Glass at contact edges

When sampling daylight at a surface, Skyreach excludes solid cells from
the colour average. For a moving sun it projects a cell onto each layer
along the main direction of the beam. The tint changes with the area
covered by each pane and the surrounding frame.

Use the three pillars from the preceding test at noon. Turn **Clouds**
off, or a cloud before the sun takes the colour out of some of the
shots. Set the camera to `0.5 172.8 -1 0 19 --fov 70` and save
`base.png`.

1. Change only the camera X coordinate. Use 0.30, 0.12, 0.04, -0.04,
   -0.12, -0.30, 0.04 and 0.50 in order. Save `step0.png` through
   `step7.png` after 0.25 seconds at each position. Wait another second
   and save `return.png`.
2. Run `time set T` for T from 6000 to 7800 in steps of 50. Wait
   0.27 seconds at each time and save `t6000.png` through `t7800.png`.
3. Return to noon and run `fill -1 177 0 1 177 5 minecraft:glass`
   for `clear.png`. Restore the red stained glass.
4. Run `fill -1 171 2 1 171 2 minecraft:white_concrete` for `ledge.png`.
   Replace the ledge with air for `restore.png`. Wait two seconds
   after each change of blocks.

Run `python3 mods/skyreach/shaders/tools/check_glass_motion.py /path/to/shots`
on both sets. The check tracks colour at the foot of the pillar across
a lighting grid boundary and measures seven patches as the sun moves.
The shadow of the frame crosses the floor with a sharper edge than the
glow on the walls, so the walls have a lower limit.

#### Beams in a long hall

Dust in the air shows the beams of a window. The shader decides for each
stretch of air whether a roof covers it, using the highest solid block of
every column within 60 blocks. The light at the camera has no say, so a
beam keeps its strength while you walk towards it. Leaves are no roof.

Use the turn test settings at time 900, when the sun shines straight
through the east wall. The hall is open at the west end, so the walk
starts in daylight and continues in the dark.

```mcfunction
tp @s 0 176 0
time set 900
fill -31 169 -9 31 186 9 minecraft:stone_bricks hollow
fill 31 175 -4 31 183 4 minecraft:orange_stained_glass
fill -31 170 -8 -31 185 8 minecraft:air
```

For X from -26 to 16 in steps of 5.25, run `tp @s X 172.38 0 -90 -6` and
set `horizon-ctl camera pose X 174 0 -90 -6 --fov 70`. The player has to
come along, because the light at the player drives the exposure. Save
`open0.png` through `open8.png` one second after each step. Fill the
window and the open end with stone bricks and repeat the walk for
`sealed0.png` through `sealed8.png`.

Run `python3 mods/skyreach/shaders/tools/check_room_shafts.py /path/to/shots`
with ray tracing on and off. It compares the wall below the window with
the wall on either side. The beam should be visible from the far end and
change little from one step to the next. The sealed hall should stay dark
from the first shot on. Distant haze has the colour of the sky only where
some of the way to the wall lies under the open sky.

Open the west end again and look out from X = 20. The land outside should
fade into the same haze as from the doorstep. Then stand at the centre of
a roof 57 blocks wide and 12 blocks above a meadow and look out in all
four directions. The haze over the land should not change at the edge of
the roof's shadow or anywhere else.

### Light through crystals

This scene needs Deepwild as well. Use a disposable creative Overworld and
stand at (-298, 126, -298), so that the chunks load. These commands build a
dark room with a lantern behind three crystals.

```mcfunction
gamerule minecraft:advance_time false
time set 6000
fill -310 120 -310 -286 131 -286 minecraft:deepslate_tiles hollow
fill -309 121 -301 -287 130 -301 minecraft:calcite
fill -309 121 -293 -287 130 -293 minecraft:tuff
fill -301 122 -293 -300 125 -293 deepwild:pale_violet_crystal[lit=false]
fill -299 122 -293 -298 125 -293 deepwild:pale_rose_crystal[lit=false]
fill -297 122 -293 -296 125 -293 deepwild:pale_honey_crystal[lit=false]
setblock -298 123 -290 minecraft:lantern
```

| View | X | Y | Z | Yaw | Pitch |
| --- | ---: | ---: | ---: | ---: | ---: |
| Room | -291 | 124.5 | -294.5 | 124 | 5 |

- The calcite wall of the room is amber opposite the honey crystals and
  rose next to that.

Repeat with ray tracing on and off.

### Reflected light from fulgurite

Enable Deepwild and Skyreach with water effects on and ray tracing off.
In a disposable Overworld, build two rooms under open sky. The torch in
the second room matters because darkness alone hides the moving light.

```mcfunction
gamemode spectator
gamerule minecraft:advance_time false
time set 6000
tp @s 2036 105 -2080
fill 2030 98 -2090 2055 110 -2074 minecraft:stone
fill 2031 100 -2089 2040 109 -2075 minecraft:air
fill 2042 100 -2089 2054 109 -2075 minecraft:air
fill 2033 99 -2085 2038 99 -2079 minecraft:water
setblock 2035 110 -2082 deepwild:fulgurite[up=true]
setblock 2035 111 -2082 deepwild:fulgurite[down=true]
setblock 2047 100 -2087 minecraft:torch
```

Stand over the water. Check for moving light on the walls and ceiling.
In the dry room, look from `2043 102 -2088` towards `2054 105 -2079`.
Only the torch should light the stone. Run these commands one at a time.

```mcfunction
fill 2041 100 -2084 2041 103 -2081 minecraft:air
fill 2041 100 -2084 2041 103 -2081 minecraft:stone
```

The moving light should appear opposite the opening and disappear when
you seal it. Repeat with ray tracing on, at noon and again at midnight.
Check that the shaft itself lets the reflected light through.

### Beams from mirrors

Stay in the same world and build a dark room with a beam that turns once.

```mcfunction
fill 2030 98 -2110 2055 110 -2094 minecraft:stone
fill 2031 100 -2109 2054 109 -2095 minecraft:air
setblock 2035 110 -2097 deepwild:fulgurite[up=true]
setblock 2035 111 -2097 deepwild:fulgurite[down=true]
setblock 2035 100 -2097 deepwild:mirror[aim=east]
setblock 2050 100 -2097 deepwild:mirror[aim=north_west]
setblock 2050 100 -2107 deepwild:light_catcher[facing=south]
```

Look along the beam, across it and from above. It should be one even line
without bright marks between blocks, and the room should stay dark around it.
Repeat at `time set 13000` and `time set midnight`. At night the beam is pale,
not blue like the shaft. In `weather thunder`, run
`summon minecraft:lightning_bolt 2035 112 -2097`: the beam and the room flash
white for a moment.

### Daylight in a tunnel

The local grid looks up to eight blocks above each cell to estimate
how much daylight can bounce off nearby surfaces. Neighbouring cells
exchange that estimate through open faces. The game's skylight still
determines whether any daylight reaches a surface. A low stone roof
reduces the bounce while the sun can still shine through a shaft.

Use the native mod in a disposable world with the turn test settings.
Set noon and use `horizon-ctl camera pose 40.5 53.35 -6.5 0 9 --fov 70`.
Save each named PNG after two seconds unless a step gives another time.

```mcfunction
tp @s 40.5 52 -6
time set 6000
fill 34 49 -10 46 63 18 minecraft:stone
fill 39 51 -8 41 53 15 minecraft:air
fill 39 54 0 41 112 2 minecraft:air
```

Save `wide.png`. Narrow the opening to one block and save `single.png`.

```mcfunction
fill 39 54 0 41 63 2 minecraft:stone
fill 40 54 1 40 63 1 minecraft:air
```

- Move the camera to `40.5 52.7 -2.5 0 18 --fov 70` for `close.png`.
  Run `setblock 40 58 1 minecraft:stone` through the control socket.
  Capture `plug.png` after 0.18 seconds and `dark.png` two seconds later.
  Replace that block with air for `reopened.png`.
- Run `fill 39 51 3 41 53 3 minecraft:stone`. Move the camera to
  `40.5 52.7 4.2 0 4 --fov 70` for `blocked.png`. Replace the partition
  with air for `behind.png`.
- Restore the first camera pose and run `time set 7800` for `slant.png`.
  Seal the shaft with `setblock 40 54 1 minecraft:stone` for `sealed.png`.

Run `python3 mods/skyreach/shaders/tools/check_skylight.py /path/to/shots`
with each set of captures, with ray tracing on and off.

Walk through a large church towards its windows with ray tracing on. The
light in the apse should change slowly all the way. The eyes only adapt
at once when a block closes the daylight off while you stand still.

### The sky over a pit

Daylight reaches the bottom of an open pit however deep it goes, and the
sky in the exit of a mine is the one outside. Use a normal world with the
ground near y 70.

```mcfunction
gamerule minecraft:max_block_modifications 200000
execute in minecraft:overworld run tp @s 30 80 30
time set 5000
weather clear
fill 0 24 0 60 63 50 minecraft:stone
fill 5 24 5 55 63 45 minecraft:air
fill 0 -16 0 60 23 50 minecraft:stone
fill 5 -16 5 55 23 45 minecraft:air
fill 0 -42 0 60 -17 50 minecraft:stone
fill 5 -40 5 55 -17 45 minecraft:air
fill 5 64 5 55 110 45 minecraft:air
fill 56 -40 23 90 -36 27 minecraft:stone hollow
fill 54 -39 24 89 -37 26 minecraft:air
```

Save one picture from each place after eight seconds.

| Camera | Expected |
| --- | --- |
| `30.5 -38.4 25.5 90 -60` | Blue sky with clouds, walls in the shade of a day |
| `58.5 -37.5 25.5 90 -20` | The bright pit behind a dark tunnel |
| `75.5 -37.5 25.5 90 0` | The tunnel stays dark, the pit is still bright |

Then visit a large natural cave below y 50 with no daylight. Its far walls
have to fade into the dark, not into blue, also where the ceiling is more
than 64 blocks up. Repeat under water and at midnight.

### Long halls and the view from a room

The local grid ends about 15 blocks from the camera. Farther away the map
of roofs, which is whole up to 48 blocks, tells a room from a street, and
the game's skylight how much of the sky a wall sees.

```mcfunction
tp @s 130 190 0
time set 6000
fill 100 180 -5 156 188 5 minecraft:white_concrete
fill 101 181 -4 155 187 4 minecraft:air
fill 101 188 -2 155 188 2 minecraft:glass
```

Look along the hall from `102 184 0.5 -90 2` at FOV 70. The walls should
keep their brightness to the far end, without a step 15 blocks away.

The air of a dark room is thick, but it ends at the door. Add a room that
is open to the east, far above the land:

```mcfunction
fill 100 180 -25 130 189 -11 minecraft:stone_bricks
fill 101 181 -24 129 188 -12 minecraft:air
fill 130 181 -21 130 187 -14 minecraft:air
```

Look out from `104 184 -17.5 -90 6` and then from `129 184 -17.5 -90 6`.
The land should be as clear from the back of the room as from its edge.
Repeat with `weather rain` and `weather thunder`, where both views should
be equally veiled.

Clouds start at y 192 and hang a little lower. Build a closed room there,
for example `fill 100 195 20 156 205 32 minecraft:stone_bricks hollow`,
and look along it while clouds pass. None of them may show inside.

### Fog in custom dimensions

A dimension can supply a different fog colour on consecutive frames. Check
the indirect light on a stationary stone wall in air, away from moving
shadows. Use a test dimension with a fog hook and record 80 frames at
30 fps. Keep the camera still. Set the fog distance to 100 blocks and
alternate these linear RGB values, counting from frame zero.

- Start with cool fog (0.062, 0.11, 0.17).
- Use warm fog (0.23, 0.14, 0.035) on frames 15, 17, 19 and 25 through 64.
- Use cool fog on all other frames.

Select a rectangle on the wall in pixels, left and top first. The check
skips twelve warm-up frames and measures the change in red minus blue.
The wall should warm gradually and start cooling when the fog switches back.

```sh
python3 mods/skyreach/shaders/tools/check_fog.py /path/to/frames --box 966 210 1018 250
```

### Ray tracing above distant terrain

Use the default settings of the pack, ray tracing on, a 60 FPS cap, **Adaptive
distant terrain** off and a distance of 128 chunks for far terrain. Start the game without `HORIZON_RT_CHUNKS`. Fly in a
curve above a lake for ten seconds while `horizon-ctl bench 10 raw` runs. A
still view proves nothing, because the cost grows once the camera moves.

The median frame should take 16.7 ms. Start the game again with
`HORIZON_RT_CHUNKS=8` and repeat the flight. It should be clearly slower,
which shows that the mod leaves the player's own number alone. At night, lamps
40 to 110 blocks away should look the same in both runs.

Then fly the same way with **Adaptive distant terrain** on, and with it off at
256 chunks and **Far Detail** on **Reduced**. No frame should take over 20 ms.

### Terrain hidden behind terrain

The game draws solid terrain as depth first and then shades only what stays
visible, as long as the pack cuts no holes of its own. Experimental lava does.
The mod installs another form of the pack for it.

Fly above a forest or a mountain range at 1920 × 1080 with `horizon-ctl
gpu-passes on`, hover and run `horizon-ctl bench 4`. **World, pack terrain**
should take about a third of what it takes with **Experimental lava** on. The
game measures both ways for a moment after a start and every few minutes, so
repeat a reading that is far off. Its log says which way it took.

Turn **Experimental lava** on and off without leaving the world. Within a second
`coverage` under `[material]` in
`shaderpacks/native-skyreach/horizon-shaders.toml` should change to `"pack"` and
back to `"engine"`. A single falling stream should be round with the option on.

Turn **Cutout Leaves** off in the video settings and look at a jungle tree
against the sky. Its crown should be solid, with no sky in it and no black spots.

### Lamp rays in a thicket

Leaves get a third of the lamp rays of other blocks. On seed 20261228 with
Deepwild, ray tracing on and **Lamp shadows** on **High**, look from
`-207.5 -26.6 -229.9 -46 -4` at FOV 62 in the Fern Gardens. Freeze the ticks
and take two screenshots five seconds apart. The ferns should look the same in
both, without grain. Shadows of lamps on the moss below them should stay sharp.
At 1280 × 720 a walk through the garden should hold 60 FPS on an RTX 4070 SUPER.

### Mirrors in ice

With ray tracing on, ice only traces what it mirrors where that can be seen: on
a floor at a low angle, and on a wall when you look almost along it. On seed
318692349366415 with Deepwild, ray tracing on and the High preset, go to
`2075.5 -32 610.6 0 4` in the Glacier Crevasse. The ribs of the
skeleton should show in the ice floor. Walk along a wall of ice and watch for
the place where its mirror begins. No edge should show there. At 1920 × 1080,
with far terrain at 96 chunks, a flight along the skeleton should hold 60 FPS on
an RTX 4070 SUPER.

### Furniture, carpets and thin snow

Build a closed room of smooth quartz with a lantern under the ceiling. Lay a
carpet along the walls. Put a chest, a bed, a ladder, a flower pot, a lectern and
a wall sign against them, and look with and without ray tracing. The walls should
stay evenly lit right down to the carpet. No dark smear should follow the edge
of the furniture. Outside, place one to eight layers of snow along a white wall
at noon. The wall should stay bright above each of them, and no line should run
through the middle of a block of ice or snow that stands behind a thin layer.
At night, a lantern behind a row of cobblestone walls should still cast a full
shadow.

Put an enchanting table between the lectern and a stonecutter in the same room.
Its violet light should mix evenly with that of the lantern. No yellow patches
should show on the wall around its neighbours.

### Many lamps of different colours

Build three closed rooms of smooth stone side by side, each 11 blocks wide. In
one, scatter glow lichen over the back wall. In the next, hang a lantern, a soul
lantern and a redstone torch six blocks apart. In the third, place a sea
lantern, a torch and an enchanting table. Look at each room from the far wall.
The colours should run into one another. No straight line should cross the
walls, the floor and the ceiling where a block coordinate is a multiple of 8.

Look at a single glow lichen on a cave wall with ray tracing off. The light
should fade evenly from the lichen outward, without a dark frame around its
block. The same goes for glowcaps and chanterelles, and for the wall between
two of them.

## Cold nights, foliage and local precipitation

With seed 24, a clear sky, time 17900 and the HUD hidden, look straight
up from `-85 141 8` at yaw 41. If clouds hide the sky, keep the player
there and use `horizon-ctl camera pose -85 415 8 41 -90 --fov 70` above
the cloud deck. Capture a 1600 × 900 frame after the sky settles.
Repeat at yaw 179 and pitch -76. Stars should stay round while
turning past north. Follow the aurora through the zenith and look for
interruptions away from clouds. Check both images with
`python3 mods/skyreach/shaders/tools/check_stars.py top.png pole.png`.

Keep the same camera and compare Skyreach alone with Weatherfront enabled.
In the Overworld at clear midnight, cross from snowy plains into plains.
The aurora should fade in on the cold side only. Repeat at dawn and midday
and check the sky and its reflection in water. During rain, walk past a post
and watch individual near drops pass behind it. Step under a solid roof.
Look straight up during a blizzard, both standing and seated under a spruce
slab and then out in the open. Snow should never converge into radial rays.
At sea level, compare a tree, short grass and a double fern from 5 and 70
blocks away, with Waving off and on. Check the roots and the seam between
the halves of the fern while the wind moves its tips.
