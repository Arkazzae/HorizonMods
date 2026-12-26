# Weatherfront

A client-side weather simulation for the Overworld. The game decides when it
rains or snows. Weatherfront reads the biome and altitude at the player for
fog and checks each exposed surface separately for snow.

## Settings

Open **Options → Mods → Weatherfront → Config**.

- **Local weather effects** controls the simulation, morning mist, snow
  squalls and dust in dry biomes. The moving grid has 64 × 64 columns, ten
  cells high. Each cell spans 64 blocks on every axis. Clients run their
  own simulation, so two players can see different clouds.
- **Dynamic snow cover** adds up to three visible layers including any
  existing snow. Watch the steps of stairs, fence rails, slabs, walls,
  gates and the ground around plants. A glass roof keeps the ground clear.
  Bright lights melt the snow faster. It also thaws after the storm.
- **Warmth and wetness** shows two bars beside the hotbar. The upper one
  tracks warmth and the blue one tracks wetness. Snow soaks you halfway.
  Wading takes about 15 seconds to soak you through, diving takes four.
  Wet clothes speed up cooling in cold biomes. Find shelter or stand by a
  lit campfire or furnace to dry out. The gauge resets when you leave the
  Overworld. It does not change health, movement or mining speed.

Local weather effects must be enabled for both modules. After joining a
world, you can also edit `config/weatherfront/client.toml` with the game closed.

```toml
weather = true
snow_cover = true
warmth = true
```

Snow cover follows the player in a five by
five chunk area and resets when you leave it. The extra snow is visual.
Walking, digging, placed snow and the world's own snowfall rules stay the same.

[Skyreach](../skyreach) is optional. Its shaders use Weatherfront's cloud
and precipitation map when available. Fog and snow cover work without it.

## Build and test

Use the [pinned Horizon mod CLI](../skyreach#build-on-linux) and Rust 1.99.1.
From the repository root, run

```sh
tools/weatherfront test
tools/weatherfront pack
```

The CLI checks the archive after reporting that native mixins need the
launcher. Put `dist/weatherfront.hmod` in the [test instance](../../README.md#install)
and use the launcher to compile it.

In a disposable snowy world, set random tick speed to zero. Place stairs,
a bottom slab, a fence and a lantern on a platform and cover part of it
with glass. Use `/weather thunder` for 25 seconds, then `/weather clear`.
Check that the exposed steps have separate layers and that no snow floats
when a block is removed. After a minute the platform should be clear.
Repeat with Skyreach enabled from the same position at the same time of day.
