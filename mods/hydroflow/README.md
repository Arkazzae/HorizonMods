# ![Hydroflow](../../docs/banners/hydroflow.png)

Hydroflow gives the Overworld rivers that flow down to the sea, waves that
grow with the weather, and water that splashes, foams and roars. Install the
same build on the **host and every player**. A single install covers
singleplayer. [Skyreach](../skyreach) draws the waves, the surf and the
currents. Without it you still get the rivers, their current, splashes,
foam below waterfalls and the sound of falling water.

## Rivers

New worlds get rivers that start in the hills and end in the sea or in one
of the game's own rivers. They grow wider with the land that drains into
them, cut valleys into it and drop over waterfalls with a pool at the foot.
Distant terrain shows the same valleys before you get there, and villages
build bridges across.

The water in them moves. It carries boats, items and swimmers, faster in
rapids and slower along the banks. With Skyreach you see long wrinkles and
threads of foam travel with the current and part around a stone you place
in it. Dam a river and the falls below run dry.

Worlds that began without Hydroflow keep their land. Turn rivers off with
**Rivers in New Worlds** before you create a world that should have none.

## The sea

Waves follow the weather. On a calm day they barely rock a boat. Rain
raises them within a minute or so, and in a thunderstorm they grow several
blocks high. They come in groups, a few large ones and then a quieter spell.
Where a crest breaks it leaves white foam behind, which tears into a net and
fades. After a storm the sea takes longer to settle than it took to rise.

With [Weatherfront](../weatherfront) a downpour raises only the sea around
the players it falls on. A cyclone sends its swell ahead: the waves grow
before the rain begins, and they stay high in the calm eye while the sky
above is open.

Boats float on these waves, lean with their slope and cross the crests.
Swimmers and dropped items bob along, and the camera goes under when a wave
washes over it.
Everyone on a server sees the same wave at the same moment.

Bays, piers, shallows and the sea under ice stay calmer. Near a coast the
waves line up with the shore, slow down over shallow ground and break.
A calm sea leaves patches of foam here and there. In a storm a white band
follows the whole beach, throws up spray where it hits the land and crashes.

## Splashes

Whatever falls into water throws up a crown of it. A fast or heavy body
makes a tall one, and a moment later a thin jet shoots up in the middle.
Rings spread over the surface and ride the waves or drift off with a river.
Swimmers and boats leave a wake.

Waterfalls churn up foam and drops where they land, and high ones a cloud
of mist. Their sound grows with their width and height. With **Rounded
streams and waterfalls** in Skyreach's experimental options the shader draws
the foam of the falls itself, and Hydroflow only adds the drops.

## Settings

Open **Options → Mods → Hydroflow → Config** or close the game and edit
`config/hydroflow/client.toml` after the first launch.

```toml
sea_waves = true
splashes = true
water_sounds = true
rivers = true
```

- **Sea Waves** raises the sea. They need Skyreach. With another shader pack
  or none, the sea and your boat stay level.
- **Splashes and Foam** covers crowns, rings, wakes, spray and waterfalls.
- **Water Sounds** covers waterfalls and waves on the shore.
- **Rivers in New Worlds** counts when you create a world.

## Build and test

Use the [pinned Horizon mod CLI](../../README.md#build-from-source) and Rust
1.99.1. From the repository root, run

```sh
tools/hydroflow test
tools/hydroflow pack
```

The tests compare the waves and the surf with the copies in Skyreach's
shaders, so change both together. Put `dist/hydroflow.hmod` in the
[test instance](../../README.md#install) and compile the native mixins in
the launcher.

The scripts in `design/` draw the icon, particles and splashes and make the
sounds. Nothing in them is recorded or taken from another mod. Run
`textures.py` and `icon.py` with Pillow, `sounds.py` with NumPy and FFmpeg.

## Ideas and credits

The code, textures and sounds are our own. These mods showed what moving
water can add to the game. We wrote down how they behave and started from
scratch.

- [Streams Reflowing](https://modrinth.com/mod/streams-reflowing) and the older Streams by delvr: rivers that flow
- [Particular](https://modrinth.com/mod/particular): foam, mist and splashes
- [Flowcraft](https://www.curseforge.com/minecraft/mc-mods/flowcraft) and [Realistic Waves](https://www.curseforge.com/minecraft/mc-mods/realistic-waves): currents and surf
- [Physics Mod](https://www.curseforge.com/minecraft/mc-mods/physics-mod): a stormy ocean

The methods come from published work.

- M. K. Davis III, [Plate-Local River Generation](https://arxiv.org/abs/2610.00301), 2026, CC BY 4.0
- Barnes, Lehman and Mulla, *Priority-Flood*, 2014, for the way water drains
- Leopold and Maddock, 1953, for the width of a river
- Hasselmann and others, *JONSWAP*, 1973, for the heights of waves
- Monahan and O'Muircheartaigh, 1980, for the share of whitecaps
- Borgefors, 1986, and Zhao, 2005, for distances and travel times to the shore
