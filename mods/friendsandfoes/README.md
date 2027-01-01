# ![Friends & Foes](../../docs/banners/friendsandfoes.png)

Find penguins on sea ice and dive with narwhals. This standalone mod adds 16 creatures across the three vanilla dimensions on Minecraft 26.4.1 with Horizon `nightly-2026-12-28-a397cae`. It leaves vanilla polar bears alone. Reindeer and huskies belong to [Snowbound](../snowbound).

![Two penguins facing each other beside a seal on the sea ice](../../docs/friendsandfoes.webp)

*Captured in Horizon with [Skyreach](../skyreach).*

## Install

Install `dist/friendsandfoes.hmod` on the host and all clients. Use the same version on both sides. Creative has one spawn egg for each standalone species under **Friends & Foes**. For a quick check, run `/summon friendsandfoes:penguin` on land or `/summon friendsandfoes:narwhal` in water.

Worlds made with the old `christmasfriends` mod ID do not migrate. Keep them on their original build.

### Playing without companion mods

The single package includes 16 species, their habitats, sounds, interactions and drops. Penguins and seals take raw cod or salmon. The five other fish now belong to Angler. Narwhals and jellyfish remain here. Glow Buds, Springbacks and whales live in [Deepwild](../deepwild).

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
| Centipede boots | Leather boots, two Chitin Plates and a slime ball |
| Silent wraps | Two wool, sculk and string |
| Eight poison arrows | Eight arrows and a scorpion stinger |
| Four frost charges | Ice and four snowballs |

## Field techniques

- **Ice and snow.** Throw a frost charge, or fire it from a dispenser, at exposed source water. A strip up to three blocks wide and five long freezes for 15 seconds. The ice can also melt naturally. Block a Frostbite shot with a shield to send a freezing shot along your aim. Wicked snowmen leave snow on exposed solid blocks in cold areas.
- **Caves.** The Icicle Lurker now lives in [Deepwild](../deepwild), and the Giant Centipede gave way to its Crystal Scolopendra. Place a rope on a block face and click the rope with another length to extend it downward.
- **Sound.** Use a goat horn near echo bats underground to make them search for an opening. An echo horn works without a bat. It sounds a reply from a nearby dark opening within 24 blocks and recharges in 30 seconds. A snowball hitting a wall draws the Quiet One away. Use silent wraps while wearing boots to muffle the next 128 steps. Landing and breaking blocks still make noise.
- **Chitin and venom.** One in four cave spiders leaves a Chitin Plate. With [Deepwild](../deepwild#crystal-caves), a Crystal Scolopendra leaves two. Wear centipede boots and hold jump against a wall to climb up to five blocks before landing. Each block costs one durability. One plate repairs 64 durability at an anvil. The boots take the same enchantments as other boots. Block a scorpion with your shield and use shears within three seconds to harvest its stinger. It grows back in five minutes. Poison arrows work in bows, crossbows and dispensers and apply Poison I for five seconds.
- **Water.** Use a water bucket on a jellyfish and release it by clicking a block face beside water or empty space. The bucket preserves the jellyfish’s color. Jellyfish slow nearby drowned. Feed a swimming narwhal raw salmon to ride for a minute. Look in the direction you want to swim. When your air runs low it rises and can break regular ice.

## Encounters

Most species come in three colours. Natural encounters use loaded terrain around players, respect the mob spawning game rule and skip hostile groups on Peaceful. A suitable biome alone does not guarantee a spawn. The host can turn species off or change how often they appear in [Essentials](../essentials#mob-spawning).

| Habitat | What to look for |
| --- | --- |
| Frozen and deep frozen oceans, snowy beach | Penguins on ice by day and seals on the shore |
| Snowy plains, snowy slopes, grove, snowy taiga and ice spikes | Muskoxen on open snow, ptarmigans near spruce, wicked snowmen at night and Frostbite beneath tall ice spikes |
| Flower forest, meadow and cherry grove | Candle bees around beehives with a lit candle nearby |
| Dripstone caves and deep dark | Echo bats in unlit chambers and the Quiet One on sculk outside ancient cities |
| Deep frozen ocean | Narwhals below ice |
| Warm ocean | Jellyfish around coral |
| Desert and badlands | Fennecs near dunes in deserts and eroded badlands at dusk. Scorpions on sand or red sand at night |
| Swamp and mangrove swamp | Capybaras on banks near lily pads or mangrove roots |
| Jungle, bamboo jungle and sparse jungle | Thieving monkeys on jungle leaves near cocoa or bamboo. Feathered raptors in regular and sparse jungle at dawn |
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
