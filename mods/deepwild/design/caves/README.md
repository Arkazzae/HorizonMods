# Deepwild cave concepts

Four ideas for the caves beyond [Deep Freeze](../../README.md). The cutaways
use block models and textures from Minecraft 26.4.1, [Merry Christmas Craft](https://github.com/Arkazzae/merrychristmascraft)
and the new artwork in this folder. They show proposed layouts. None of these
features ships with Deepwild yet.

| Cave | Where to look | Candidate floor Y | Open height | Study radius |
| --- | --- | --- | --- | --- |
| [Crystal Grottoes](#crystal-grottoes) | Dry cave outside geodes | −44…−32 or −6…6 | ≥ 9 | 18–32 |
| [Fern Gardens](#fern-gardens) | Lush Caves | −6…6 or 32…44 | ≥ 12 | 14–28 |
| [Hot Springs](#hot-springs) | Bank of a Sulfur Caves pool | −44…−32, −6…6 or 32…44 | ≥ 8 | 10–18 |
| [Mushroom Halls](#mushroom-halls) | Deep, ordinary cave | −44…−32 | ≥ 14 | 24–40 |

These are starting values in blocks for testing. The radius describes the
area to explore around an opening. It does not prescribe a room shape.

## Crystal Grottoes

![A dry passage through shelves of aquamarine, amethyst and sapphire](../../../../docs/deepwild-caves/crystal-grottoes.webp)

Follow scattered amethyst along the cave wall. At the first fork, small
clusters give way to upright spires. Aquamarine and sapphire mark separate
ledges farther inside. Leave the middle of the passage open.

Use the large formations from **Crystal** as landmarks. Keep vanilla geodes,
budding amethyst and dripstone intact. The spires are decorative crystals
with no new ore progression.

| Three blocks high | View from above |
| --- | --- |
| ![Aquamarine, amethyst and sapphire spires beside smaller clusters](../../../../docs/deepwild-caves/spire-profile.webp) | ![Two crossed planes meet on a single vertical axis](../../../../docs/deepwild-caves/spire-plan.webp) |

Each spire needs a solid stone floor and three dry air blocks in a column.
Place all three segments together or skip the site. The [nine 16 × 16 sprites](spires)
use the crossed planes of `minecraft:block/pointed_dripstone`. Stack
`base`, `frustum` and `tip` on the same axis in one colour. Check the
silhouette from above and from the side for gaps between segments.

## Fern Gardens

![Tree ferns in a mossy chamber beside a waterfall, with plants glowing under the canopy](../../../../docs/deepwild-caves/fern-gardens.webp)

Follow a mossy branch of a Lush Cave from low ferns into a tall pocket.
Keep the waterfall visible between the trunks. Small glowcaps and lamp
plants light gaps under the canopy. Glowing vines hang from bare ceiling
patches farther in.

Borrow the tree ferns and undergrowth from **Overgrown**. Check the biome
at the planting site for `minecraft:lush_caves` and fit the whole trunk
and crown before placing the first block. Leave vanilla moss, clay banks,
water, azalea roots, vines and existing plants in place. Skip trees whose
crowns would cut through the roof or seal a side passage.

## Hot Springs

![Three steaming blue pools on white mineral shelves above a natural sulfur pool](../../../../docs/deepwild-caves/hot-springs.webp)

The lower pool keeps its geysers. On one side, a dry path winds between
shallow turquoise pools edged in calcite and travertine. Patches of yellow,
orange and green thermal mats break up the pale shelves. Leave gaps between
reeds, sulfur flowers, coral moss and the occasional lotus.

Adapt the terraces from **Hot Springs** to an existing underground pool in
`minecraft:sulfur_caves`. During vegetation placement, find a solid sulfur
bank next to source water.

1. Fit one to three basins on ledges **2 or 4 blocks above** the water.
   Keep a walkable rim clear of geyser outlets and sulfur spikes.
2. Check the support, floor and entire rim of each basin. Skip any basin
   with a leak, a blocked path or an overlap with the original pool.
3. Build the mineral shelves first. Fill the sealed basins with one layer
   of ordinary water sources. Steam is a visual effect. Leave the lower
   water, Potent Sulfur, rooted springs, magma and lava untouched.

## Mushroom Halls

![Brick, teal and plum umbrella mushrooms on pale stems with small glowcaps on the ground](../../../../docs/deepwild-caves/mushroom-halls.webp)

Small red mushrooms lead into a patch of brick-coloured umbrellas. Teal
and plum caps grow in their own groups deeper in the cave. A player walking
underneath sees cream gills lit by the little glowcaps among the moss.

Keep the umbrella shapes from **Inner Earth** on vanilla
`minecraft:mushroom_stem` blocks. Check the full stem and cap outline
before placing either part. Reject the whole mushroom if it would clip
the roof or close a tunnel. Keep small mushrooms under the canopy.

The [ten 16 × 16 tiles](caps) include three equally likely spot patterns
for each cap colour. Use the same tile on top and sides and
[`umbrella_gills`](caps/umbrella_gills.png) on the bottom. All large caps
are matte. Only the small ground fungi emit light.

## Transitions from vanilla

Read each strip from left to right. Start with existing decorations, mix
the two sets in small patches and save the strongest colours for the
interior. Match shadows, midtones and highlights on the new art. Keep
vanilla textures unchanged. The percentages are the settings used for
these colour studies.

| Crystal Grottoes | Fern Gardens |
| --- | --- |
| ![Amethyst clusters blend into blue spires along dark ledges](../../../../docs/deepwild-caves/crystal-grottoes-palette.webp) | ![Ferns and moss lead to larger leaves and yellow lamps](../../../../docs/deepwild-caves/fern-gardens-palette.webp) |
| Mix **32%** of the amethyst cluster palette into the amethyst spire and the smaller blue and turquoise clusters. | Mix **35%** of the local fern green into giant ferns and lamp plants. Sample the biome tint at the site. |
| **Hot Springs** | **Mushroom Halls** |
| ![Sulfur and cinnabar lead into thermal mats, calcite and water](../../../../docs/deepwild-caves/hot-springs-palette.webp) | ![Small red mushrooms give way to spotted brick caps](../../../../docs/deepwild-caves/mushroom-halls-palette.webp) |
| Mix **34%** of the sulfur spike palette into yellow and orange mats and sulfur flowers. | Mix **26%** of the red mushroom palette into the brick cap skin. Keep the spots, gills, teal and plum caps distinct. |

## Generation checks

- Follow existing bends, forks and side passages. Widening at a junction
  should feel like part of the tunnel. Keep routes through the cave open
  and leave chambers free of built structures.
- Check the actual underground biome at each site. Reserve ordinary caves
  for crystals and mushrooms. Exclude Ice Caves, Dripstone Caves, the Deep
  Dark and protected features. Where both ordinary cave designs fit, the
  prototype weights crystals and mushrooms 3 to 1.
- Test each formation at chunk borders. Plan its complete footprint before
  writing blocks. Skip it if the required area is unavailable or if it
  would replace ores, structures or existing fluid.
- Compare the same entrance, fork and interior with vanilla lighting and
  with [Skyreach](../../../skyreach). Check that shadows reach the bases
  of spires and plants and that the caps stay dark away from glowcaps.
