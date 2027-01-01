# ![Friends & Foes](../../docs/banners/friendsandfoes.png)

Find penguins on sea ice and dive with narwhals. This standalone mod adds 19 creatures across the three vanilla dimensions on Minecraft 26.4.1 with Horizon `nightly-2026-12-28-a397cae`. It leaves vanilla polar bears alone. Reindeer and huskies belong to [Snowbound](../snowbound).

![Two penguins facing each other beside a seal on the sea ice](../../docs/friendsandfoes.webp)

*Captured in Horizon with [Skyreach](../skyreach).*

## Install

Install `dist/friendsandfoes.hmod` on the host and all clients. Use the same version on both sides. Creative has one spawn egg for each standalone species under **Friends & Foes**. For a quick check, run `/summon friendsandfoes:penguin` on land or `/summon friendsandfoes:narwhal` in water.

Worlds made with the old `christmasfriends` mod ID do not migrate. Keep them on their original build.

### Playing without companion mods

The single package includes 19 species and the Glow Bud, their habitats, sounds, interactions and drops. Penguins and seals take raw cod or salmon. The five other fish now belong to Angler. Narwhals and jellyfish remain here.

## Raising animals and using equipment

[The animal guide](FAMILIES.md) covers the nine breeding pairs, four tameable species, food, nests, riding and animal jobs. Start with two penguins on ice and feed each one a fish. One parent incubates the chick for a minute. Near a floating boat, feeding a penguin instead puts it on the bow.

The Creative tab includes 13 pieces of equipment alongside the spawn eggs. Each has a separate inventory icon and a three-dimensional held model. Install [Better Perspective](../betterperspective#resource-packs) and enable Dynamics for optional hand and arm gestures. All interactions work with the standard camera.

| Craft | Ingredients |
| --- | --- |
| Keeper’s whistle | Bone, copper ingot and string |
| Muskox panniers | Chest, four leather and two string |
| Raptor saddle | Saddle, two feathers and two copper ingots |
| Echo horn | Goat horn, phantom membrane and amethyst shard |
| Eight lengths of vine rope | Two vines and string |
| Centipede boots | Leather boots, two Centipede Chitin Plates and a slime ball |
| Silent wraps | Two wool, sculk and string |
| Eight poison arrows | Eight arrows and a scorpion stinger |
| Four frost charges | Ice and four snowballs |

## Field techniques

- **Ice and snow.** Throw a frost charge, or fire it from a dispenser, at exposed source water. A strip up to three blocks wide and five long freezes for 15 seconds. The ice can also melt naturally. Block a Frostbite shot with a shield to send a freezing shot along your aim. Wicked snowmen leave snow on exposed solid blocks in cold areas.
- **Caves.** The Icicle Lurker now lives in [Deepwild](../deepwild). Place a rope on a block face and click the rope with another length to extend it downward.
- **Sound.** Use a goat horn near echo bats underground to make them search for an opening. An echo horn works without a bat. It sounds a reply from a nearby dark opening within 24 blocks and recharges in 30 seconds. A snowball hitting a wall draws the Quiet One away. Use silent wraps while wearing boots to muffle the next 128 steps. Landing and breaking blocks still make noise.
- **Chitin and venom.** Shear a ceiling molt left after a successful centipede ambush. Wear centipede boots and hold jump against a wall to climb up to five blocks before landing. Each block costs one durability. One plate repairs 64 durability at an anvil. The boots take the same enchantments as other boots. Block a scorpion with your shield and use shears within three seconds to harvest its stinger. It grows back in five minutes. Poison arrows work in bows, crossbows and dispensers and apply Poison I for five seconds.
- **Water.** Use a water bucket on a jellyfish and release it by clicking a block face beside water or empty space. The bucket preserves the jellyfish’s color. Jellyfish slow nearby drowned. Feed a swimming narwhal raw salmon to ride for a minute. Look in the direction you want to swim. When your air runs low it rises and can break regular ice.
- **Heat.** A [Springback](#springback) shot hitting the front of an unlit furnace provides 200 ticks of fuel. Extra hits while it burns do not stack.

## Encounters

Natural encounters use loaded terrain around players, respect the mob spawning game rule and skip hostile groups on Peaceful. A suitable biome alone does not guarantee a spawn. The host can turn species off or change how often they appear in [Essentials](../essentials#mob-spawning).

| Habitat | What to look for |
| --- | --- |
| Frozen and deep frozen oceans, snowy beach | Penguins on ice by day and seals on the shore |
| Snowy plains, snowy slopes, grove, snowy taiga and ice spikes | Muskoxen on open snow, ptarmigans near spruce, wicked snowmen at night and Frostbite beneath tall ice spikes |
| Flower forest, meadow and cherry grove | Candle bees around beehives with a lit candle nearby |
| Lush caves | [Glow Buds](#glow-bud) on moss near cave vines, one within 96 blocks every three days |
| Dripstone caves and deep dark | Echo bats in unlit chambers, [Springbacks](#springback) near lava below Y 0 and the Quiet One on sculk outside ancient cities |
| Deep frozen ocean | Narwhals below ice |
| Deep, deep cold and deep lukewarm oceans | [Whales](#whale), far apart |
| Warm ocean | Jellyfish around coral |
| Dark caves below Y 48 | Giant centipedes in dirt and gravel, away from the deep dark and ocean biomes |
| Desert and badlands | Fennecs near dunes in deserts and eroded badlands at dusk. Scorpions on sand or red sand at night |
| Swamp and mangrove swamp | Capybaras on banks near lily pads or mangrove roots |
| Jungle, bamboo jungle and sparse jungle | Thieving monkeys on jungle leaves near cocoa or bamboo. Feathered raptors in regular and sparse jungle at dawn |
| Hot Springs from [Deepwild](../deepwild#hot-springs) | Two or three calm [Springbacks](#springback) |
| Nether wastes and basalt deltas | Purple Springbacks on rock near lava |
| Soul sand valley | Walnut scorpions on soul sand and soul soil |
| End highlands and midlands | Silver Quiet Ones on end stone near chorus plants, over 1,024 blocks from the centre |

Feeding heals two hearts. Each animal needs a minute before feeding again.

| Animal | Food | Reward |
| --- | --- | --- |
| Muskox | Wheat | Brown wool |
| Ptarmigan | Wheat seeds | Egg |
| Candle bee | Dandelion, poppy or sunflower | Honeycomb |
| Penguin or seal | Raw cod, salmon or any raw Angler fish | — |
| Capybara | Melon slice | — |
| Fennec | Raw rabbit | — |
| Raptor hatchling or tame adult | Raw chicken | — |
| Thieving monkey | Apple or cocoa beans | Returns a stolen item if carrying one |

A monkey may take one common item from a stack. If it is carrying an item, it trades it back for food instead of healing. It waits a minute before it can steal again, even if you leave the area and return.

## Glow Bud

![An orange flower on the moss, open, with a golden heart](../../docs/friendsandfoes-glow-bud.webp)

A pointed flower bud with glow berries dangling over it. Use it with your hand and it opens. It drops glow berries and a treasure, such as amethyst, emeralds, gold or, with luck, a diamond, an echo shard or a golden apple. It shuts again after a day and from then on holds only berries. Hurt it and it wilts without its treasure.

Try it with `/summon friendsandfoes:glow_bud` on moss. A sprout needs about three seconds to grow.

## Springback

![An orange lizard with basins of water on its back, standing at the edge of a pool](../../docs/friendsandfoes-springback.webp)

A lizard that carries a small hot spring on its back. In the Hot Springs of [Deepwild](../deepwild#hot-springs) it lies on warm stone, floats in the pools and ignores you. Hit it and it fights back for 20 seconds. Everywhere else it guards its rocks: it bites, and spits from up to 14 blocks away.

With Deepwild installed, use a glass bottle on it to fill the bottle with hot water. The basins on its back refill after two minutes, or after five seconds in a pool.

## Whale

A humpback, about 16 blocks long. One swims alone or with one or two others, and a calf keeps to its side. Every minute or two it comes up for air and blows a spout that you can see from afar. When it goes down again it lifts its tail out of the water. Now and then one leaps and falls back with a splash.

It never attacks. Hit it and it flees into the deep. Whales are rare: a pod comes at most once in two days within 224 blocks, and after a while it swims on. In Ice Caves, [Deepwild](../deepwild#glacier-crevasse) has one that froze long ago.

Try it with `/summon friendsandfoes:whale` in deep water.

## Giant centipede

Each species except the whale has three colour variants. To try the centipede, stand on a wide patch of dirt and run `/summon friendsandfoes:giant_centipede ~ ~ ~8`. Switch to Survival on Normal difficulty. Sneak to pass quietly or walk to attract it from up to 16 blocks away. Loose soil rises over its back as it moves. The gravel crunch gives you 15 ticks to dodge before the bite. On hard ground it runs on the surface and bites faster.

Burrowing uses ordinary mob navigation and leaves terrain intact. The exposed plates and soil show where to strike. A successful bite inflicts Poison I for five seconds. A shield can block it.

When idle near a solid wall, the centipede climbs up, crosses the ceiling and walks down the far wall. Breaking its support makes it fall. Walk directly under it and it can drop to ambush you. It follows continuous full-block surfaces in a vertical plane.

## Optional integrations

### Biting presents

With [Furniture & Decor](../furnitureanddecor), about one in eight treasure presents wakes up when opened. Its paper matches the block you clicked. You have a second to back away as it unfolds its legs. Defeat it to collect the treasure. It has no spawn egg and never spawns as a roaming mob. Player-placed presents are safe.

### Fish

Install [Angler](../angler) alongside this mod to lure and feed penguins and seals with any of its raw fish. The held stack determines which additional foods are available. No bridge is needed. Angler owns the fish, their models, eggs, sounds, drops and the fishing album.

**Earlier development builds** registered those fish under a different namespace. Back up test worlds before upgrading. Existing fish entities, eggs and item stacks have no automatic ID conversion. Album and leaderboard indices are preserved.

## Adding a species or equipment

Add a species to [the ordered list](design/species.txt). Use the same ID
for its [entity definition](mod/data/friendsandfoes/horizon/entity_type)
and [Rust model](mod/src/models). Supply its textures, animation clips,
sounds and [translations](design/lang). Add natural spawn rules in
[spawn.rs](mod/src/spawn.rs) when appropriate.

[The species generator](design/species.mjs) reads dimensions and damage
from the entity definitions and builds the Rust roster. Each standalone
species also gets a spawn egg. Supply its icon as
`mod/assets/friendsandfoes/textures/item/<id>_spawn_egg.png`.
The biting present appears only through the gift interaction.

The Glow Bud has a generator of its own. Edit
[glow_bud.mjs](design/glow_bud.mjs) and run it with Node.js to rebuild
its model, textures and clips. [stalk.rs](mod/src/stalk.rs) lays its
neck and vines along curves while the game runs.

The Springback is drawn in Deepwild, next to the biome it belongs to. Run
[springback.mjs](../deepwild/design/hot-springs/springback.mjs) to rebuild
its model, textures, clips and spawn egg here.

The whale is drawn by [whale.mjs](design/whale.mjs). Run it with Node.js
to rebuild its model, textures, clips and spawn egg, and the frozen whale
of Deepwild.

For new equipment, add an entry to `kit` in [gear.mjs](design/gear.mjs)
and its artwork and Polish name in [sprites.json](design/sprites.json).
The build generates the Creative tab, localized item names, recipes and
held models under `friendsandfoes:`.

## Build and test

Run from the root of the repository.

```sh
tools/friendsandfoes pack
tools/friendsandfoes test
tools/angler pack
```

Use Node.js 24 or newer. The first command generates the roster and equipment, prepares the SDK and builds the standalone package. The second runs the asset and Rust tests. The last command builds and tests the optional companion. No MerryChristmasCraft installation is required.
