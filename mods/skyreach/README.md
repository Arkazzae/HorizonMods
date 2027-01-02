# ![Skyreach](../../docs/banners/skyreach.png)

Skyreach runs on the client. It uses the world's weather, biome and altitude.
It leaves world generation, game rules and server saves alone.

![Skyreach at sunset on a forest shore](../../docs/skyreach.webp)

Select **Skyreach** in **Options → Video Settings → Shaders → Shader Packs**.

Underwater, warm colours fade first with depth and distance. Nearby ice
filters daylight through the snow and shows the fractures in the sheet
from below. The moving window onto the sky resumes at the edge of the ice.

Vanilla icicles and ice crystals pick up the colour of the surrounding
ice at the base. The tips keep their pale facets. The shading follows
the length of each icicle, including those growing up from the floor.
Small ice crystals stay dark at the base in shadow. Only their lightest
tips have a glint of their own, including in ray-traced reflections.

Stained glass colours the sunlight behind it. The patch on the floor has
the shape of the window, and the walls around it pick up a little of the
same colour. The tint is as pale as the game's own glass, so a room with
coloured windows still looks lit by the sun. Light through several
sheets of glass takes the colour of all of them, up to about 50 blocks
away. Dust in the air shows the beams in a church or a barn in the same
colours, also from the far end of the room.

With [Deepwild](../deepwild), echo ice has a material of its own. Veins lie
at three depths below its surface, and the edges fade into the ice next to
it on walls, floors and ceilings. Now and then rings of light spread
through it. **Less flashing** turns them off. The light in an ice crystal
lamp glows cool at level 11 and the ice around it stays dark. Nearby calcite
underground has frost along its edges. The five harvestable plants use the
foliage lighting with fixed roots so their parts stay together as they
open. Only their lit parts shine, such as the heart of a Winter Heart.

Stoves and ovens from [Food & Festivities](../foodandfestivities) and
fireplaces, string lights, trees and baubles from
[Furniture & Decor](../furnitureanddecor) cast light in their own colour.
So do the glowing Deepwild plants.

In the Hot Springs of [Deepwild](../deepwild) lime makes the water
turquoise even in ankle-deep pools. Water runs over the lips of the
terraces as a thin clear film, and the flakes and lilies ride the waves.
The river of the Fern Gardens glows turquoise too, and stays clear along
its banks.

In the Mushroom Halls of [Deepwild](../deepwild#mushroom-halls), ripe mold
glows faintly in the dark, so you can see where not to step. **Less
flashing** keeps the glow steady. Glowcaps cast a pale light that leaves the
colours of the hall alone, and chanterelles a warm gold. The halls are
darker than other caves, with a blue-green haze between the giants.

In the Brood Warrens the flesh is wet and the light beats. Every beat starts
at the mother and runs through the nest as a wave, so you can follow it back
to her. **Less flashing** turns it off. You can see the floor through the acid,
single bubbles rise in it, and glands light the chambers and cast shadows.

The rock of the [Gravity Caves](../deepwild#gravity-caves) is almost black. Clear
air and a cold, even light keep the Ring in sight from across the hall.

No daylight reaches the [Underground Ocean](../deepwild#underground-ocean) and its
flooded caves. The rock around you stays in sight, the water gets blacker the
deeper you dive, and it is clear enough to show far lights.

In the [Crystal Caves](../deepwild#crystal-caves), the light of a lamp takes
the colour of the crystals it shines through. This works with and without ray
tracing.

In the [Storm Caves](../deepwild#storm-caves), light falls out of fulgurite,
warm by day and blue at night. Where it falls into water, the water throws
moving light onto the walls and the roof around it. Solid walls stop the
light, even without ray tracing. Ray tracing also gives the rock near the
shaft the colour of the hour. Beams from a mirror or a Light Sender are
paler than the shaft and leave the cave dark.

A few places have air and light of their own. In the pale garden white mist
closes in behind the nearest trunks. Dust pales the horizon of the desert
and the badlands, the sky above it is deeper, and the nights are cold and
clear. In the Nether
the wastes are rusty, the crimson forest is red, soul sand valleys are cold
and wide, and ash hides the far end of basalt deltas. The air of the warped
forest is dark plum, so its turquoise plants stand out. Air shimmers over
lava and, around noon, over the sand in the distance. On many clear days
ice crystals in the air of snowy biomes put a halo around the sun, and at
night around the moon. The look eases in as you cross the edge of a biome,
and a sandstorm covers it. **Biome atmosphere** under **Picture** turns it
off.

Inside Ice Caves, the ice between lamps stays blue. The transition
follows the biome and the light from the sky. Crossing the boundary
keeps the same exposure and lamp strength. Glow lichen and small
glowing mushrooms light nearby blocks even when outside the view.
Their light fades smoothly across the joints in a stone wall.
These effects work with and without ray tracing and leave the light
levels used by the game unchanged.

Sand and red sand darken near water and in exposed rain.

## Settings

- **Dynamic lights** in **Options → Video Settings → Quality → Lighting**
  lets a torch in either hand light nearby surfaces. Skyreach turns this
  on for players without a saved choice. A saved Off stays off. Horizon also supplies
  dropped light sources and burning entities. Skyreach checks for walls
  and stained glass between each source and the surface. The outline of
  a placed [Trailbound](../trailbound) pack casts a partial shadow.
  Moving lights affect rendering only. They do not change where mobs can spawn.
- **Adaptive distant terrain** uses Horizon's LOD renderer. With the toggle on,
  a zero slider selects automatic range. A positive slider or a server limit
  caps it. The range grows immediately and shrinks after ten seconds.
  Changing dimensions resets the delay. The Nether, the End and worlds
  without an open daytime sky keep the clear-weather range of 96 chunks.
  Horizon still needs a source of distant terrain for the current world.
  Turn the toggle off to use Horizon's slider alone.
- By default, Horizon refines terrain by distance in every direction.
  At normal elevation with Full far detail the cells span one block out
  to roughly 256 blocks, two to 512 and four to 1024. The boundaries
  overlap to avoid switching levels repeatedly at the same spot.
  Zooming in with a spyglass can request finer tiles.
  In the local Overworld, the two finest levels check saved chunks and
  cached decoration before showing a preview. This adds disk reads on
  sampling workers. Unexplored terrain can still change as generation
  finishes.
- **Mods → Skyreach → Experimental → Terrain detail ahead** extends
  those distances along your route. It can visibly rebuild large areas
  as you start walking or change course. It requires Full far detail
  and zoom detail. The experiment defaults to off, including on profiles
  where an earlier build wrote `travel_detail = true`.
- With **Full** far detail and a render distance of 2–10 chunks, Skyreach
  draws the local Overworld's actual tree shapes, grass, flowers, snow
  layers, biome tints and corner light through the eleventh chunk ring.
  Grass, ferns and single flowers keep their full height for about 121
  blocks along each axis, then taper away near 156 blocks once the
  surrounding columns are lit.
  When you turn around, the renderer can reuse the previous two rows of
  meshes, or three while the distant terrain catches up. Trees continue
  casting distant shadows as they enter the normal render distance.
  In caves the same tiles include the walls, floors and ceilings down
  to the bottom of the world. Skyreach checks the stored skylight at
  the camera and around it, so a shaft can stay open to daylight.
  These tiles also keep the emitting blocks. A distant patch of glow
  lichen can light the rock green before it enters the near chunks.
  The shader estimates direction from up to eight sources per eight-block
  cell and uses the light level on each face to limit their reach.
  Deep meshes take extra memory and can take a moment to fill in after
  a teleport. They also contain the surface and can be reused on ascent.
  The integrated server loads and can generate a wider area while this
  view is active. This costs additional memory, generation and save work.
  Client render distance and simulation settings stay unchanged.
  Choose **Reduced** far detail to skip the extra work.
  Missing data, multiplayer and Reduced detail use Horizon's normal
  summaries. Farther away, those summaries can still omit small plants
  and approximate tree crowns. Ray tracing covers the near world only.
- Short grass, tall grass, ferns and small flowers taper into ground
  shading before the outer tiles change. The mod prepares the inner
  border ahead of time and keeps the previous mesh during relighting.
  Corner shading fades into contact shadows
  across the same range. The native mod supplies this distance to the
  shader and accounts for multiplayer view limits.
- The shader carries contact shadows beyond the near terrain and shades
  distant crowns, fields and rock faces in world space. **Shadow distance**
  defaults to 128 blocks. High uses 192 blocks with a 4096² shadow map.
  Beyond this map the native mod works out sun and moon shadows from the
  heights of resident Overworld tiles. Two 512×512 grids share 4 MiB of GPU
  memory. Cells of two blocks reach 512 blocks from the player, cells of
  eight reach 2,048. Distant towers and mountains cast their whole shadow,
  which softens toward its tip. These heights cannot resolve gaps under
  overhangs or between individual leaves.
- In clear daylight the same height grid anchors mist to hills and tree
  crowns as you fly. Missing cells and the standalone shader use a layer
  six blocks above sea level. The sun casts a warmer light than the open
  sky, with stronger scattering near the low sun. The distant horizon
  still fades into the sky. Storms retain their denser, local mist.
- **Shader Packs** controls the visual effects, including reflections, waves,
  cracked ice and drifting snow. The shader pack is optional. Horizon's
  explicit Ray Tracing setting selects the ray-traced variant on startup.
  The pack needs a GPU with independent blending. If Horizon refuses the
  pack, you can still use the LOD controls.
- Jungle and bamboo jungle use cooler skylight under leaves, warmer
  sunlit gaps and a deeper layer of humid air. Sparse jungle uses a
  lighter version. The effect eases across biome edges and fades with
  altitude, darkness and immersion.
- **Snow fluff** in Lighting and water adjusts the soft shading and grain
  on snow, powder snow and the snowy parts of ice. **Snow sparkle** controls
  individual crystals. Snow keeps its block and layer shapes by default.
- **Mods → Skyreach → Experimental → Smooth snow banks** enables
  rounded banks along layer changes and full snow blocks, even when the
  shader pack is off. Switching it rebuilds loaded sections. This can
  take a moment. The experimental slopes may show seams and gaps.
  Successive steps form a slope. Snow spreads onto the treads of nearby
  dry stairs and rounds the sides of stacks up to four blocks high.
  The pack fades the thin edge into terrain and lowers it onto flat paths
  and slabs. Collision, targeting and the actual layer count stay vanilla.
- Custom dimensions use their own fog, ambient light and sky type.
  An open Overworld sky supports clouds and the day cycle. End skies
  give diffuse light without solar shadows. A roofed world keeps its
  fog without sun, moon or clouds. Skyreach reads these settings even
  with adaptive terrain off. Without the native mod, the standalone
  pack can only infer a custom sky from skylight and ceiling flags.
- [Weatherfront](../weatherfront) adds the optional cloud simulation,
  ground snow and local fog. Without it, Skyreach reads the game’s weather.
  After the last distant shower fades, Skyreach skips the precipitation
  samples for the sky. Terrain still follows changes in fog density.
- [Hydroflow](../hydroflow) adds waves that grow with the weather and lift
  boats, surf that follows the coast and currents you can see in rivers.
  Without it the sea only ripples. The waves run on the clock of the game,
  so every player sees the same ones.
- **Clouds** in the sky settings controls the detail of the clouds,
  their reflections and moving shadows. Towers grow in clusters above
  ragged bases. Look toward a low sun for bright edges around the towers.
  **Medium** and **High** add smaller curls along those edges.
- Classic clouds are the default. They use a single map for the sky,
  reflections and lighting. **Experimental → Extra cloud formations**
  enables the **Cloud formation** selector. Turning the switch off keeps
  your selection for later and restores the classic clouds.
  In experimental **Auto** mode, stable air favours low
  sheets and bands. Rising air builds taller clouds. Weatherfront also
  supplies the vertical spread of cloud water and the wind inside each
  column. Without it the shader blends formations from the game weather
  and moving cloud banks. Pick a shape to keep it through weather changes.
  The choice affects the sky, shadows and reflections. Rain, snowfall
  and lightning still follow the weather.

  | Formation | What to look for |
  |---|---|
  | Stratus | A low, shallow sheet with soft openings |
  | Stratocumulus | Broken rolls lined up with the wind |
  | Cumulus | Separate rounded heaps with shaded bases |
  | Altocumulus | A higher field of small rippled cloudlets |
  | Lenticularis | Smooth lenses, sometimes stacked in two layers |
  | Cumulonimbus | Tall storm towers with spreading anvil tops |

- On clear nights, stars keep round profiles across the view, including
  directly overhead. In cold biomes, the aurora follows continuous folds
  in the sky and in water reflections.
- **Sky → Cloud lighting** controls how much light passing clouds
  block. At the default of 1, shadows follow the sun or
  moon. Thick banks overhead also soften the light from the rest of the
  sky and give snow and foliage a cooler tint in daylight. Look for
  sunlight returning to the water through a gap. At 0, the clouds and
  their reflections stay visible. The slider leaves lamps, lightning
  and the overall change of light during rain alone.
- **Rain and snow** under **Fog and mist** controls nearby precipitation.
  **High** draws three sizes of raindrops or two layers of tumbling
  snowflakes out to 14 blocks. During a blizzard a third layer of fine
  ice crystals blows across exposed ground. Larger flakes rock as they
  fall and look thinner when seen edge-on. Fine spray turns with a gust before the
  heavier drops. Each streak follows the drop’s motion relative to the
  camera. Close drops bend the view and catch light along their rims.
  Above the clouds the air is dry, except in a blizzard.
  Near the ground, some drops split on impact and kick up smaller beads.
  On water the ripple starts where the drop lands.
  **Medium** draws one layer within 7 blocks and skips the airborne
  splashes. **Vanilla** uses Horizon’s weather columns throughout and
  turns off the rain ripples. The mod also makes Horizon’s rain splash
  particles smaller and shorter lived, even with a different shader pack.
- Gusts sweep spray and snow along the ground. In a blizzard, bands of
  loose snow lift into the air and briefly hide the view. Watch the
  trees reappear between gusts. Raindrops disturb
  reflections on water and wet ground. Lightning lights the clouds and
  exposed terrain. With the mod and pack active, Skyreach draws the
  nearest visible Overworld strike one frame after Horizon reports it.
  It also draws strikes beyond Horizon’s entity range.
  Return strokes follow the same branches. Horizon handles thunder,
  simultaneous extra bolts and all strikes with the standalone pack.
  **Less flashing** replaces the Skyreach bolt with a soft glow and
  turns off extra flashes between clouds.
- **Lighting and water → Water quality** controls lakes, seas and streams.
  **Clear** reveals the bed, **Reflecting** adds reflections of the world
  and **Realistic** resolves finer ripples. By default, streams and
  waterfalls keep the shape of the game's mesh. Running water has the
  waves, reflections and depth of the still water next to it, and the
  game's animated texture only adds the bright streaks of the current.
  Where a river drops over an edge, its surface fades into the fall, and
  a fall ends in torn foam on the pool. A waterfall stays translucent
  even with a distant cliff behind it. Rock and sand behind it stay in
  place as the water passes over them. From 7 to 22 blocks away the steps
  under a cascade blur along the current, so from afar it reads as falling
  water and not as a staircase.
- **Waves** controls the swell on seas and inland pools. The crests bend
  reflections and the view of the bottom. Shallows keep the colour of the
  bank and deeper basins absorb more light. Sunlight gathers into moving
  lines on the bed. Set **Waves** to 0 in calm weather for a steady
  reflection and an undistorted view of the bottom.
- **Foam** adds flecks along the shore, on breaking waves and where
  falling water lands. With rounded streams enabled, it also shows
  bubbles in the falling sheet.

### Experimental water and lava

The shader pack's **Experimental** page has two independent switches.
Both start off in every preset. **Rounded streams and waterfalls** adds
curved edges and local currents to flowing water. The swell, reflections
and colour of open water stay the same with either setting.

- From **Clear** up, shallow water spreads over stone with a moving,
  rounded edge. A thin film darkens the bed. The shader follows changes
  in the water level across neighbouring blocks and keeps the water
  against solid banks. This detail fades between 22 and 30 blocks.
- With **Reflecting** or **Realistic**, a falling stream narrows as it
  accelerates. If the lip is out of view, the shader looks up to 32 blocks
  above the visible water to find it. Near the player a shallow-water
  simulation carries ripples and foam away from the impact, around rocks
  and down steps. It samples each exposed block at four points. Between
  18 and 23 blocks the current blends into the slope of the game surface.
- Down a flight of steps the current follows one sloping surface.
  Two sets of waves move through the falling water at different speeds.
  The same folds bend the image of the bed, catch sunlight and gather
  air. The sides curl over the rock, and foam gathers where the current
  slows at the foot.
  The curl and wet streaks on adjacent stone fade from 17 to 23 blocks.
  From 14 to 22 blocks away the mesh takes over from the scan of the
  riverbed and tells where the water runs. The slope and its folds carry
  on from there, so a cascade does not turn back into stairs. The steps
  under it blur into one tone.
- With **Reflecting** or **Realistic**, short cascades follow bends,
  forks and ledges in the riverbed. The shader fits one curved surface
  to the water around each rock. The current accelerates over the lip
  and spreads as it lands. This works on successive drops of up to
  five blocks each and fades from 15 to 20 blocks away into the slope
  described above. The game still determines which blocks fill with water.
- With **Foam**, bubbles travel with the current and dissipate downstream.
  Enable mist to see spray drift with the wind. It fades when the camera
  loses sight of the impact.
- **Experimental lava** replaces the game's animated lava texture with
  slow folds over drops and staircases.
  At the base of a fall the folds spread out and slow down. Dark
  plates drift on the pool, with molten rock visible in the cracks.
  On stone the outer edge settles into thin, rounded tongues.
  The close-up effect fades between 18 and 29 blocks. The edges can
  look narrower than the area where Minecraft applies lava damage.
  Enable **Wind in plants and water** to see the surface rise and settle.
  Minecraft still controls how fast fluids spread and how players interact with them.

The shader rounds isolated streams, the ends of thin sheets and the
exposed corners of thicker falls. Both faces of a thick corner follow
the same curve. The shader keeps the corner square where the block grid
detects a solid bank. Streams widen as they leave a ledge and reach the
pool. With **Moving with sunbeams**, high waterfalls also throw small
drops above the foam. The outline returns to the original mesh between
22 and 36 blocks away. Shadows and collisions still follow the block
mesh. The visible spray and curls can extend past its edges.
Minecraft controls which blocks fill and drain.

### Settings and speed

If the game runs slowly, start with these settings.

| Setting | Page | What it does |
|---|---|---|
| **Water mirror** | Lighting and water | Reflects what is outside the screen too. The game draws the world twice for it, so it starts off. |
| **Shadows**, **Shadow detail**, **Shadow distance** | Lighting and water | Shadows of the sun and the moon, their sharpness and their reach |
| **Clouds**, **Aurora** | Sky | **Off**, **Low**, **Medium** or **High** |
| **Mist** | Fog and mist | **Plain** drops the moving mist, the sunbeams and the glow around lamps. |
| **Water quality** | Lighting and water | **Simple** and **Clear** leave out reflections of the world. |
| **Soft shadows**, **Shade in corners** | Lighting and water | Softer edges of shadows, and soft shade where surfaces meet |
| **Temporal smoothing** | Picture | Smooths edges, water and shadows over several frames. Turned off, **Smooth edges** takes over at a lower cost. |

**Picture** also holds **Brightness**, **Colour**, **Bloom**, **Dark corners**
and **Waves under water**. **Fog density** is under **Fog and mist**.
**Less flashing** keeps lamps and plants from pulsing and softens lightning.

Three sets of values are in [presets](shaders/presets). Medium matches the
defaults. To use one, close the game and copy the file over
`shaderpacks/.horizon-options/skyreach.txt` in the game folder. This replaces
your own Skyreach settings, so keep a copy of them.

We measured all three on an RTX 4070 SUPER at 1920 × 1080, capped at 60 FPS.
Our test flights cross mountains, a lake and a castle, and pass through a fern
garden and an ice cave.

| | Graphics time per frame | Frame rate |
|---|---|---|
| Ray tracing off, far terrain at 256 chunks | Low 6 ms, Medium 6 to 8 ms, High 6 to 9 ms | 60 FPS all the way |
| Ray tracing on, far terrain at 96 chunks | Low 6 to 9 ms, Medium 8 to 15 ms, High 9 to 15 ms | 60 FPS, a few late frames while climbing high above the mountains |

A frame has to be ready within 16.7 ms to hold 60 FPS.

Ray tracing is a setting of the game, not of the pack. With it on, lamps
cast real shadows. It needs a card that supports it and a restart of the game.
The first start after an update of Skyreach then takes up to two minutes longer,
because the game has to prepare the shaders again. Later starts are quick.

With **Adaptive distant terrain** on, as it is by default, far terrain reaches
96 chunks. Anything beyond that slows ray tracing down: at 128 some frames came
late while climbing high, and at 256 the frame rate dropped. If you want to see
that far, set **Far Detail** to **Reduced** in the game's video settings.
Distant blocks get coarser, and all three presets held 60 FPS at 256 chunks.

With ray tracing on, Skyreach keeps 4 chunks around you for rays instead of
the game's 8, because 8 slow the game down a lot. Lamps look the same, but
things outside the picture show up in reflections only within about 60 blocks.
To choose the number yourself, give the game the variable `HORIZON_RT_CHUNKS`:

```sh
horizon-launcher instance launch <instance> --env "HORIZON_RT_CHUNKS=8"
```

## Build on Linux

Use the [pinned Horizon tools](../../README.md#build-from-source), Python 3.11+,
rsync and the shader checker.
The [manifest](mod/horizon-mod.toml) pins the game and mixin revisions.
Run these commands from the repository root.

```sh
cargo +1.99.1 install --locked --git https://github.com/horizon-rust/horizon --rev a397caeaceaf33013856fcc42e439022effa5edb horizon-shader-api --bin horizon-shader
tools/skyreach test
tools/skyreach pack
```

The CLI writes the archive before reporting that native mixins require the
launcher. The script checks the archive and copies it to `dist/skyreach.hmod`.
Follow the [installation steps](../../README.md#install) to play. If the checker
is outside your PATH, set `HORIZON_SHADER` to its executable path.

For development, `tools/skyreach native` compiles from source in the launcher's
selected instance with native code enabled. Use a separate test instance with
the pinned nightly installed. Set `HORIZON_LAUNCHER` if the launcher is outside
your PATH.

## Test scenes

See the [visual regression guide](TESTING.md) for scene layouts,
camera positions, capture commands and expected results.
