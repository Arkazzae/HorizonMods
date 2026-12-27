# Minecraft Christmas Food & Festivities

The native Horizon mod adds 26 foods and drinks, four kitchen stations,
wooden plates, crops and a date palm. Install it on the host and each
player's client. Open **Christmas Food & Festivities** in the creative
inventory or craft the equipment in survival.

![A pot of borscht simmering beside the bread oven, kitchen table and griddle](../../docs/christmasfestivities.webp)

*Captured in Horizon with [Skyreach](../skyreach) and [Furniture & Decor](../christmasdecor).*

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

![Sunflowers in bloom above rows of ripe pineapples in the morning sun](../../docs/christmasfestivities-garden.webp)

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
food animations and 3D vanilla food. Angler provides the held fish models. The stirring animation is exclusive to the preview.

## Build and test

Use Node.js 24 or newer, Rust 1.99.1 and Horizon's cargo-horizon-mod
for Minecraft 26.4.1 on nightly-2026-12-25-0342a42. From the repository
root, run

```sh
tools/christmasfestivities test
tools/christmasfestivities pack
```

Both commands generate the resources and Rust recipe data from the
design files, check the package and run the native tests. The second
also writes `dist/christmasfestivities.hmod`. Edit the source in
`design/` and `mod/src/`. The resource folders and `generated.rs`
are regenerated on each build.

## Offline preview

Compare the basic motion with [Better Perspective](../betterperspective)
in a single offline HTML file. The two menus cover 70 distinct items.
Apple and bread appear in both menus.

- Snacks take three bites. The gingerbread man changes expression before
  the first bite. The foot kicks and the bun drips jam. Gummies and berries
  follow a short arc from the palm.
- Drinks use the potion rhythm. The enhanced view uses mugs with falling
  liquid levels and a syrup bottle with a removable cork.
- The player holds a wooden plate in one hand and takes three bites
  with the other. Both soups use a two-handed grip. The bowl pivots
  against the mouth as the liquid level drops.
- In **Pozostałe**, the apple turns between bites, bread breaks off at
  the end of the loaf and dates disappear one at a time. The basic view uses flat item sprites. Add
  `#apple` or `#bread` to the file URL to open that comparison directly.

The browser uses the original part dimensions, material swatches and
first-person motion curves. Third-person poses, liquid motion and particles
are adaptations for the preview. Opening the preview leaves the game unchanged.

## Vanilla

Open **Vanilla** or append `#vanilla` to the URL. Individual IDs such as
`#cooked_beef`, `#mushroom_stew` and `#cake` open the corresponding model.
Each selection includes a short source or crafting hint.

- The 26.4.1 registry contains 40 items with both food and consumable
  components. All are represented, including spoiled foods and honey.
  The four soups use the preview's two-handed drinking animation.
- Milk, drinkable potions and ominous bottles have their own entries.
  A single potion model represents the shared drinking motion.
- Cake stays on a counter and disappears in seven portions. Its playback
  interval is a preview choice. Fish buckets do not have a consume action.

The build exports static JSON models, bite stages, empty containers and
16 × 16 PNG textures to `dist/christmasfestivities-vanilla/`. The namespace
is `christmasfestivities`. This is source art for editing. Pose curves,
moving liquid, steam and glow are implemented in the browser.

## Kitchen

Open **Kuchnia** or append `#kitchen`, `#oven`, `#stove` or `#palm` to
the URL to start at a particular station. Drag the model or use the
arrow keys to rotate it. Right-click, press Enter with the model focused,
or use the action button to preview a recipe. The button below the recipe
opens the matching eating or drinking animation.

Choose **Składniki i przepis** on the food page to open the corresponding
recipe. Expand an ingredient to see its source or jump to its own recipe.
The kitchen has 20 recipes, including bread, syrup and pancakes.
The preview uses raw cod or salmon for all three fish dishes. The game also accepts the optional Angler ingredients listed above.

The desert palm has six upright logs, cutout leaves and four harvestable
clusters. Sweet berries can replace dates in the compote. Apples and dates have gathering instructions instead of recipes.

The build also writes Minecraft block model JSON and 16 × 16 PNG tiles
under `dist/christmasfestivities-models/assets/christmasfestivities/`.
The viewer uses the exported block cuboids and their UVs. The knife,
tray, stirring spoon, food and cooking effects animate in the HTML.

## Crops and candy

Open **Kuchnia → Uprawy** or use `#garden`, `#sunflower` and `#cactus`.
Right-click to preview growth and harvest. Pineapples and sunflowers
advance through four distinct stages on tilled soil. A mature pineapple yields two
fruits. One giant sunflower makes four edible seeds. A barrel cactus and
a glass bottle make cactus juice. These two conversions use the crafting
table. The crop preview and crafting inventory run independently.

Open **Cukierki** or use `#candies` to see the wrappers open. The four
decorative drops from MerryChristmasCraft have edible variants here.
Combine sugar with milk, mint, sweet berries or syrup at the kitchen
table for four pieces. Use `#everlasting_candy` for the rare candy
from the factory. It returns after a bite. The preview loops freely
without enforcing the original cooldown or potion effects.

The models directory includes the plant blocks, eight new food icons
and 16 item model states. The crop models use crossed 16 × 16 cutouts.
The sunflower head has a separate tilted face and a green back.
The two mature sunflower blocks stack vertically. Each pineapple
stage occupies one block. The stage order is in `design/crops.mjs`.

## Recipe book

Open **Receptury**, append `#crafting` to the URL or open the active
station from **Kuchnia**. The book has 63 playable recipes across
**Kuchnia**, **Sprzęt** and **Vanilla**. **Zbiory** covers 28 sources. Search by Polish
name, ingredient or output ID. Both ways to make bread are included.

- Click a filled slot to remove an ingredient. Click a suggested slot or
  an ingredient in the inventory to add it. **Ułóż** fills the gaps.
  **Zamień** switches between alternatives such as cod and salmon.
- Follow an underlined ingredient or **Jak zrobić?** to see a component
  or station recipe. **Wróć** returns to the previous recipe.
- Click the output to craft. The bottom row tracks recent results and
  returned containers. When switching recipes unused inputs go back
  into stock. **Odnów zapasy** resets the demo inventory.
- The demo starts with eight units of each input and shares one fuel
  reserve between heated stations. A coal powers eight batches. Stocks
  last until reload. Eating animations run separately from crafting.

The build exports the preview data to `dist/christmasfestivities-recipes.json`.
Each recipe has nine row-major slots. A null slot is empty and an array
lists alternatives. Shapeless recipes show one possible arrangement.
Gathering and future entries have no slots. The vanilla examples show
one common material or method where the game allows more.

The browser inventory is shared across recipes and has no stack limits.
In the game the server checks inventory space and handles plant growth.

## Build the preview

Use Node.js 24 or newer. From the repository root, run

```sh
node mods/christmasdecor/design/build.mjs
cd mods/christmasfestivities
npm ci
npm test
npm run build
```

For a live comparison of vanilla IDs and use times against the local game,
run `HORIZON_ITEMS=/path/to/26.4.1/items.json npm test` in the same folder.

Open `dist/christmasfestivities.html` at the repository root in a browser
with WebGL 2. The single file embeds Three.js, the food textures, the
furniture preview's original player skin and the Christmas cabin models.
It works offline. The room and skin are only used in the preview.

Choose an item, then switch between first and third person. Both views
share playback, speed and the timeline. Scrubbing pauses playback.
Drag the right-hand view in third person to orbit, scroll to zoom, or
focus the canvas and use the arrow keys. The left view stays fixed.
