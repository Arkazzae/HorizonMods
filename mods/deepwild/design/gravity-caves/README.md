# Gravity Caves

A hall on the bedrock with a Ring of foreign rock that bends the way things fall. This page is about the design. The [Deepwild README](../../README.md#gravity-caves) explains how to play with it.

## Colours

The blocks and the mobs share the colours in `palette.mjs`. Colour belongs to what falls, and none of it glows strongly.

| Colour | What it is |
| --- | --- |
| Graphite | The rock of the hall, with a trace of blue. |
| Nearly black | The foreign rock of the Ring, the Ring Keeper and the Shardling: warm shadows, cool light. |
| Rust, silver, pale blue | Down, nowhere and up: dust, threads and the Ring Heart. |
| Pale blue | Loftite. |

## What draws what

| File | What it writes |
| --- | --- |
| `blocks.mjs` | The pictures of the blocks, by hand, into `dist/gravity-caves`. |
| `gifts.mjs` | Loftite, dust, threads and the icon of the effect. |
| `spider.mjs`, `tardigrade.mjs`, `shardling.mjs`, `heart.mjs` | The models and their clips. |
| `mobs.mjs` | Numbers, voices, names and eggs of the mobs. |
| `export.mjs` | Blocks, items, recipes, loot, sounds and names, into the mod. |

The clips of the Ring Keeper hold no movement, they only say what it does. `mod/src/gravity/legs.rs` lays every bone: each foot feels for rock with rays, and two joints bend so that the leg reaches it.

`mod/src/gravity/layout.rs` draws the hall from a seed, without the game.

## Preview

```sh
node mods/deepwild/design/gravity-caves/view/build.mjs
```

It writes a page into `dist/gravity-caves` that opens in any browser with WebGL 2. The hall in it is a mock-up, not the generator.
