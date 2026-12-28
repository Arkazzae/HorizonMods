# Food & Festivities

The native Horizon mod adds 26 foods and drinks, four kitchen stations,
wooden plates, crops and a date palm. Install it on the host and each
player's client. Open **Food & Festivities** in the creative
inventory or craft the equipment in survival. For worlds made with the
previous mod ID, read the [upgrade notes](../../README.md#upgrading-from-the-christmas-builds).

![A pot of borscht simmering beside the bread oven, kitchen table and griddle](../../docs/foodandfestivities.webp)

*Captured in Horizon with [Skyreach](../skyreach) and [Furniture & Decor](../furnitureanddecor).*

## Optional Angler ingredients

Baked fish always takes raw cod or salmon. With [Angler](../angler) the same oven slot also accepts wolffish, silver herring, vendace, burbot, Christmas carp, rainbow trout, ice pike, polar grayling and iced crucian. The oven takes one fish. Vanilla fish are used first. Hover over the ingredient to see available choices.

### Two meals with fish

* Bake **Fish Platter** with a fish, a baked potato, a carrot and a wooden plate. Angler also supplies Christmas carp, rainbow trout and iced crucian.
* Make **Fish Chowder** in the pot with a fish, a carrot, a milk bucket and a bowl. Angler also supplies burbot, wolffish and silver herring.

Both recipes accept raw cod or salmon. Cooking returns the bucket. Eating returns the plate or bowl.

## Cooking in the game

Use a station to open its recipes. Select a dish along the top row.
The grid shows what the station will take from your inventory. Red
slots indicate missing ingredients. **Prepare** makes one batch and
returns any empty containers. Leave room for the result in your bag.

- The kitchen table handles dumplings, spreads, sweets and other cold dishes.
- The bread oven bakes loaves, rolls, buns, gingerbread and fish.
- The griddle makes pancakes. Upgrade it with three copper ingots
  to cook in a pot. Keep a second griddle for pancakes.
- Each heated station gets eight batches per coal or charcoal. The
  remaining heat belongs to that block. The pot shows the last recipe
  cooked in it and starts with red borscht.

Plant pineapples and sunflower seeds on farmland. Use bone meal or
wait for growth. Leave a second block free above sunflowers. Craft the
harvested flower into four seeds. Plant a date palm sapling on sand
with room for an eight-block tree. Break a cluster for dates.

![Sunflowers in bloom above rows of ripe pineapples in the morning sun](../../docs/foodandfestivities-garden.webp)

| Break | Extra drop | Chance |
| --- | --- | --- |
| Jungle leaves | Pineapple | 1 in 24 |
| Sunflower base | Sunflower seeds | Always |
| Fern | Mint | 1 in 4 |
| Cactus | Barrel cactus | 1 in 4 |
| Dead bush | Date palm sapling | 1 in 12 |

Everlasting candy is available in creative. Recipes finish immediately.
The game uses standard eating and drinking motions with 3D items.
Install [Better Perspective](../betterperspective) for the free camera,
food animations and 3D vanilla food. Angler provides the held fish models.

## Adding food or a kitchen station

Use the `foodandfestivities:` namespace for new ingredients, meals and kitchen
blocks. Add foods to [the catalog](design/catalog.mjs), their English names
and nutrition to [the native generator](design/native.mjs) and preparation
steps to [the recipe list](design/recipes.mjs). The generator uses the
registered IDs to distinguish local ingredients from vanilla ingredients.

[The crafting module](design/crafting.mjs) lists `kitchenStations` and
`heatedStations`. The build uses these lists for block states, menu
registration, fuel use and smoke. Add the station's model and crafting
recipe alongside its entry. Rebuild [Better Perspective](../betterperspective)
when changing food animations.

## Build and test

Use Node.js 24+ and the [pinned Horizon tools](../../README.md#build-from-source).
Run these commands from the repository root.

```sh
tools/foodandfestivities pack
tools/foodandfestivities test
```

Both commands generate resources and Rust recipe data, test the designs,
check the package and run the native tests. The pack command writes
`dist/foodandfestivities.hmod`. Edit the sources in `design/` and `mod/src/`.
The build regenerates the resource directories and `mod/src/generated.rs`.

To compare food IDs and timings with a local Minecraft 26.4.1 registry, run
`HORIZON_ITEMS=/path/to/items.json node --test mods/foodandfestivities/design/vanilla.test.mjs`.

## Export models and recipes

Run `tools/foodandfestivities models` with Node.js to export the models
and textures to `dist/foodandfestivities-models/` and
`dist/foodandfestivities-vanilla/`. The recipe book is in
`dist/foodandfestivities-recipes.json`. Recipes use nine slots in row order.
A null slot is empty and an array lists alternatives. Shapeless recipes show
one possible arrangement. Gathering entries have no slots. The vanilla
examples show one common material or method where the game allows more.
