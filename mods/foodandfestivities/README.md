# Food & Festivities

The native Horizon mod adds 34 foods and drinks, four kitchen stations,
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

## Polar kitchen

Station menus show these recipes when the [Deepwild](../deepwild)
ingredients are available. Raw cod or salmon can replace the matching
Angler fish in the chowder, pierogi and husky ration.

| Dish | Station | Ingredients | Effect |
| --- | --- | --- | --- |
| Glacier Chowder | Pot | Burbot, milk, carrot, spores, bowl | +35 warmth |
| Polar Pierogi | Table | 2 wheat, egg, ice pike, ice fern, wooden plate | 25% slower cooling for 5 min |
| Echo Blossom Tea | Pot | Stamen, honey bottle, water bottle | Echo Ice reaches 12 blocks for 2 min |
| Frost Bun | Oven | 2 wheat, sugar, mimosa seeds, sweet berries | Regeneration I for 8 s |
| Ice Pancakes | Griddle | Wheat, egg, milk, syrup, frost flower, wooden plate | Better grip on foot for 90 s |
| Polar Sorbet | Table | Pineapple, mint, syrup, winter petal, bowl | Fire resistance for 60 s |
| 2 Candied Ice Fans | Pot | Fan rim, honey bottle, sugar | Half fall damage for 45 s |
| 4 Resonant Candies | Table | Sugar, echo pollen | Night vision for 45 s |

Craft an Expedition Flask with an iron ingot above two copper ingots
and leather beside the upper copper ingot. Combine the empty flask and
an ice fan plate at the kitchen table for insulation. Hold the flask in
your main hand and four identical servings in the other, then use the
pot. Soups return their bowls when poured. Drink four times to empty
the flask. [Trailbound](../trailbound) accepts it in a cooking pack.

[Weatherfront](../weatherfront) adds warmth for Glacier Chowder, cocoa
(+25), borscht (+20), Fish Chowder (+30), fruit compote (+10) and Sulfur
Tea (+40). All six go in the flask. After five minutes, or ten with
insulation, each sip delivers half the warmth. Mint candy costs 5 warmth.
Plain pierogi slow cooling by 15% for three minutes. The most recent
pierogi meal sets the bonus. Cooking warms the area for 30 seconds,
or one minute after baking. Lit brick fireplaces and hearths also warm it.

For [Snowbound](../snowbound), combine a fish, wheat and mimosa seeds
at the kitchen table for four husky rations. Each heals an injured pet
by five hearts. For [Friends & Foes](../friendsandfoes), mix raw burbot
and an ice fern for two seal or penguin treats. Ptarmigans also eat
mimosa seeds.

## Cooking in the game

Use a station to open its recipes. Select a dish from the top rows.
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
