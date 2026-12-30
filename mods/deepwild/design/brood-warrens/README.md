# Brood Warrens

A nest of bugs as deep as the Deep Dark. Living flesh has grown over the deepslate, and somewhere at the end the mother sleeps on her eggs.

This page is about the design. The [Deepwild README](../../README.md#brood-warrens) explains how to play with it.

## Colours

The blocks and the bugs share the colours in `palette.mjs`. These four carry the biome.

| Colour | What it is |
| --- | --- |
| Bruised violet | Flesh. It lies over the rock in patches, so the deepslate shows between them. |
| Bone | Chitin: ribs, plates and the shells of the bugs. |
| Pale pink | Thin skin: eggs and whatever else is soft. |
| Acid yellow | Whatever is dangerous or gives light. |

Flesh, eggs, glands and sinews swell in the same beat. The textures do it, so it works without shaders.

## Places

- **Crack.** The way in, from a deep cave of the world.
- **Chambers.** One with eggs, one with a lake of acid and a larder full of cocoons.
- **Gate.** The keeper fills it with its plate.
- **Hall.** The mother in the middle, with eggs on every ledge and acid falling from the walls.

`mod/src/warrens/layout.rs` draws the nest from a seed, without the game. `mod/src/warrens.rs` finds a place for it and keeps the wood of a mineshaft that it runs into.

## Bugs

Each has a file of its own here, built with `bug.mjs` and the tools in `shared/mobs/rig.mjs`. The mother is drawn 1.75 times as big as her model. `mobs.mjs` holds their health, speed, sounds and names.

| Bug | Clips |
| --- | --- |
| `larva.mjs` | `idle`, `walk`, `leap`, `hatch`, `die`. The tame larva shares the model and adds `chew` and `spit`. |
| `spitter.mjs` | `idle`, `walk`, `spit`, `dodge`, `die` |
| `burrower.mjs` | `lurk` with only the feelers above the ground, `burst`, `idle`, `walk`, `slash`, `dig`, `die` |
| `keeper.mjs` | `shut`, `peek`, `walk`, `ram`, `die` |
| `mother.mjs` | `sleep`, `wake`, `idle`, `walk`, `turn_left`, `turn_right`, `reap`, `slam`, `lay`, `die` |

## Rebuild and preview

Run these commands at the repository root with Node.js 24 or later.

```sh
node mods/deepwild/design/brood-warrens/verify.mjs
node mods/deepwild/design/brood-warrens/view/build.mjs
```

The first one writes the bugs, blocks and items into the mod and checks the art. The second one writes `dist/brood-warrens/preview.html`, a page that opens in any browser with WebGL 2. Add a file name, a width and a height to save a picture of it as well. That needs Google Chrome, or another Chromium browser set in `CHROME`.

The nest in the preview is a mock-up, not the generator.
