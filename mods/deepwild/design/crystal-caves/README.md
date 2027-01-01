# Crystal Caves

Burst geodes as big as halls, crossed by giant crystals. Each cave has one colour. One small geode in it has gone black, and there the world turns grey and something hangs from the roof.

This page is about the design. The [Deepwild README](../../README.md#crystal-caves) explains how to play with it.

These scripts draw the blocks, the sloth and the items and write them into the mod. `tools/deepwild` runs them before every build. Edit the scripts, not the files they write.

| Script | Draws |
| --- | --- |
| `palette.mjs` | The three colours, from shadow to light. Violet takes the shades of the game's amethyst. |
| `geodes/tiles.mjs` | The crystals of the geodes: pale, deep, milky and black, with their points and druses |
| `geodes/export.mjs` | Writes those blocks with their models, loot and names, and the loot of the scolopendra |
| `geodes/scolopendra.mjs` | The Crystal Scolopendra: head, ring and tail with their clips, and the spawn egg |
| `crystals.mjs` | Clear crystal, the logs, the saplings and the crystals that grow on others, for the trees that players plant |
| `blocks.mjs` | The sun prism. It also writes the blocks and items of the trees with their models, loot and recipes, and the loot of the barrels. |
| `fur.mjs` | Fur, face and claws, for the sloth and for the clothes that look like it |
| `sloth.mjs` | The Crystal Sloth: model, three skins with their glow, clips, spawn egg and loot |
| `geode.mjs` | The Geode Cookie, whole and broken, for Food & Festivities |

The outfit belongs to Wardrobe, in `design/sloth.mjs`. The cookie belongs to Food & Festivities.

## The cave

`mod/src/crystal/geodes.rs` draws a cave from a seed, without the game.

- **Geodes.** One large hollow of three bubbles that grew into each other, and smaller ones around it behind cracks. Each has a shell of basalt, calcite and crystal like the game's own geodes.
- **Giant crystals.** They grow straight out of the rock, milky at the root and deep in colour at the tip. The fallen ones are the way up: every cave is checked for a walk from the door to the upper geode.
- **One colour.** Violet, rose or honey, and never two in one cave.
- **Small crystals are flat.** Points and druses are crossed pictures, like the icicles of the Deep Freeze. Only what is thicker than a block is made of blocks.
- **The black geode.** Small, on the side, full of black crystals, with the bones of somebody who came before.
- **The stash.** Two barrels and a block of gold in the small geode below the roof.
- **Light.** Only one crystal in every six blocks each way is a lamp. The others have `lit=false`. Shaders with ray tracing take at most 1024 lamps around the camera, and a test counts them.

Halls from before the geodes keep their plan. `layout.rs` and `room.rs` still draw them, with their trees and their lake, so that chunks at their edges fit. `room.rs` also draws the trees that grow from a sapling.

## Black crystal

It takes the colours and leaves the light. `mod/src/grey.rs` spreads the grey from every black crystal through open air, for at most 12 blocks, and a post effect lowers the saturation by what reaches the eyes of the player. That works with and without shaders.

## The scolopendra

It should frighten by being slow. It is nearly blind, so the player decides what happens: whoever stands still while the antennae feel around is left alone.

- **Body.** Twelve blocks of rings follow the path of the head over the ceiling, around corners and down to the player. `scolopendra/body.rs` works it out from the path alone, so that every player sees the same.
- **Drawing.** Only the head is a mob. The body is an invisible item display that carries the path, and `scolopendra/draw.rs` draws the rings in its place. This build of Horizon never asks a mod to draw its own general entities.
- **Colours.** Dark chitin with pale legs. Only the small eyes shine a little.

## The sloth

The model hangs from its claws, and its back with the crystals is at the bottom, where they look like the small crystals on the roof. The model uses the tools in `shared/mobs/rig.mjs`. If it falls, it lies on its back and climbs up again as soon as there is a crystal right above it.

## Rebuild and preview

Run these commands at the repository root with Node.js 24 or later.

```sh
node mods/deepwild/design/crystal-caves/sloth.mjs
node mods/deepwild/design/crystal-caves/blocks.mjs
node mods/deepwild/design/crystal-caves/geodes/export.mjs
node mods/deepwild/design/crystal-caves/geodes/scolopendra.mjs
GAME=/path/to/assets/minecraft node mods/deepwild/design/crystal-caves/geodes/build.mjs
GAME=/path/to/assets/minecraft node mods/deepwild/design/crystal-caves/view/build.mjs
```

`geodes/build.mjs` writes `dist/krysztalowe-geody/preview.html`, a walk through an old hall and the caves of today, drawn by the generators of the mod. `view/build.mjs` writes `dist/crystal-caves/preview.html` with the trees, the sloth and its outfit. Both open in any browser with WebGL 2. `GAME` is the folder with the textures of the game, which are not part of this repository.
