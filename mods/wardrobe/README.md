# ![Wardrobe](../../docs/banners/wardrobe.png)

Wear a feathered hat, a scarf or a whole winter outfit over your skin and
armor. Choose a hat, an outfit and something for your back. Most recipes use vanilla materials. Only
the exterminator's outfit, the larva costume and the rose and honey pieces of the
sloth outfit need [Deepwild](../deepwild).
Wardrobe runs on its own on the **host and all players**.

![A player in a Santa hat, scarf, sweater, trousers, boots, mittens and a bell belt](../../docs/wardrobe.webp)

## Fishing outfit

The seven pieces include an oilskin hat, harbour scarf, oilskin jacket, waders, deck boots, deck gloves and a tackle belt. The red and white float swings while walking. Hold a fishing rod in either hand to take the float off the belt. Put the rod away to return it. Vanilla rods and all eleven [Angler](../angler) rods work. The belt is cosmetic and never spends bait or changes catch chances.

![Fishing kit on a dock with the float attached to the belt](../../docs/wardrobe-fisher.webp)

[See the outfit with an Angler rod in hand](../../docs/wardrobe-fisher-rod.webp)

## Forager's outfit

A toadstool hat, a kerchief, a moss cardigan, patched trousers, wellies, fingerless gloves and a mushroom basket. In the Mushroom Halls of [Deepwild](../deepwild#mushroom-halls), Caplings take whoever wears the hat for one of their own. They don't hide and walk behind you in a row.

![The forager's outfit in a Mushroom Hall, with seven Caplings walking behind](../../docs/deepwild-halls.webp)

## Sloth outfit

A shaggy hood with a sleepy face, a fur collar, a coat with crystals on its back, trousers, clawed boots, clawed mittens and a baby sloth that clings to you. The hood, collar and coat start violet with the game's amethyst shards. Craft them again with a rose or honey shard from [Deepwild](../deepwild#crystal-caves) to change the colour, or with an amethyst shard to change it back.

Combine a collar and coat of the same colour with the trousers, boots and mittens. Wear the outfit and a sloth hood of any colour to make Crystal Sloths wave. The baby is an optional back accessory.

![A Crystal Sloth waves at a player in the violet sloth outfit by an underground lake](../../docs/wardrobe-sloth.webp)

## Exterminator's outfit

A net hangs from the brim of the straw hat. The rest of the outfit includes a
kerchief, a jacket and trousers with plates of chitin, rubber boots and gloves,
and a tank of acid. Bubbles rise in the tank and the nozzle swings as you walk.
The recipes use Brood Chitin Plates from the [Brood Warrens](../deepwild#brood-warrens)
of Deepwild or, for the tank, an Acid Gland. The outfit doesn't protect you from acid.

![An exterminator with a tank of acid on the back in front of the sleeping Brood Mother](../../docs/wardrobe-exterminator.webp)

## Larva costume

Wear a striped onesie in two parts, slippers, mitts, a collar with soft pincers,
a tail and a headband with twitching feelers. The recipes use feelers and fringe
from the Brood Warrens. The bugs aren't fooled by the costume.

![A player dressed as a larva among eggs, with the Brood Mother asleep behind](../../docs/wardrobe-larva.webp)

## Getting dressed

The three slots next to the player hold headwear, an outfit and a back
accessory. The shield slot stays below them. Armor keeps its own slots and
protection. Clothes add no armor points, movement bonuses or flight.

- Craft an outfit in any order with its scarf, top, trousers, boots and
  gloves. The eight career outfits also need their matching belt. For
  example, the fishing outfit combines the harbour scarf, oilskin jacket,
  waders, deck boots, deck gloves and tackle belt. The hat stays separate.
- Use an outfit in your hand to wear it. In Survival, the previous outfit
  comes back to your hand. A loose body piece can also occupy this slot.
  Drag or Shift-click items in the inventory to equip them.
- In Creative, use the player inventory tab. Click a slot with a garment
  from the Wardrobe tab or click with an empty cursor to take it off.
- On first login after upgrading, matching unmodified pieces combine into
  one outfit. Loose pieces that no longer fit return to the inventory.
  If it is full, free some space and rejoin to collect the rest.

![Headwear, a fishing outfit and a pack above the shield slot](../../docs/wardrobe-inventory.webp)

## Other mods

With [Trailbound](../trailbound), a backpack occupies the same slot as
wings, a tank, a tail or another accessory. In Survival, use the accessory
to swap it with a worn pack. Sneak and use the pack in the air to swap back.
The pack keeps its contents. A career outfit includes its belt, so you can
wear a pack with the fishing outfit.

With [Toys & Gadgets](../toysandgadgets), the same slot accepts a glider.
You can wear one backpack, accessory or glider at a time. Backpacks and
gliders drop on death unless `keepInventory` is enabled. Cosmetic accessories
stay equipped.

[Weatherfront](../weatherfront) reads only worn pieces. With its Wardrobe
integration, insulation reduces heat loss by up to 65% and clothing blocks
up to 60% of incoming rain and snow. Boots also slow soaking when wading.
Diving still soaks you in four seconds. Ornaments are always cosmetic.
Wardrobe has no temperature or wetness simulation of its own.

[Furniture & Decor](../furnitureanddecor) has a coat rack for every garment.
The `c:hats` and `c:clothes` item tags tell it which ones go on top.

## Build and test

Use Node.js 24 or later, Rust 1.99.1 and Horizon nightly-2026-12-28-a397cae for Minecraft 26.4.1.
With the Horizon mod CLI on PATH, run from the repository root:

```sh
tools/wardrobe test
tools/wardrobe pack
tools/weatherfront test
tools/weatherfront pack
```

The first two commands use Node.js and Python 3 to compile the catalog and geometry,
build and check the package and run the Rust tests. Pack copies the package
to `dist/wardrobe.hmod`. The two Weatherfront commands are optional.
Install the selected packages in `horizon-native-mods` and rebuild native
mods in the launcher.

For a quick check, equip iron boots, then use `/give @s wardrobe:fisher_hat`
and `/give @s wardrobe:fisher_outfit`. Put on both items and try
`/give @s wardrobe:end_wings`. Check that the armor remains in place and
that removing the outfit returns one item. Rejoin to check persistence.

## Art and recipes

Edit `design/fisher.mjs` or `design/forager.mjs` to change the fishing or the forager's outfit. Both use the tools in `design/outfit.mjs`. The outfits in `design/sloth.mjs`, `design/exterminator.mjs` and `design/larva.mjs` are drawn like mobs with `design/tailor.mjs`. The build refreshes their patterns, icons and separate fabric atlases.

Edit `design/garments.csv` for names and ingredients. The geometry in
`design/patterns.json` uses skin pixels with the feet at Y=0, front along
+Z and left arm on +X. Each box lists opposite corners, inflation, then
the atlas windows for front, back, sides, top and bottom as [x, y, w, h].
The atlas is `mod/assets/wardrobe/textures/entity/cloth.png`.
The original winter clothing comes from
[Arkazzae/merrychristmascraft](https://github.com/Arkazzae/merrychristmascraft)
under the same MIT license. No Christmas mod or custom crafting station is required.
