# ![Food & Festivities](../../docs/banners/foodandfestivities.png)

The native Horizon mod adds 44 foods and drinks, four kitchen stations,
a pantry with six kinds of storage, a food journal, crops and a date palm.
Install it on the host and each player's client. Open **Food & Festivities**
in the creative inventory or craft the equipment in survival. Worlds made with the old
`christmasfestivities` mod ID do not migrate. Keep them on their original build.

![A pot of borscht simmering beside the bread oven, kitchen table and griddle](../../docs/foodandfestivities.webp)

*Captured in Horizon with [Skyreach](../skyreach) and [Furniture & Decor](../furnitureanddecor).*

## Food journal

Combine a book and an apple anywhere in the crafting grid to make a
**Food Journal**. Right-click with it in either hand to read it. Press
**Esc** to close it. Each copy shows the current reader's progress.
Hover over a dish or a recent meal to see its name,
nutrition and where to find or prepare it. A gold star marks foods you
haven't tried yet, including in the kitchen's recipe row.

- Use the upper arrows, **Tab**, **Up** or **Down** to browse the full
  collection, untried foods, kitchen recipes, drinks and soups, fish and
  four seasonal suggestions. All four seasons are available year-round.
- Use the bottom arrows, **Left**, **Right** or the mouse wheel to turn
  pages. Recent meals appear newest first, including repeats.
- Earn **one extra heart of maximum health** at each of 5, 10, 20, 35
  and 50 different foods. Discoveries and recent meals survive death and
  reconnecting. Earning a heart doesn't heal you or affect Lifeline's
  rescue health.

The host records each finished meal by item ID, including vanilla foods,
Angler fish and other mods' items with food and consumable components.
Sulfur Tea counts even without hunger points. Potions, milk and Everlasting
Candy do not count. Creative players can make discoveries too. The journal
keeps up to 512 discoveries with IDs up to 120 bytes, including entries
from mods that have since been removed. The collection counter shows
currently available foods. All recorded discoveries count towards hearts.

Appetite changes **saturation**. You still recover the full number of
hunger points. A food eaten once, twice or at least three times in the
last ten meals gives 90%, 75% or 60% of the usual saturation gain.
After five different meals in a row, eating something absent from the
last ten gives 105%. Other meals give 100%. The game caps saturation
at your current hunger level. Inventory tooltips show uncapped values.

Open **Options → Mods → Food & Festivities → Config** to toggle food
tooltips, kitchen stars or the extra heart animation on your client.
The host can edit `config/foodandfestivities/server.toml` after opening
the world once and restart the world or server. Both settings default
to `true`. Set `appetite = false` for standard saturation or
`rewards = false` to disable the health bonus. Both keep progress.

## Optional Angler ingredients

Baked fish always takes raw cod or salmon. With [Angler](../angler) the same oven slot also accepts wolffish, silver herring, vendace, burbot, Christmas carp, rainbow trout, ice pike, polar grayling and iced crucian. The oven takes one fish. Vanilla fish are used first. Hover over the ingredient to see available choices.

### Two meals with fish

* Bake **Fish Platter** with a fish, a baked potato, a carrot and a bowl. Angler also supplies Christmas carp, rainbow trout and iced crucian.
* Make **Fish Chowder** in the pot with a fish, a carrot, a milk bucket and a bowl. Angler also supplies burbot, wolffish and silver herring.

Both recipes accept raw cod or salmon. Cooking returns the bucket.

Recipes with a bowl use one per portion. You get the bowl back when you
finish eating. To reuse wooden plates from older saves, place a plate
by itself in the crafting grid to make one bowl.

## Polar kitchen

Station menus show these recipes when the [Deepwild](../deepwild)
ingredients are available. Raw cod or salmon can replace the matching
Angler fish in the chowder, pierogi and husky ration.

| Dish | Station | Ingredients | Effect |
| --- | --- | --- | --- |
| Glacier Chowder | Pot | Burbot, milk, carrot, spores, bowl | +35 warmth |
| Polar Pierogi | Table | 2 wheat, egg, ice pike, ice fern, bowl | 25% slower cooling for 5 min |
| Echo Blossom Tea | Pot | Stamen, honey bottle, water bottle | Echo Ice reaches 12 blocks for 2 min |
| Frost Bun | Oven | 2 wheat, sugar, mimosa seeds, sweet berries | Regeneration I for 8 s |
| Ice Pancakes | Griddle | Wheat, egg, milk, syrup, frost flower, bowl | Better grip on foot for 90 s |
| Polar Sorbet | Table | Pineapple, mint, syrup, winter petal, bowl | Fire resistance for 60 s |
| 2 Candied Ice Fans | Pot | Fan rim, honey bottle, sugar | Half fall damage for 45 s |
| 4 Resonant Candies | Table | Sugar, echo pollen | Night vision for 45 s |
| Fern Rolls | Table | 2 fern shoots, raw cod or salmon, wheat, bowl | Quiet steps for 2 min |
| Snatcher Juice | Pot | Snatcher fruit, sugar, water bottle | Vine Snatchers ignore you for 2 min |
| Stuffed Glowcap | Oven | 2 glowcaps, fern shoot, egg, bowl | Nearby mobs glow through walls for 10 s |
| Forager's Soup | Pot | Chanterelle, oyster mushroom, lion's mane, carrot, bowl | Mold spores do nothing to you for 3 min |
| Black Pasta | Pot | 2 inkcaps, 2 wheat, oyster mushroom, bowl | Ink in the face of whoever hits you, for 2 min |
| Eggs with Chanterelles | Griddle | 2 eggs, 2 chanterelles, bowl | Very filling |
| Crispy Larvae | Griddle | 2 raw larvae, wheat, bowl | You take on half as much scent for 2 min |
| 4 Sour Jellies | Table | Acid bucket, 2 sugar | Acid doesn't hurt you for 30 s |
| Burrower Broth | Pot | Burrower claw, carrot, water bottle, bowl | Haste I for 60 s |
| Brood Egg Omelette | Griddle | Brood eggs, milk, bowl | The most filling dish of all |
| 2 Geode Cookies | Oven | Wheat, honey bottle, sugar, a violet, a rose and a honey shard | Ores within 12 blocks shine through walls for 10 s |

Fern Rolls, Snatcher Juice and Stuffed Glowcap use ingredients from
Deepwild's [Fern Gardens](../deepwild#fern-gardens). The next three use the
mushrooms of its [Mushroom Halls](../deepwild#mushroom-halls), and the four
after them come from its [Brood Warrens](../deepwild#brood-warrens). Geode
Cookies need shards from its [Crystal Caves](../deepwild#crystal-caves).

Craft an Expedition Flask with an iron ingot above two copper ingots
and leather beside the upper copper ingot. Combine the empty flask and
an ice fan plate at the kitchen table for insulation. Hold the flask in
your main hand and four identical servings in the other, then use the
pot. Soups return their bowls when poured. Drink four times to empty
the flask. [Trailbound](../trailbound) accepts it in a cooking pack.

[Weatherfront](../weatherfront) adds warmth for Glacier Chowder, cocoa
(+25), borscht (+20), Fish Chowder (+30), fruit compote (+10) and Sulfur
Tea (+40). All six go in the flask. Forager's Soup (+25) doesn't. After five minutes, or ten with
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
slots indicate missing ingredients. Dishes you can make now are bright
and the others are faded. **Prepare** makes one batch and
returns any empty containers. Leave room for the result in your bag.

- The kitchen table handles dumplings, spreads, sweets and other cold dishes.
- The bread oven bakes loaves, rolls, buns, gingerbread and fish.
- The griddle makes pancakes. Upgrade it with three copper ingots
  to cook in a pot. Keep a second griddle for pancakes.
- Each heated station gets eight batches per coal or charcoal. The
  remaining heat belongs to that block. The pot shows the last recipe
  cooked in it and starts with red borscht.

### Cooking from the cupboards

A station also uses ingredients and fuel from kitchen storage up to eight
blocks away on each side and four above or below. Your bag goes first, then the
nearest cupboard. A small shelf marks ingredients that come from the furniture.
Hover over one to see how many are left there. Finished dishes and empty containers
go to your bag.

That covers the pantry below and the counters, drawers, shelves and wall cupboards
of [Furniture & Decor](../furnitureanddecor#fitting-out-a-kitchen). The stations
leave ordinary chests and barrels alone.

Another mod can add its storage with the `c:kitchen_storage` block tag. The block
needs a block entity and the standard `ITEMS` capability.

### Stocking the pantry

Six pieces keep up to 1,024 of each kind of food:

| Piece | Kinds | What it takes |
| --- | --- | --- |
| Ice box | 8 | Meat, fish, eggs, milk, cooked meals and drinks |
| Bread box | 4 | Bread and cakes |
| Storage jars | 3 | Wheat, honey, syrup and sweets |
| Spice rack | 8 | Sugar, cocoa beans, seeds and spices |
| Herb rack | 3 | Mint, small flowers, mushrooms, ferns and kelp |
| Vegetable crate | 6 | Vegetables and fruit |

Right-click with food in your hand to put the whole stack in. Right-click with
anything else to see what is inside. Click a place in the menu to take a stack
and right-click it to take half. Hold Shift to send a stack straight to your bag
or back. **Put everything in** stores all the food in your bag that belongs there.
Hoppers can fill and empty these pieces.

Doors, lids and drawers open with the menu. You can see what a piece keeps: jars
fill up, vegetables pile up in the crate and herbs hang from their hooks. They sway
when you walk through them. The ice box is two blocks tall.

A piece you break keeps its contents, like a shulker box. Its tooltip lists them.

### Growing ingredients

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
Enable [Handcrafted](../betterperspective#resource-packs) for 3D vanilla food.
For meal animations, install Better Perspective and enable Dynamics.
Angler provides the held fish models.

Right-click a table from [Furniture & Decor](../furnitureanddecor) with a dish to
set it down there in 3D. An empty hand takes it back.

## Adding food or a kitchen station

Use the `foodandfestivities:` namespace for new ingredients, meals and kitchen
blocks. Add foods to [the catalog](design/catalog.mjs), their English names
and nutrition to [the native generator](design/native.mjs) and preparation
steps to [the recipe list](design/recipes.mjs). The generator also sets the size
of each dish on a table and lists those with a base in the shared
`c:stands_upright` item tag. The others lie flat. The generator uses the
registered IDs to distinguish local ingredients from vanilla ingredients.

[The pantry list](design/pantry.mjs) says what each piece of storage takes. Give a
new food a place there, so that players can keep it. Other mods can add theirs to
the `foodandfestivities:kept_in/<piece>` item tags, such as `kept_in/spice_rack`.

[The crafting module](design/crafting.mjs) lists `kitchenStations` and
`heatedStations`. The build uses these lists for block states, menu
registration, fuel use and smoke. Add the station's model and crafting
recipe alongside its entry. Run `tools/resourcepacks pack` after changing
food models or animations to update the optional resource packs.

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
The build regenerates the resource directories, `mod/src/generated.rs` and
`mod/src/pantry_parts.rs`.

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
