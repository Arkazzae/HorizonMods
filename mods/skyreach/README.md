# ![Skyreach](../../docs/banners/skyreach.png)

Skyreach runs on the client. It uses the world's weather, biome and altitude.
It leaves world generation, game rules and server saves alone.

![Skyreach at sunset on a forest shore](../../docs/skyreach.webp)

Select **Skyreach** in **Options → Video Settings → Shaders → Shader Packs**.

Vanilla icicles and ice crystals pick up the colour of the surrounding
ice at the base. The tips keep their pale facets. The shading follows
the length of each icicle, including those growing up from the floor.
Small ice crystals stay dark at the base in shadow. Only their lightest
tips have a glint of their own, including in ray-traced reflections.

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

In the [Crystal Caves](../deepwild#crystal-caves), a sun prism turns the noon
sun into a ring of rainbow light on the water and the ground, with small
rainbows on the walls. It needs clear weather and open sky above the prism.
Rock casts shadows in it. Only the nearest prism within 60 blocks lights up.
This works with and without ray tracing. The light of a lamp takes the colour
of the crystals it shines through.

In the [Hidden Oasis](../deepwild#hidden-oasis), light falls out of fulgurite,
warm by day and blue at night. Where it falls into water, the water throws
moving light onto the walls and the roof around it. Solid walls stop the
light, even without ray tracing. Ray tracing also gives the rock near the
shaft the colour of the hour.

Inside Ice Caves, the ice between lamps stays blue. The transition
follows the biome and the light from the sky. Crossing the boundary
keeps the same exposure and lamp strength. Glow lichen and small
glowing mushrooms light nearby blocks even when outside the view.
These effects work with and without ray tracing and leave the light
levels used by the game unchanged.

Sand and red sand darken near water and in exposed rain.

## Settings

- **Dynamic lights** in **Options → Video Settings → Quality → Lighting**
  lets a torch in either hand light nearby surfaces. Horizon also supplies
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
- **Shader Packs** controls the visual effects, including reflections, waves,
  cracked ice and drifting snow. The shader pack is optional. Horizon's
  explicit Ray Tracing setting selects the ray-traced variant on startup.
  The pack needs a GPU with independent blending. If Horizon refuses the
  pack, you can still use the LOD controls.
- **Snow fluff** in Lighting and water adjusts the soft shading and grain
  on snow, powder snow and the snowy parts of ice. **Snow sparkle** controls
  individual crystals. The native mod builds rounded banks along layer
  changes and full snow blocks, even when the shader pack is off.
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
- **Waves** controls the swell on seas and inland pools. The crests bend
  reflections and the view of the bottom. Shallows keep the colour of the
  bank and deeper basins absorb more light.
- With **Reflecting** or **Realistic**, water accelerates over the lip and
  breaks into foamy strands as it falls. If the lip is out of view, the
  shader checks up to 32 blocks above the visible water to find it.
  Taller drops send stronger waves across the pool.
  Turn on foam to see it ride the crests. Enable mist to see spray rise into
  the wind. Spray starts where a visible sheet meets a nearby pool. It
  fades out of view when the camera loses sight of the impact.
- **Lava** forms slow folds on a drop and a darker crust over pools.
  At the base of a fall, hot folds spread across the pool before a
  darker crust forms. Thin flows on stone taper into rounded tips.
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
22 and 36 blocks away. Shadows still follow the block mesh.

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
