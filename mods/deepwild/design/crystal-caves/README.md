# Crystal Caves

A large, calm hall where the trees are crystal and hang from the roof. Nothing in it hunts. Once a day, at noon, the sun looks in.

This page is about the design. The [Deepwild README](../../README.md#crystal-caves) explains how to play with it.

These scripts draw the blocks, the sloth and the items and write them into the mod. `tools/deepwild` runs them before every build. Edit the scripts, not the files they write.

| Script | Draws |
| --- | --- |
| `palette.mjs` | The three colours, from shadow to light. Violet takes the shades of the game's amethyst. |
| `crystals.mjs` | Clear crystal, the logs, the saplings and the crystals that grow on others |
| `blocks.mjs` | The sun prism. It also writes all blocks and items with their models, loot and recipes, and the loot of the barrels. |
| `fur.mjs` | Fur, face and claws, for the sloth and for the clothes that look like it |
| `sloth.mjs` | The Crystal Sloth: model, three skins with their glow, clips, spawn egg and loot |
| `geode.mjs` | The Geode Cookie, whole and broken, for Food & Festivities |

The outfit belongs to Wardrobe, in `design/sloth.mjs`. The cookie belongs to Food & Festivities.

## The hall

`mod/src/crystal/layout.rs` draws a hall from a seed, without the game. `room.rs` draws the trees, also those that grow from a sapling.

- **Lake.** It fills the middle, and everything is mirrored in it. Nothing tall stands between the way in and the water.
- **Forest.** Violet trees hang in tiers like firs, honey trees spread flat like acacias, and rose trees part into clouds like cherries. The great rose tree hangs over the middle of the lake. Every hall has the same forest at first sight, but no two trees are the same.
- **Below the trees.** What drips from a tree grows on the floor below it, in the colour of the tree.
- **Shaft.** It opens over one cloud of the great tree, and the sun prism sits in that cloud. At noon the sun stands right above it. The crystals on the walls of the shaft give it away at night.
- **Three crystals on the shore.** They grew around diamond ore, a skeleton, and barrels with a block of gold.
- **Light.** The hall is dusky, and you can still see its walls. All crystals look lit, but only one in every six blocks each way is a lamp. The others have `lit=false`. Shaders with ray tracing take at most 24 lamps from each cube of 8 blocks and 1024 around the camera. With more lamps than that, lines show on the walls.

## Crystal

Light goes through it, and faces between two blocks of the same colour are not drawn, so a crown looks like one piece. The glints lie on the texture and don't repeat in rows. Drops hang in the same direction as the tree.

## The rainbow

[Skyreach](../../../skyreach) draws it. The mod finds the nearest sun prism with open sky above it, and the pack throws a picture from it onto whatever lies around: a ring below, a pale second ring, and small rainbows on the walls. A map with the distance to the first solid block in every direction gives the shadows. Logs right next to the prism don't count, or the great tree would hide the lake.

The light is there around noon and in clear weather, so it is something to wait for.

## The sloth

The model hangs from its claws, and its back with the crystals is at the bottom, where they look like the drops of a crown. The model uses the tools in `shared/mobs/rig.mjs`. If it falls, it lies on its back and climbs up again as soon as there is a tree right above it.

## Rebuild and preview

Run these commands at the repository root with Node.js 24 or later.

```sh
node mods/deepwild/design/crystal-caves/sloth.mjs
node mods/deepwild/design/crystal-caves/blocks.mjs
GAME=/path/to/assets/minecraft node mods/deepwild/design/crystal-caves/view/build.mjs
```

The last one writes `dist/crystal-caves/preview.html`, a page that opens in any browser with WebGL 2. `GAME` is the folder with the textures of the game, which are not part of this repository. The hall in the preview is a mock-up of the layout, not the generator.
