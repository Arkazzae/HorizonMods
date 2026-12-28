# Hot Springs

A warm cave under the snow, with a chimney that is open to the sky. Snow falls in from above and steam rises out.

This page is about the design. The [Deepwild README](../../README.md#hot-springs) explains how to play with it.

![Travertine terraces with pools of turquoise water, seen from the end of the tunnel](../../../../docs/deepwild/hot-springs/terraces.webp)

## Colour is heat

The rings of a pool, the plants and the Springback share the colours in `palette.mjs`. A player who learns them once can read the whole biome.

| Colour | Heat |
| --- | --- |
| Rust | Warm |
| Yellow and green | Hot |
| White and blue | Scalding |

## Places

- **Terraces.** Five levels of pools step down from the spring. The hottest one is at the top.
- **Chimney.** The shaft above the spring. It lets in daylight and snow, and the geyser throws players out through it.
- **Tunnel.** The way in on foot, from the surface to the lowest terrace.

`mod/src/springs/layout.rs` draws the cave from a seed, without the game. `mod/src/springs.rs` finds a place for it under snowy land.

## Springback

![Four Springbacks: looking around, lifting its feet off hot ground, basking in purple and curled up in the cold](../../../../docs/deepwild/hot-springs/springback.webp)

A lizard that carries a hot spring. Three basins of travertine step down its back, and a small vent steams on the highest one. Its hide runs from rust at the head to blue at the tail. In the game it belongs to Friends & Foes, under the ID `friendsandfoes:sulfur_salamander`, and `soak` is called `swim` there. The model comes from `springback.mjs`, built with the tools in `shared/mobs/rig.mjs`.

| Clip | Use |
| --- | --- |
| `idle`, `walk` | Looks around and tastes the air; walks. |
| `dance` | Lifts its feet in pairs on hot ground. |
| `bask`, `soak` | Lies on warm stone, floats in a pool. |
| `shake` | Shakes off the water. The game doesn't use it yet. |
| `scoop` | Holds still while a player fills a bottle from its back. |
| `curl` | Rolls up and shivers in the cold. |
| `attack`, `throw` | Bites, and spits boiling water from the vent. |

The skins are `default`, `dusk` with purple mats and `cold` with frozen basins. The `water` option empties the basins after a player takes the water.

## Blocks

Everything follows the way vanilla draws such things.

- **Films.** Like lily pads and petals: small flat shapes of solid pixels with a dark edge. They share their block with water, which also keeps it from freezing. Their template is a dead coral fan, because the game shifts hanging roots at random and neighbours would overlap.
- **Pointed travertine.** Has the parts, the template and the block tag of pointed dripstone.
- **Horsetails.** Stack like bamboo. The tall stalks have the same place in every block, and the models for the foot, the middle and the top are picked by what is above and below.

## Rebuild and preview

Run these commands at the repository root with Node.js 24 or later.

```sh
node mods/deepwild/design/hot-springs/verify.mjs
node mods/deepwild/design/hot-springs/view/build.mjs
```

The first one exports to `dist/hot-springs`, puts the Springback into Friends & Foes and checks the art. `tools/deepwild` runs `export.mjs`, which writes the blocks and items into the mod. The second one writes `dist/hot-springs/preview.html`, a page that opens in any browser with WebGL 2. Add a file name, a width and a height to save a picture of it as well. That needs Google Chrome, or another Chromium browser set in `CHROME`.

The preview draws its own stand-ins for stone and snow, and its cave is a mock-up of the layout, not the generator.
