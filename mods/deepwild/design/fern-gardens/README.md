# Fern Gardens

These scripts draw the plants, mobs and items of the [Fern Gardens](../../README.md#fern-gardens) and write them into the mod. `tools/deepwild` runs them before every build. Edit the scripts, not the files they write.

| Script | Writes |
| --- | --- |
| `plants.mjs` | Textures, models, block definitions, icons and loot of the seven plants |
| `tree-fern.mjs` | The same for the tree fern, the fiddleheads and the rock fern |
| `trees.mjs` | The shapes of the willow and the azalea from `trees.json`, as Rust data for the generator |
| `harvest.mjs` | Ingredients, the campfire skewer with its recipes, and the spawn eggs of the snail and the snatcher, in the shape of `../egg.png` |
| `snail.mjs` | The Moss Snail: model, skins, clips and loot |
| `snatcher.mjs` | The Vine Snatcher, standing and hanging, with the jaws that close over the screen, clips and loot |
| `glow-bud.mjs` | The Glow Bud of all Lush Caves: model, skins, clips, loot and spawn egg |

The three kitchen dishes belong to Food & Festivities, in `design/food/ferns.mjs`.

Run this command at the repository root with Node.js 24 or later. It draws everything again and checks textures, models, block states and clips.

```sh
node mods/deepwild/design/fern-gardens/verify.mjs
```

## Mobs

![A Moss Snail with glowing mushrooms on its shell](../../../../docs/deepwild/fern-gardens/snail.webp)

The models use the tools in `shared/mobs/rig.mjs`. The snail has a skin for glowing, red and brown mushrooms. Its `crop` option takes the mushrooms off and leaves the stumps. The Vine Snatcher has three colours, and its standing and hanging forms share their clips.

## Plants

| Block | Look | Light |
| --- | --- | --- |
| `river_fern` | Two or three blocks tall, with fronds that bend outwards. The upper parts fall with the lowest one. | – |
| `glowcaps` | Three groups of mushrooms with bright gills, in the colours of the Moss Snail's caps. | 8 |
| `lamp_plant` | Round amber fruits on bent stalks above a rosette of leaves, in two shapes. | 10 |
| `glowing_vines` | A vine with heart-shaped leaves and turquoise bells. Hangs from ceilings and from the willow. | 8 |
| `willow_leaves`, `willow_fronds` | The crown of the willow and the strands under it. | – |
| `blooming_azalea_leaves` | Azalea leaves covered in clusters of flowers. | – |
| `tree_fern_log`, `tree_fern_leaves`, `tree_fern_fronds` | A tree of whole blocks: a trunk with the steps of old fronds, a low dome of leaves and the ends that hang from it. | – |
| `stripped_tree_fern_log` | Pale fibres with the scars of old fronds. | – |
| `fiddleheads` | Rolled-up fronds with brown scales, on soil and on top of tree ferns. | – |
| `rock_fern` | Fronds that grow out of a wall and hang over. | – |

`fiddleheads` has the property `turn` and `rock_fern` has `facing`, which points away from its wall. `river_fern` has the properties `part`, `shoots` and `turn`. Only the lowest part shows whether the shoots are `grown` or `cut`. The hanging plants use `part=body` and `part=tip`.

## The garden

`mod/src/garden/layout.rs` draws a garden from a seed: halls, river, brooks, waterfalls, trees and plants. The structure `deepwild:fern_gardens` places it, one piece per chunk. `mod/src/claims.rs` then sets the biome inside, and `garden::mend` paints over pale veins and clay that neighbouring chunks spilled into the walls. The tests draw 40 gardens and check that you can walk from hall to hall, all water belongs to one river and stays as it is drawn, and every plant has something to hold on to.

`mod/src/garden/tree_fern.rs` grows a tree fern from fiddleheads with bone meal, in the shape that the gardens use. Its lowest leaves touch the crown only at a corner, so they keep their own rule for falling.

Plants grow in zones: tall ferns along the water, glowcaps in the shade, rock ferns next to the falls and a grove of tree ferns. Gardens that were saved before the zones keep their old drawing. `Version` in `mod/src/place.rs` tells them apart, and a test compares the old drawings with the release before.

`view/build.mjs` writes a page that shows a garden before and after the zones. It needs the assets of the game in `GAME`.
