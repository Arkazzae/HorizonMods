# ![Wardrobe](../../docs/banners/wardrobe.png)

Wear a feathered hat, a scarf or a whole winter outfit over your skin and
armor. Mix 125 pieces across seven slots. Recipes use vanilla materials. Only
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

Wear everything but the baby, in any colours, and the Crystal Sloths of Deepwild wave at you.

![A Crystal Sloth waves at a player in the violet sloth outfit by an underground lake](../../docs/wardrobe-sloth.webp)

## Exterminator's outfit

A net hangs from the brim of the straw hat. The rest of the outfit includes a
kerchief, a jacket and trousers with plates of chitin, rubber boots and gloves,
and a tank of acid. Bubbles rise in the tank and the nozzle swings as you walk.
The recipes use Chitin Plates from the [Brood Warrens](../deepwild#brood-warrens)
of Deepwild or, for the tank, an Acid Gland. The outfit doesn't protect you from acid.

![An exterminator with a tank of acid on the back in front of the sleeping Brood Mother](../../docs/wardrobe-exterminator.webp)

## Larva costume

Wear a striped onesie in two parts, slippers, mitts, a collar with soft pincers,
a tail and a headband with twitching feelers. The recipes use feelers and fringe
from the Brood Warrens. The bugs aren't fooled by the costume.

![A player dressed as a larva among eggs, with the Brood Mother asleep behind](../../docs/wardrobe-larva.webp)

## Getting dressed

- Use a garment in your hand to put it on. In Survival, the previous piece
  comes back to your hand.
- In the Survival inventory, drag an item to its slot or Shift-click it.
  In Creative, open the player inventory tab and click a slot with an item
  from the Wardrobe tab. Click with an empty cursor to take it off.
- The seven slots hold headwear, neckwear, tops, trousers, boots, gloves and
  an ornament. Each slot stores one item. Equipped clothes persist through
  death and rejoining a world.
- Armor stays equipped and keeps its usual protection. Clothing adds no
  armor points, movement bonuses or flight. A miner's lamp casts no light.

![Iron armor, seven clothes slots and the separate Trailbound pack slot](../../docs/wardrobe-inventory.webp)

## Other mods

[Trailbound](../trailbound) owns the backpack slot. With Trailbound loaded,
the top moves to the right of the crafting grid. A worn pack hides the Life
Ring, End Wings, Acid Tank or Larva Tail without removing the ornament.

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

For a quick check, craft mittens from two red wool and one leather. Put
on iron boots and try `/give @s wardrobe:gardener_boots` with
`/give @s wardrobe:polar_pants`. Changing either piece should leave the
other and the iron boots in place. Rejoin to check persistence.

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
