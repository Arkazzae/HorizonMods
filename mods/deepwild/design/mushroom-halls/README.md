# Mushroom Halls

A calm hall of giant mushrooms under a dark forest. Nothing in it hunts. What you have to watch is where you step.

This page is about the design. The [Deepwild README](../../README.md#mushroom-halls) explains how to play with it.

These scripts draw the blocks, mobs and items and write them into the mod. `tools/deepwild` runs them before every build. Edit the scripts, not the files they write.

| Script | Draws |
| --- | --- |
| `palette.mjs` | The colours that everything here shares, from shadow to light |
| `fungi.mjs` | The small mushrooms and the blocks of the giant ones |
| `solid.mjs` | 3D models for the game's red and brown mushrooms, crimson and warped fungi, also in pots |
| `mold.mjs` | Three stages of mold on the ground, and the film on walls |
| `gifts.mjs` | Icons, roasted mushrooms, particles, the effect and the spores at the edge of the screen |
| `capling.mjs` | The Capling: model, seven skins with their hats, and clips |
| `pillbug.mjs` | The Pill Bug: model, two skins, clips and loot |
| `export.mjs` | Nothing. It writes the blocks and items with their models, loot and recipes, and the resource pack for the game's mushrooms. |

The three kitchen dishes belong to Food & Festivities, in `design/food/mushrooms.mjs`. The forager's outfit belongs to Wardrobe, in `design/forager.mjs`.

## The hall

`mod/src/halls/layout.rs` draws a hall from a seed, without the game.

- **Terraces.** Three ways lead between levels of mycelium and podzol. You can walk all of them.
- **Cliff.** Shelf mushrooms make stairs to a ledge under the ceiling.
- **Fairy ring.** Small mushrooms around an open place. The Caplings dance here.
- **Den.** The low, dark part under inkcaps. The first mold grows here.
- **Gallery.** A blind passage behind the den, full of mold, with a chamber at its end.
- **Hats.** Every giant shows gills from below, in blocks of their own. They run away from the stem, so each block knows whether its gills go east and west (`east_west`). The hats of the red and brown mushrooms are the game's blocks, with skin on the bottom instead of the pores.
- **Light.** The hall is dusky, with small pools of light. About a fifth of the floor is dark enough for mold to grow. Shaders with ray tracing take at most 24 lamps from each cube of 8 blocks. More lamps than that show as a line on the walls where two cubes meet. Small mushrooms that glow therefore keep three blocks between them. Below a giant glowcap only a few blocks are lamps, and a giant chanterelle glows in its bowl. The other blocks look the same but have `lit=false`.

## The game's mushrooms

A mod can't replace files of the game directly, but it can bring a resource pack. `export.mjs` writes one to `mod/assets/deepwild/resourcepacks/solid_mushrooms`, and `mod/src/halls/solid.rs` turns it on. It holds only block states, which point to models of the mod. It is always on and lies below the packs a player picks.

## Mold

Light decides everything. At level 2 or less mold ripens and creeps on over mycelium and podzol. From level 7 it withers, one stage at a time. In between it rests.

On the ground, every stage is a mat in four quarters. The block state knows what lies on each side: no mold, younger mold, or a wall and mold of the same age. A mat frays towards the first two, and a younger mat always lies below an older one, so mold thins out into the soil. For the same reason a new hall has older mold only in the middle of a patch.

The film on walls only withers. It comes in three pictures, each also mirrored, with gaps between the patches, so that a wall of it doesn't look like wallpaper.

## Mobs

The models use the tools in `shared/mobs/rig.mjs`. All Caplings share one body. A skin and one of seven hats make the kind. A new Capling takes the kind that is missing most around it, so a group has one of each.

## Rebuild and preview

Run these commands at the repository root with Node.js 24 or later. The first one draws everything again and checks textures, models, block states and clips.

```sh
node mods/deepwild/design/mushroom-halls/verify.mjs
GAME=/path/to/assets/minecraft node mods/deepwild/design/mushroom-halls/view/build.mjs
```

The last one writes `dist/mushroom-halls/preview.html`, a page that opens in any browser with WebGL 2. `GAME` is the folder with the textures of the game, which are not part of this repository. The hall in the preview is a mock-up of the layout, not the generator.
