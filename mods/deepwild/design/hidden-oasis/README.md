# Hidden Oasis

Caves deep under the desert that live by the sun above them. Glass made by lightning carries its light down, and everything around the pool follows it: some animals wake by day and some at night, and one flower opens only in the dark.

This page is about the design. The [Deepwild README](../../README.md#hidden-oasis) explains how to play with it.

These scripts draw the blocks, the animals and the items and write them into the mod. `tools/deepwild` runs them before every build. Edit the scripts, not the files they write.

| Script | Draws |
| --- | --- |
| `palette.mjs` | The colours, from shadow to light, and the light of every hour |
| `flora.mjs` | Fulgurite, wet sand, papyrus, prickly pears and the Queen of the Night |
| `gifts.mjs` | The pictures of the items |
| `sandgrouse.mjs`, `jerboa.mjs`, `antlion.mjs`, `lacewing.mjs` | The animals: model, two skins, clips and spawn egg |
| `film.mjs` | Clips that are drawn by a formula, for these four |
| `export.mjs` | Writes all blocks and items with their models, loot and recipes, and the loot of the caravan |

The date palms belong to Food & Festivities.

## The caves

`mod/src/oasis/layout.rs` draws them from a seed, without the game.

- **Two loops.** They meet in the oasis, so nobody has to walk back the way they came. Only the lost caravan is a dead end, and it pays.
- **Water shows the way.** Every floor falls towards it.
- **So does light.** From every spot of light the next one can be seen. On the surface, the ends of the same glass stand in the sand above the tunnels.
- **Canyon.** It is open to the sky for its upper half and winds around the hourglass.
- **Bands.** Sandstone and terracotta run through all rooms at the same height, like the bands of badlands. The rock near the surface follows the land.

`mod/src/oasis.rs` finds the place. It tries four drawings, each turned in eight ways, and takes the first one that fits the ground. Brood Warrens can start under any land, so `nests.rs` works out from the seed of the world where they are, and an oasis that would cut into one is not built.

## Fulgurite

`mod/src/oasis/light.rs` follows the glass from every tube that touches the open sky and gives all of it the light of the hour. There are seven steps, from midday to night, with one for storms and one for the flash of lightning. In rock and sand the glass is a block of its own, so there is no gap between a tube and the wall it goes into. Those blocks don't glow and don't change with the hour.

Below an open end stands a column of light, block by block, like bubbles over soul sand. Only a few blocks of it are lamps.

A broken line looks for its other end and grows back. An end with light looks for glass without it, and an end without light for glass that shines, so two dark ends never close the way.

## The animals

`mod/src/oasis/fauna.rs` keeps them few: each kind only settles at some distance from others of its kind, and they come back if they are gone. They depend on each other. The sandgrouse leads to the water, the jerboa plants what grows there, and the antlion, the only one that hunts, turns into the lacewing that ripens the fruit. Whoever sneaks is safe from the antlion and can come close to the others.

## With shaders

[Skyreach](../../../skyreach) gives the shafts of light the colour of the hour. Where one falls into water, the water throws moving light onto the walls and the roof. Fulgurite only costs time where there is some nearby.

## Rebuild and preview

Run these commands at the repository root with Node.js 24 or later.

```sh
node mods/deepwild/design/hidden-oasis/jerboa.mjs
node mods/deepwild/design/hidden-oasis/export.mjs
GAME=/path/to/assets/minecraft node mods/deepwild/design/hidden-oasis/view/build.mjs
```

The last one writes two pages to `dist/hidden-oasis/` that open in any browser with WebGL 2: `preview.html` with the oasis and `network.html` with the caves around it. `GAME` is the folder with the textures of the game, which are not part of this repository. Both are mock-ups of the layout, not the generator.
