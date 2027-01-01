# Underground Ocean

A sea under the mountains and the flooded caves around it. This page is about the design. The [Deepwild README](../../README.md#underground-ocean) explains how to play with it.

## Colours

It is dark here. Light comes from living things and is pale and warm, never turquoise.

| Colour | What it is |
| --- | --- |
| Nearly black, olive | Silt, the Lanternfish and the Crevice Eel. |
| Slate blue | The Leviathan, pale where its gills open. |
| Pale pink, glass | The blind and the see-through fish, which never see a colour. |
| Cream | The buds, the air in the bells and the light of the Lanternfish. |
| Basalt and rust | The Black Smokers. |

## What draws what

| File | What it writes |
| --- | --- |
| `blocks.mjs` | The pictures of the blocks, plants and things, by hand. |
| `leviathan.mjs`, `lanternfish.mjs`, `catfish.mjs`, `eel.mjs`, `glass.mjs` | The models and their clips. The Blind Fish is in `catfish.mjs`. |
| `mobs.mjs` | Numbers, voices, names and eggs of the mobs. |
| `export.mjs` | Blocks, items, recipes, loot, sounds and names, into the mod. |

## How the sea is made

Everything follows from the seed of the world and a place, so that each chunk can be made by itself and in any order.

| File in `mod/src/ocean` | What it does |
| --- | --- |
| `climate.rs` | Reads the map of the game: where land is, and where it is high. |
| `chart.rs` | Finds the best place in every square of 1472 blocks, and draws the shore, the ground and the roof. |
| `guests.rs` | Works out where the game puts trial chambers and ancient cities. The ground rises over them, because nothing may stop them. |
| `net.rs` | Draws the caves with noise, floods what hangs together with the sea, and lets a current run from every spring to the sea. |
| `carve.rs` | Makes all of it in the first step of a chunk. |
| `grow.rs` | Lets plants, chimneys and dripstone in, in the last step of a chunk. |
| `stream.rs`, `pull.rs` | The currents, and how they push on both sides of the game. |
| `realm.rs`, `murk.rs` | The biomes, and how dark the water is. |
| `plants.rs`, `breath.rs` | What the plants do, the pressure and the air. |
| `lair.rs`, `whirl.rs` | Where the Leviathan sleeps, and the whirl it stirs up. |
| `fauna/` | The animals. `places.rs` says who lives where, and `swim.rs` how they move. |
