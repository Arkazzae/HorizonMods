# Fern Gardens

| In the game | In the design tools |
| --- | --- |
| [Friends & Foes](../../../friendsandfoes) keeps the existing Vine Snatcher entity, egg, ground and hanging forms, and all three skin IDs. | The separate Deepwild scene shows the cave, its trees and river ferns. The Moss Snail, ingredients and dishes are art studies. |

## Vine Snatcher

| Resting on moss | Pulling a survival player towards the jaws |
| --- | --- |
| ![Four separate tendrils reaching into adjacent blocks](../../../../docs/deepwild/fern-gardens/vines.webp) | ![Tendrils around the player's head](../../../../docs/deepwild/fern-gardens/grip.webp) |

The two outer tendrils hang over the neighbouring blocks. Two shorter ones reach forwards. Flat leaves break up the stem and the edges of each vine. The spread is visual and places no blocks.

Summon `friendsandfoes:vine_snatcher` on moss, wait for the ground form to grow, then approach in Survival on Normal difficulty. The plant locks onto the player's eyes within a horizontal radius of two blocks and checks visibility again during the attack. At 0.75 seconds a shield can block contact. The first bite lands at 1.5 seconds and the second at 2.1 seconds if the head is still near the jaws. Use shears on the plant to interrupt the attack and harvest two vines.

A ground-form test in Horizon 26.4.1 left the player at full health at 2.02 blocks. At exactly two blocks the two bites reduced health from 20 to 14. Cutting before the first bite preserved all 20 points. The hanging form shares the rig and has separate vertical reach checks.

## Rebuild the models

Run these commands at the repository root with Node.js 24 or later.

```sh
node mods/deepwild/design/fern-gardens/verify.mjs
tools/friendsandfoes pack
tools/friendsandfoes test
```

The first command exports to `dist/fern-gardens` and checks the art against the two live snatcher models. After editing the rig, pass `--sync-snatcher` to that command to update the tracked Friends & Foes meshes, textures and animations. Existing worlds keep a single entity ID.

The Moss Snail has three shell crops and a removable mushroom. The proposed Deepwild items are a harvested glowcap, fern shoot, snatcher fruit and campfire skewer. The Food & Festivities studies include fern rolls, snatcher juice and a stuffed cap. The dishes have 16 × 16 inventory sprites and separate held models. These exports do not register the snail, items or recipes.

## Isolated biome scene

![A river under the canopy in a Fern Gardens test chamber](../../../../docs/deepwild/fern-gardens/chamber.webp)

The photo world uses the `deepwild:fern_gardens` biome with a river, waterfalls, branching passages, a firefly willow, a cliff azalea and two- and three-block ferns. The screenshot uses an experimental Skyreach lighting profile. The normal Deepwild build leaves the scene disabled.

**Use a new, disposable world only.** The feature writes a fixed layout in 35 chunks around X −128, Y 10, Z 400 on Overworld seed `318692349366415`. It can overwrite terrain, ores and structures. Other seeds have no chamber layout yet.

Set `MC` to the local Minecraft 26.4.1 `data/minecraft` directory and `MCC` to MerryChristmasCraft's `assets/merrychristmascraft` directory. The generator reads the vanilla lush cave settings, the existing lamp and vine resources, and the original willow leaf pattern locally.

```sh
tools/deepwild pack
node mods/deepwild/design/fern-gardens/scene/build.cjs
cd dist/fern-gardens/scene/deepwild
cargo +1.99.1 horizon-mod build
cargo +1.99.1 horizon-mod check target/horizon-mod/deepwild.hmod
```

Install that test package in a separate profile in place of the usual Deepwild package. Wrap the new world's original Overworld biome source in the following object, substituting its original source object for `BASE` before generating chunks.

```json
{ "type": "deepwild:garden_belt", "base": "BASE", "config": {} }
```

The optional `dist/fern-gardens/scene/DeepwildFungi` resource pack provides 3D models for the red and brown mushrooms and the crimson and warped fungi, including their potted forms. It can be enabled independently.
