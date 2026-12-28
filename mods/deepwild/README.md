# Deepwild

**Deep Freeze** adds branching tunnels, deep fissures and three natural
chambers to Ice Caves. Install Deepwild on the **host and all players**.
It works on its own. Explore new terrain to see the changes.

![A Frost Garden lit by crystal clusters](../../docs/deepwild.webp)

## Follow the ice

Wide passages curve through the glacier, split into smaller tunnels and
open into existing caves. Deeper down, the roof rises and the walls close
in. Look for crystals hanging from an icy ceiling or tap a dark vein to
listen for a passage behind it.

![A winding ice tunnel descending near a vein of gold](../../docs/deepwild-tunnels.webp)

- **Frost Garden** has a path between banks of ice ferns. Follow the
  steps beneath the arch to collect ferns, frost moss and frost flowers.
  Plant them on packed ice, blue ice, echo ice or calcite.
- **Glacier Heart** hides behind a two-block seal. Tap the echo ice,
  then dig through it and the packed ice behind it to reach a crystal
  formation above a stepped basin.
- **Ice Rift** has a narrow ridge of blue ice spanning a deep crack.
  If you slip, climb the ledges on the entrance side.

| Glacier Heart | Ice Rift |
| --- | --- |
| ![A pendant of luminous ice over a basin](../../docs/deepwild-heart.webp) | ![The narrow ice bridge and crystal-lined fissure](../../docs/deepwild-rift.webp) |

## Ice Crystal Lamp

Small clusters also grow on the ceilings of ordinary Ice Caves. Each lamp
emits light level 11. Break it for 2–4 vanilla ice crystals. Fortune improves
the yield up to four. Silk Touch gives the whole block. Four ice crystals
in a 2 × 2 square make one lamp.

![A lamp cluster with hanging vanilla crystals](../../docs/deepwild-lamp.webp)

## Listen through a wall

Use an empty main hand on an exposed face of echo ice. The block needs a
solid surface directly behind it. The sound plays at the ice and the player
also sees a short caption in English or Polish. Each player can tap once
every 30 ticks.

| Sound | Reading |
| --- | --- |
| Long echo | A pocket of air is nearby. |
| Water gurgles | A body of water is nearby. |
| Dull knock | Neither kind of pocket was large enough to hear. |

The check runs straight into the clicked face through a 3 × 3 area up to
eight blocks deep. The first complete 2 × 2 × 2 cube of air or water wins.
The reading gives no distance or ore information. A small gap, stream or lava
can still be present. The scan stops at an unloaded position without loading
chunks. There is no background scanning or redstone output.

Collect echo ice with a **Silk Touch pickaxe**. A single block works in a
different biome. Place it against a tunnel wall, or tap its top to check
below the floor.

## World generation

The mod appends two `minecraft:cave` carvers to `minecraft:ice_caves`.
The game handles branching, chunk boundaries, water and lava. The starting
biome selects the carvers, so a tunnel can continue into a neighbouring
biome. Existing vanilla caves, canyons and structures remain enabled.

| Carver | Starting Y | Chance per eligible origin | Shape |
| --- | --- | --- | --- |
| `deepwild:glacial_passages` | −35 to 22 | 14.5% | Broad, winding galleries with flatter floors |
| `deepwild:deep_fissures` | −46 to −13 | 5.5% | Narrow, tall splits in the lower layers |

Later, during vegetation placement, Deepwild checks for accessible ice
walls and dry cave mouths. A chunk can receive up to three veins of 6–14
echo ice blocks. These veins report existing caves or water. A vein can
give a dull knock.

The generator looks for a chamber entrance between Y −48 and 31. It
rotates and mirrors the layout into the ice behind that opening. Only
air, packed ice, blue ice, calcite, gravel and common base rock are eligible.
A planned chamber is skipped if it would replace ore, water, plants,
structures or blocks outside the current chunk or Ice Caves biome.
A chunk without a chamber can receive a cluster of 3–7 lamps.

### Ice clefts

If neither a chamber nor a lamp cluster was placed, a dry ice ledge
can lead to a short cleft. The floor drops in two steps. The walls
can open out above head height, up to four blocks across. Each cleft
is 8–14 blocks long and at most eight blocks high.

![Inside a short ice cleft with a stepped floor](../../docs/deepwild-cleft.webp)

The cut only removes packed or blue ice. It checks all six neighbours
of each block before carving. Only the entrance can meet open air.
The two original cave carvers, their order and the chamber layouts
are unchanged. Clefts use the existing placement seed and add no lights
or structures.

## Appearance

[Skyreach](../skyreach) is optional. Its ice shader keeps the dark pattern
of echo ice and the bright facets of ice crystal lamps visible under
reflections, cracks and snow. Bands of colour cross neighbouring blocks.
The veins fade into the surrounding ice and only the crystal cores glow.
Vanilla icicles and ice crystals share the colour of the ice at their
base. Long icicles gradually lighten all the way to the tip.

![Vanilla icicles hanging from the ice beside a patch of calcite](../../docs/deepwild-icicles.webp)

The lamp uses an original 16 × 16 texture. Echo ice and the plants use
artwork from [Arkazzae/merrychristmascraft](https://github.com/Arkazzae/merrychristmascraft).
Frost moss and flowers mix 38% of the vanilla ice crystal palette into
their shadows, midtones and highlights. Vanilla textures stay unchanged.

### Proposed plants

Ice Caves already have frost moss, ice ferns and frost flowers. The two
designs below are proposals. Neither plant generates in this build.

| Texture | Plant | Proposed location |
| --- | --- | --- |
| <img src="design/plants/frost_vine.png" width="64" alt="Hanging shoots with frosted leaves"> | **Frost Vine** (*Szronowe pnącze*) | Groups of two or three hanging from ice overhangs in wide passages. |
| <img src="design/plants/ice_sedge.png" width="64" alt="Narrow leaves with three pale seed heads"> | **Ice Sedge** (*Lodowa turzyca*) | Small clumps on ledges near frozen pools and along the edges of broad tunnels. |

Both designs use a 16 × 16 texture on two crossed planes, like the ice
fern. They would reflect nearby light without emitting any of their own.
The narrow [ice clefts](#ice-clefts) would stay clear of both plants.

## Build and test

Use Minecraft 26.4.1, Horizon `nightly-2026-12-25-0342a42`, the pinned
Horizon mod CLI, Rust 1.99.1 and Python 3. From the repository root run

```sh
tools/deepwild test
tools/deepwild pack
```

The build produces `dist/deepwild.hmod`. Copy it to `horizon-native-mods`
in the instance and rebuild native mods in the launcher.

For a reproducible check, create a fresh default world with seed
`318692349366415` and use spectator mode. The screenshots use Skyreach
at 2880 × 1800. Only the cleft interior uses Night Vision.

| Location | Coordinates | What to check |
| --- | --- | --- |
| Frost Garden | `1966.4 14.15 712` | Look west and slightly up for all five Deepwild blocks. |
| Tunnel | `1991.8 -18.95 654.9` | Look south toward the hanging crystals and gold. |
| Glacier Heart | `1864.5 -15 639.75` | Face north, switch to Creative and tap the dark block at `1864 -14 638`. |
| Ice Rift | `2008.5 -16 589.1` | Look north over the gap, then descend below the ice ridge. |
| Ceiling cluster | `2004 5 681` | An ice crystal lamp anchors the cluster. |
| Icicles | `1946.25 -7.08 563.6` | Look east and slightly up at the ice above the ravine. |
| Ice cleft | `2021.5 -14.88 639.75` | Look north towards the dry ledge at `2021 -15 636`. Follow the crack down two steps. |

For a controlled check, use `/give @s deepwild:echo_ice` and place it on
a thick stone wall. Leave one solid layer behind the ice. Compare a 2 × 2 × 2
air pocket, the same pocket filled with water and the wall filled with stone.
Tap again after each change.
