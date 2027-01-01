# Undersky

*There is another world beneath your feet.*

Undersky adds a world type with 1,024 blocks of vertical space in the
Overworld. Install it on the host and all players. In **Create New World**,
open **World** and cycle **World Type** to **Undersky**. Horizon marks
custom world types as experimental. Use a new test world and keep the mod
enabled when reopening it.

The default world type, existing vanilla saves, the Nether and the End keep
their usual limits. Deepwild is optional.

## First terrain pass

| Block Y | Terrain |
| --- | --- |
| 320 to 511 | Open sky and extra building space |
| −64 to 319 | Vanilla terrain density and biome source, sea level at 63 |
| −512 to −65 | Rock down to the new bedrock floor |

The lower band reserves space for the underground landscape and seas.
This preview has no new biomes, trees, vehicles or taller mountains yet.
Vanilla features that measure distance from bedrock can appear at different
heights. Future terrain changes will need fresh chunks.

## Build and check

From the repository root, follow the [toolchain setup](../../README.md#build-from-source)
and run `tools/undersky pack` to produce `dist/undersky.hmod`. Run
`tools/undersky test` to build, validate and test without copying to dist.

The [preset](mod/data/undersky/worldgen/world_preset/undersky.json) gives
the normal Overworld its own [dimension type](mod/data/undersky/dimension_type/overworld.json)
and [noise settings](mod/data/undersky/worldgen/noise_settings/overworld.json).
Keep both ranges aligned to 16-block sections. The [density function](mod/data/undersky/worldgen/density_function/final_density.json)
selects the terrain by Y before carvers and decoration. Its lower branch
is where the underground terrain starts. The Overworld material rule
places bedrock relative to the bottom of the dimension.

For a smoke test, create an Undersky world and a default world with seed
`4261` and commands enabled. Near spawn at X −288, Z −544, check the floor
at Y −512 and Y −64 respectively. In Undersky, place a block at Y 511,
save and reopen the world, and verify it stayed there. Both Y 512 and
Y −513 should reject placement.
