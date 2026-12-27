# Christmas Friends & Foes

Find penguins on sea ice, watch for falling icicles and dive with narwhals. This standalone mod adds 20 creatures across the three vanilla dimensions on Minecraft 26.4.1 with Horizon `nightly-2026-12-25-0342a42`. It leaves vanilla polar bears alone. Reindeer and huskies belong to [Snowbound](../snowbound).

![Penguins and a seal approaching a player holding cod in a test world](../../docs/christmasfriends.png)

[Watch a gameplay clip of the new movement and attacks](../../docs/christmasfriends-motion.mp4)

## Install

Install `dist/christmasfriends.hmod` on the host and all clients. Use the same version on both sides. Creative has one spawn egg for each species under **Christmas Friends & Foes**. For a quick check, run `/summon christmasfriends:penguin` on land or `/summon christmasfriends:narwhal` in water.

### Playing without companion mods

The single package includes all 20 species, their habitats, sounds, interactions and drops. Penguins and seals take raw cod or salmon. The five other fish now belong to Angler. Narwhals and jellyfish remain here.

## Encounters

Natural encounters use loaded terrain around players, respect the mob spawning game rule and skip hostile groups on Peaceful. A suitable biome alone does not guarantee a spawn.

| Habitat | What to look for |
| --- | --- |
| Frozen and deep frozen oceans, snowy beach | Penguins on ice by day and seals on the shore |
| Snowy plains, snowy slopes, grove, snowy taiga and ice spikes | Muskoxen on open snow, ptarmigans near spruce, wicked snowmen at night and Frostbite beneath tall ice spikes |
| Flower forest, meadow and cherry grove | Candle bees around beehives with a lit candle nearby |
| Frozen and jagged peaks, lush caves | Icicle lurkers hang from ceilings. Four-armed vine snatchers hang near vines or grow three blocks tall on moss |
| Dripstone caves and deep dark | Echo bats in unlit chambers, sulfur salamanders near lava below Y 0 and the Quiet One on sculk outside ancient cities |
| Deep frozen ocean | Narwhals below ice |
| Warm ocean | Jellyfish around coral |
| Dark caves below Y 48 | Giant centipedes in dirt and gravel, away from the deep dark and ocean biomes |
| Desert and badlands | Fennecs near dunes in deserts and eroded badlands at dusk. Scorpions on sand or red sand at night |
| Swamp and mangrove swamp | Capybaras on banks near lily pads or mangrove roots |
| Jungle, bamboo jungle and sparse jungle | Thieving monkeys on jungle leaves near cocoa or bamboo. Feathered raptors in regular and sparse jungle at dawn |
| Nether wastes and basalt deltas | Cherry sulfur salamanders on rock near lava |
| Soul sand valley | Walnut scorpions on soul sand and soul soil |
| End highlands and midlands | Silver Quiet Ones on end stone near chorus plants, over 1,024 blocks from the centre |

Feeding heals two hearts. Each animal needs a minute before feeding again.

| Animal | Food | Reward |
| --- | --- | --- |
| Muskox | Wheat | Brown wool |
| Ptarmigan | Wheat seeds | Egg |
| Candle bee | Dandelion, poppy or sunflower | Honeycomb |
| Penguin or seal | Raw cod or salmon | — |
| Capybara | Melon slice | — |
| Fennec | Raw rabbit | — |
| Thieving monkey | Apple or cocoa beans | Returns a stolen item if carrying one |

A monkey may take one common item from a stack. If it is carrying an item, it trades it back for food instead of healing. It waits a minute before it can steal again, even if you leave the area and return.

![A ceiling vine snatcher and a rooted vine snatcher on moss](../../docs/christmasfriends-vines.png)

![A fennec in the desert](../../docs/christmasfriends-fennec.png)

## Giant centipede

![A rusty giant centipede in a test cave](../../docs/christmasfriends-centipede.png)

Each species has three colour variants. To try the centipede, stand on a wide patch of dirt and run `/summon christmasfriends:giant_centipede ~ ~ ~8`. Switch to Survival on Normal difficulty. Sneak to pass quietly or walk to attract it from up to 16 blocks away. Loose soil rises over its back as it moves. The gravel crunch gives you 15 ticks to dodge before the bite. On hard ground it runs on the surface and bites faster.

Burrowing uses ordinary mob navigation and leaves terrain intact. The exposed plates and soil show where to strike. A successful bite inflicts Poison I for five seconds. A shield can block it.

When idle near a solid wall, the centipede climbs up, crosses the ceiling and walks down the far wall. Breaking its support makes it fall. Walk directly under it and it can drop to ambush you. It follows continuous full-block surfaces in a vertical plane.

![The centipede turning from the wall onto the ceiling](../../docs/christmasfriends-ceiling.png)

## Optional Angler integration

Install [Angler](../angler) alongside this mod to lure and feed penguins and seals with silver herring, vendace, blind fish or glowing fish. The held stack determines which additional foods are available. No bridge is needed. Angler owns all five fish species, their models, eggs, sounds, drops and the fishing album.

**Earlier development builds** used `christmasfriends:` for those fish. Back up test worlds before upgrading. Existing fish entities, eggs and item stacks have no automatic ID conversion. Album and leaderboard indices are preserved.

## Build and test

Run from the root of the repository.

```sh
tools/christmasfriends pack
tools/christmasfriends test
tools/angler pack
```

The first command prepares the SDK and builds the standalone package. The last command builds and tests the optional companion. No MerryChristmasCraft installation is required.
