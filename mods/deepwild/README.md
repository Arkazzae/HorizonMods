# ![Deepwild](../../docs/banners/deepwild.png)

**Deep Freeze** adds branching tunnels, deep fissures and three natural
chambers to Ice Caves. **Fern Gardens** are river halls hidden in Lush
Caves, home to the Vine Snatcher and the Moss Snail. **Mushroom Halls** lie
under dark forests, with dancing Caplings and mold that grows in the dark.
**Hot Springs** are warm caves under snowy land, with a geyser below a
chimney that is open to the sky. **Brood Warrens** are a nest of bugs as deep
as the Deep Dark, with lakes of acid and a mother asleep among her eggs. In
**Crystal Caves**, giant crystals cross burst geodes, and black ones take the
colours out of everything near them. A **Hidden Oasis** lies deep under
the desert, where glass made by lightning brings down the light of the day.
In **Gravity Caves**, on the bedrock, things fall down, then nowhere, then up.
Install Deepwild on the **host and all players**. It works on its own. Explore
new terrain to see the changes.

![A Frost Garden lit by lamps in the ice](../../docs/deepwild.webp)

## Follow the ice

Wide passages curve through the glacier, split into smaller tunnels and
open into existing caves. Deeper down, the roof rises and the walls close
in. Look for lights in an icy ceiling or tap a dark vein to listen for a
passage behind it.

![An ice tunnel with two lamps in the ceiling, near a vein of gold](../../docs/deepwild-tunnels.webp)

- **Frost Garden** has a path between banks of ice ferns. Follow the
  steps beneath the arch to collect ferns, frost moss and frost flowers.
  Plant them on packed ice, blue ice, echo ice or calcite.
- **Glacier Heart** hides behind a two-block seal. Tap the echo ice,
  then dig through it and the packed ice behind it to reach a cluster of
  lamps above a stepped basin.
- **Ice Rift** has a narrow ridge of blue ice spanning a deep crack.
  If you slip, climb the ledges on the entrance side.

| Glacier Heart | Ice Rift |
| --- | --- |
| ![A cluster of lamps over a basin with a Winter Heart](../../docs/deepwild-heart.webp) | ![The narrow ice bridge and a fissure lined with icicles](../../docs/deepwild-rift.webp) |

## Glacier Crevasse

One crack in the glacier, 80 to 100 blocks long and up to 40 high, with a
frozen lake at the bottom. A tunnel opens onto a shelf high in one wall. The
shelf leads down to the lake, and bridges of ice cross to the other side. The
first bridge ends at a grotto full of ferns and frost flowers. Another tunnel
leaves from the far shore.

The walls are the rock of the world, with its own bands of calcite and its
ores. Near the lake, packed ice turns into blue ice and then into echo ice. No
two crevasses are alike: they bend, lean and branch in other ways. Some have a
frozen waterfall.

Half of them hold the skeleton of an ancient whale that stands in the ice. Its
ribs are far enough apart to walk through. About one in five has a whole whale
instead. It froze when it came up through the lake for air, or the ice of a wall
holds one side of it. You can climb on its back. Dig through to its middle and
it falls to pieces, without any drops. Living whales swim in the oceans of
[Friends & Foes](../friendsandfoes#whale).

Find one with `/locate structure deepwild:glacier_crevasse`. It needs a large
stretch of Ice Caves, so it can be far away. Smaller caves of the glacier open
into it.

## Ice Crystal Lamp

A block of ice with a white light inside. Small clusters also grow on the
ceilings of ordinary Ice Caves. Each lamp emits light level 11. Break it
for 2–4 vanilla ice crystals. Fortune improves the yield up to four. Silk
Touch gives the whole block. Four ice crystals in a 2 × 2 square make one
lamp.

![Three lamps in an icy ceiling with vanilla crystals hanging from them](../../docs/deepwild-lamp.webp)

## Listen through a wall

Use an empty main hand on an exposed face of echo ice. The block needs a
solid surface directly behind it. The sound plays at the ice and the player
also sees a short caption in English or Polish. Each player can tap once
every 30 ticks.

| Sound | Reading |
| --- | --- |
| Long echo | A pocket of air is nearby. |
| Water gurgles | A body of water is nearby. |
| Dull knock | Neither kind of pocket was large enough to hear. |

The check runs straight into the clicked face through a 3 × 3 area up to
eight blocks deep. The first complete 2 × 2 × 2 cube of air or water wins.
The reading gives no distance or ore information. A small gap, stream or lava
can still be present. The scan stops at an unloaded position without loading
chunks. There is no background scanning or redstone output.

Collect echo ice with a **Silk Touch pickaxe**. A single block works in a
different biome. Place it against a tunnel wall, or tap its top to check
below the floor.

## World generation

The mod appends two `minecraft:cave` carvers to `minecraft:ice_caves`.
The game handles branching, chunk boundaries, water and lava. The starting
biome selects the carvers, so a tunnel can continue into a neighbouring
biome. Existing vanilla caves, canyons and structures remain enabled.

| Carver | Starting Y | Chance per eligible origin | Shape |
| --- | --- | --- | --- |
| `deepwild:glacial_passages` | −35 to 22 | 14.5% | Broad, winding galleries with flatter floors |
| `deepwild:deep_fissures` | −46 to −13 | 5.5% | Narrow, tall splits in the lower layers |

Later, during vegetation placement, Deepwild checks for accessible ice
walls and dry cave mouths. A chunk can receive up to three veins of 6–14
echo ice blocks. The ice around a vein turns into blue ice, so the wall
darkens in steps. These veins report existing caves or water. A vein can
give a dull knock.

The generator looks for a chamber entrance between Y −48 and 31. It
rotates and mirrors the layout into the ice behind that opening. Only
air, packed ice, blue ice, calcite, gravel and common base rock are eligible.
The walls of a chamber keep the ice and the calcite that were there, and only
other rock turns into packed ice. A planned chamber is skipped if it would replace ore, water, plants,
structures or blocks outside the current chunk or Ice Caves biome.
A chunk without a chamber can receive a cluster of 3–7 lamps.

### Ice clefts

If neither a chamber nor a lamp cluster was placed, a dry ice ledge
can lead to a short cleft. The floor drops in two steps. The walls
can open out above head height, up to four blocks across. Each cleft
is 8–14 blocks long and at most eight blocks high.

![Inside a short ice cleft with a stepped floor](../../docs/deepwild-cleft.webp)

The cut only removes packed or blue ice. It checks all six neighbours
of each block before carving. Only the entrance can meet open air.
Clefts use the existing placement seed. A faintly glowing cryococoon
can hang over the deeper part of the cut.

## Appearance

Echo ice has the hue and the diagonal grain of ordinary ice, one step
darker than blue ice. A few blocks show frozen sound waves. You can't see
through it, so a wall of it hides what is behind. The lamp is a clear
block of ice around a white light.

[Skyreach](../skyreach) is optional. It gives echo ice depth, with veins at
different distances below the surface. Now and then a wave of light runs
through it. The edges fade into the ice next to it, also on the floor and
the ceiling. Only the light in the middle of a lamp glows.
Vanilla icicles and ice crystals share the colour of the ice at their
base. Long icicles gradually lighten all the way to the tip.

![Vanilla icicles hanging from the ice beside a patch of calcite](../../docs/deepwild-icicles.webp)

`design/deep-freeze/ice.mjs` draws the tiles of echo ice and the lamp,
`plants.mjs` the five plants below and `lurker.mjs` the Icicle Lurker.
The frozen whale comes from the [whale of Friends & Foes](../friendsandfoes/design/whale.mjs).
They share the blue shades in `palette.mjs`. Echo Blossom has teal leaves
with frosted tips and amber stamens.
The original ground plants use
artwork from [Arkazzae/merrychristmascraft](https://github.com/Arkazzae/merrychristmascraft).
Frost moss and flowers mix 38% of the vanilla ice crystal palette into
their shadows, midtones and highlights. Vanilla textures stay unchanged.

### Cave flora

Look for these in newly generated chunks. Use an empty main hand to
harvest an open plant within five seconds. A harvested plant takes one
minute to recover. [Food & Festivities](../foodandfestivities) adds the
kitchen recipes. All five plants also work with Deepwild alone.

| Plant | How to use it |
| --- | --- |
| Echo Blossom | Tap the adjacent Echo Ice in a Frost Garden. A hollow reply opens the flower and sends gold particles towards the pocket. Collect a stamen and pollen. Hold the flower near an echo bat to lure it. |
| Cryococoon | Break the hanging pod in a cleft for three spores. Gold particles trace the longest straight air passage nearby, up to ten blocks. |
| Ice Fan | Step onto the low ledge in an Ice Rift to unfold the upper shelf. Pick the rim while open. Breaking the fan yields an insulating plate. |
| Frost Mimosa | Walk up to it in the Frost Garden. The leaves fold and leave the seeds open to pick. They stay spread if you sneak. |
| Winter Heart | In the Glacier Heart basin, touch the bud to freeze nearby water sources below it. Touch it again for a petal. Break the bud to move it. |

In [Angler](../angler), put spores, seeds or pollen in the off hand when
casting for blind fish, polar grayling or glow fish respectively. The
ingredient is spent only in an eligible habitat. It doubles that species'
weight. Dark cave water also has a rare Cryococoon Larva for the album.

## Icicle Lurker

![A dark Icicle Lurker with amber eyes on the ice bridge, next to an open Echo Blossom and a lantern reflected in the ice](../../docs/deepwild-ambush.webp)

*Ambush on the bridge.* We staged the encounter in a generated Ice Rift
near (2008, −17, 584) on seed `318692349366415`. The screenshot uses
[Skyreach](../skyreach) with ray tracing, 10% brightness and no night vision.

Listen for a drip every three seconds. A hanging lurker folds up into a
large icicle and stays still with its eyes hidden. Its shell color is set once at spawn. Echo Ice gives
the dark variant, blue ice gives the blue one, and regular ice, packed
ice or a crystal lamp give the standard variant. A lurker spawned on
the ground also gets the standard shell. It keeps its color through
attacks, shell regrowth and world reloads.

Sneak to pass quietly. When the lurker sees a player walking underneath,
it drops, opens its glowing eyes and lands on its legs.
After landing it stalks the player and telegraphs a stab
that freezes and slows its target. Back away before the legs strike.

A snowball knocks a hanging lurker straight down. If it hits pointed
dripstone, the shell breaks. The lurker loses the crystals on its back and
two or three ice blocks, and retreats. After 30 seconds it can
regrow its shell and return to a low ice ceiling in darkness. Killing
one drops one ice block.

Natural encounters require loaded Overworld Ice Caves, mob spawning
enabled and a difficulty above Peaceful. The host can change how often
Deepwild's mobs appear in [Essentials](../essentials#mob-spawning).
The creature, its egg, sounds and animations belong to Deepwild.
Friends & Foes is optional. Update both together if installed.
Back up existing worlds before upgrading, as old
`friendsandfoes:icicle_lurker` entities and eggs have no ID remap.

## Fern Gardens

![A weeping willow with glowing vines over a river, surrounded by ferns, lamp plants and glowcaps](../../docs/deepwild-ferns.webp)

A river runs through moss-covered halls under a weeping willow. It starts
at a waterfall and leaves under a low arch. Two brooks fall from the side
caves and join it over small steps, and stepping stones cross it in both
halls. Ferns crowd the banks, rock ferns grow where water falls, and tree
ferns stand together in a grove of their own. Turquoise bells and
mushrooms give most of the light. Gardens
generate in new chunks inside Lush Caves, usually a few hundred blocks
apart. Every garden has its own layout. With cheats enabled, use
`/locate structure deepwild:fern_gardens`. The command gives no height.
Gardens lie anywhere between about Y −50 and 45, and new ones keep clear
of trial chambers.

| Plant | How to use it |
| --- | --- |
| River Fern | Two or three blocks tall. Shears take one young shoot from a short fern and two from a tall one, and the fern stays. Shoots grow back in about nine minutes, or at once with bone meal. A planted fern has to grow its first shoots. |
| Glowcaps | Light level 8. Break them for 1–3 caps, or use shears or Silk Touch to move the plant. |
| Lamp Plant | Light level 10. |
| Glowing Vines | Light level 8. They hang from ceilings and leaves. |
| Fiddleheads | Young fronds that are still rolled up. Break them for 1–2 young shoots, or use shears or Silk Touch to move the plant. They stand on soil and on Tree Fern Leaves. Bone meal makes a plant on soil grow into a Tree Fern if it has at least four free blocks above it. |
| Rock Fern | Grows on the side of any full block. |
| Tree Fern | Its log makes four Jungle Planks, and an axe strips it. Leaves of a tree you grew fall when the trunk is gone and sometimes drop Fiddleheads. Collect them with shears or Silk Touch. The fronds hang from any leaves. |
| Willow Leaves, Willow Fronds and Blooming Azalea Leaves | Building blocks. Collect the leaves with shears or Silk Touch. |

### Vine Snatcher

![A Vine Snatcher with open jaws under the willow, next to a Moss Snail](../../docs/deepwild-snatcher.webp)

*Under the willow.* We staged this encounter in the garden near
(53, −12, −10) on seed `20261228` and cut a few vines in front of it. The
screenshot uses [Skyreach](../skyreach) with ray tracing, 10% brightness
and no night vision.

A shut Vine Snatcher looks like a large bud with a glow berry on top. It
grows on moss or hangs from low mossy ceilings. It wakes when you come
within four blocks, opens like a flower and lashes out with its vines.
Whoever it catches is pulled in and bitten on the head three times, with
the jaws closing over the screen, and then spat out.

- Sneak past. It notices quiet players only from less than two blocks.
- Raise a shield towards it or get behind a wall before the vines land.
- Deal 10 damage while it holds somebody and it lets go.
- Use shears on it while it holds somebody. It drops **Snatcher Fruit**
  and two vines, and stays shut for ten seconds.

Killing it also gives a fruit, along with vines, bones and sometimes the
valuables of an earlier visitor. It does not hunt on Peaceful.

### Moss Snail

The snail carries mushrooms on its shell: glowcaps, or more rarely red or
brown mushrooms. Shears take two or three without frightening it. A bare
hand gets one and sends the snail into its shell. The mushrooms grow back
after five minutes. Running nearby also scares it. The shell blocks 80%
of the damage while it hides.

### Food from the garden

Glowcaps, fern shoots and Snatcher Fruit can be eaten raw. Put three
glowcaps on a stick and roast the skewer on a campfire, in a smoker or in
a furnace for one minute of Night Vision. The other dishes need the
kitchen from [Food & Festivities](../foodandfestivities).

| Dish | Effect |
| --- | --- |
| Glowcap Skewer | Night Vision for 60 s. |
| Fern Rolls | Quiet steps for 2 min. Vine Snatchers and Moss Snails treat you as if you were sneaking. |
| Snatcher Juice | Vine Snatchers take you for a plant for 2 min and leave you alone. |
| Stuffed Glowcap | Mobs within 24 blocks glow through walls for 10 s. |

## Mushroom Halls

![A player in the forager's outfit with a row of eight Caplings behind, among small mushrooms and under giant ones](../../docs/deepwild-halls.webp)

*A walk with the hat on.* We staged this walk in a generated hall near
(−262, −20, 1121) on seed `21`. The screenshot uses [Skyreach](../skyreach)
with ray tracing, 10% brightness and no night vision. The outfit comes from
[Wardrobe](../wardrobe).

Giant mushrooms stand on terraces of mycelium and podzol. Shelf mushrooms
make stairs up a cliff at one end. Nothing here attacks you. The danger is the
mold in the dark corners. Halls generate in new chunks under dark forests
and mushroom fields. With cheats enabled, use
`/locate structure deepwild:mushroom_halls`. The command gives no height.

| Mushroom | What it gives |
| --- | --- |
| Chanterelle | Light level 5. Food, better roasted. |
| Oyster Mushroom | Grows on walls. Food, better roasted. |
| Inkcap | One makes an ink sac. |
| Coral Fungus | One makes pink dye. |
| Lion's Mane | Grows on walls. An ingredient for soup. |
| Hanging Hyphae | Sometimes drops string. Shears take the whole plant. |
| Giant mushrooms | Up to two small mushrooms per block, or the block itself with Silk Touch. That includes the gills below their hats. Glowcap Gills have light level 14, the block of a chanterelle 7. |

Chanterelles, inkcaps and coral fungus spread slowly, like the mushrooms of
the game.

Deepwild also gives the game's own red and brown mushrooms, crimson fungus and
warped fungus a 3D shape, in the halls, everywhere else and in flower pots.
The look comes from a built-in resource pack that is always on. A resource
pack of yours that changes how these blocks are built stays above it.

### Mold

![A lantern at the edge of the den. Mold frays into the soil around it, and yellow ripe heads stand further away.](../../docs/deepwild-mold.webp)

Mold grows on the ground in three stages: a thin film, fuzz, and ripe mold
with yellow heads. Only the last one is dangerous, and it grows only in the
middle of a patch. A step on it lets the spores out, and so does breaking
it. They poison you for five seconds and make you dizzy for ten. Poison
never kills. A blind gallery at the end of the hall is full of it.

- Sneak. Ripe mold doesn't burst under quiet feet.
- Bring a light. Mold withers from light level 7 and grows back on mycelium
  and podzol only at level 2 or less.
- Push a Pill Bug through it.
- Eat Forager's Soup first. The spores do nothing to you for three minutes.

Shears or Silk Touch take the mold with you.

### Caplings

Small mushrooms on legs, in seven kinds. They walk in a row behind the one
with the glowing hat. Every three minutes they gather in the fairy ring and
dance. If you run near them or hit one, they pull their hats down to the
ground. Spores make them sneeze. Each leaves one or two mushrooms of its
kind.

Put on the Toadstool Hat from [Wardrobe](../wardrobe) and they take you for
one of them. They no longer hide from you and walk behind you in a row.

### Pill Bug

It eats mold and sometimes leaves bone meal behind. Push it with an empty
hand and it rolls up and away, clearing the mold in its path. The rolled-up
shell stops 85% of the damage.

### Food from the halls

Roast chanterelles and oyster mushrooms on a campfire, in a smoker or in a
furnace. The dishes need the kitchen from
[Food & Festivities](../foodandfestivities).

| Dish | Effect |
| --- | --- |
| Forager's Soup | Spores do nothing to you for 3 min. |
| Black Pasta | For 2 min, whoever hits you gets a cloud of ink in the face. It slows them down, and mobs lose sight of you. |
| Eggs with Chanterelles | No effect, but very filling. |

## Crystal Caves

Geodes as big as halls that burst and grew into each other. Giant crystals lean
across them, milky at the root and deep in colour at the tip. Each cave has one
colour: violet, rose or honey. Caves generate in new chunks under dripstone
caves. With cheats enabled, use `/locate structure deepwild:crystal_caves`.

![Giant violet crystals leaning across a burst geode, with a Crystal Sloth hanging under one of them](../../docs/deepwild-crystals.webp)

*A naturally generated cave with [Skyreach](../skyreach).*

You can walk on the fallen crystals. They lead up to a small geode below the
roof, where somebody left two barrels and a block of gold.

Crystal Caves from earlier versions stay in your world as they are, with their
trees, their lake and their prism.

### Black crystal

One of the small geodes has gone black. Come near and the colours fade until the
world is almost grey. The light stays as it was. Black crystal works through
open air only, up to 12 blocks away, so a wall stops it. Take it home and it
does the same there.

The bones on the floor belong to those who came before you. Look up.

### Crystals

| Block | What it gives |
| --- | --- |
| Pale Crystal | 1–2 shards in its colour, more with Fortune. Silk Touch takes the block. |
| Deep Crystal | 2–3 shards, up to four with Fortune. Silk Touch takes the block. |
| Pointed Crystal and Druse | 1–2 shards. Silk Touch takes the block. |
| Milky Crystal, Black Crystal, Black Druse and Pointed Black Crystal | The block itself. |

Four shards make a clear crystal. A violet, a rose and a honey one in a row with
a diamond below the middle make a Sun Prism, a white lamp.

The barrels also hold Crystal Saplings. Plant one under a roof. It grows
downwards into a crystal tree 8–17 blocks long if there is room, or at once with
some bone meal.

### Crystal Scolopendra

![A long dark scolopendra hangs from the roof of a grey geode full of black crystals and feels around with its antennae](../../docs/deepwild-scolopendra.webp)

*Staged in the black geode of a natural cave with Skyreach.*

It sleeps on the ceiling of the black geode, twelve blocks long and nearly blind.
It wakes when you come within nine blocks, or within four if you sneak. Then it
comes along the ceiling, lets its head down in front of your face and feels for
you with its antennae.

- **Stand still.** What doesn't move isn't there. After five seconds it goes away.
- **Move, and it has you.** It wraps itself around you and bites up to three
  times. Each bite poisons you.
- **Hit it on the head** to make it let go and flee. Only the head can be hurt. A
  raised shield stops the strike.

It has 20 hearts and leaves 1–3 Black Crystals and four shards. With [Friends &
Foes](../friendsandfoes) it also leaves two Chitin Plates for centipede boots. It
doesn't live in peaceful worlds.

### Crystal Sloth

![A Crystal Sloth waves at a player dressed as a sloth](../../docs/wardrobe-sloth.webp)

*An old friend.* We staged this meeting in a cave of an earlier version and took
down a few crystals in front of the camera. The outfit comes from
[Wardrobe](../wardrobe).

It hangs under the beams, eats crystals and is never in a hurry. The crystals
on its back have the colour of what it ate.

- Brush it for 2–3 shards. After five minutes new ones grow, once it has
  eaten.
- Feed it a shard of another colour to change the colour of its back.
- Wear the whole [sloth outfit](../wardrobe#sloth-outfit) and it waves at you.

The shards also go into the Geode Cookie of
[Food & Festivities](../foodandfestivities). It lets you see ores through
walls for ten seconds, up to 12 blocks away.

## Gravity Caves

A hall right above the bedrock, with a broken Ring of foreign rock in the
middle. Something in there bends the way things fall. Halls generate in new
chunks under stretches of the Overworld where no other cave of Deepwild is
near. With cheats enabled, use `/locate structure deepwild:gravity_caves`.

### The tide

| Time | What happens |
| --- | --- |
| 2 minutes | Light gravity. You jump 2.6 blocks high. |
| 30 seconds | Nothing falls. |
| 2 minutes | Everything falls up, and you walk on the ceiling. |
| 30 seconds | Nothing falls. |

It goes for players, mobs, items, arrows and minecarts. The dust in the air
and the silver threads show which way things fall now. Falls do no harm here.

While nothing falls, jump next to a wall to push yourself off in the direction
you look. The movement keys nudge you and sneaking brakes.

### Blocks and items

| Thing | What it does |
| --- | --- |
| Loftite | Comes from the pale ore. It falls up, everywhere, so catch it before it is gone. |
| Ring Heart | Floats in the middle of the Ring. Redstone sets the gravity within 12 blocks: none at power 8, and up from 9. |
| Gravity Lift | Carries whatever is above it up to 24 blocks, or lowers it with redstone. Sneak to come down. |
| Weightless Potion | An awkward potion and Loftite. Nothing pulls at you for 45 seconds. |

Wood that stays in the caves turns to rock in three steps while you are
around. Every step is a building block of its own. A mine of somebody who
came before drifts through the hall in pieces, with a chest in one of them.

### Ring Keeper

Splinters of foreign rock on eight legs, held together by gravity. It walks on
floors, walls and ceilings, and it has no recorded steps: each foot looks for a
hold of its own. Come too close, or break a piece of the Ring, and it leaps at
you. At half health it falls apart. It can't hurt you until it has put itself
together again. Each Ring has one, and nobody replaces it.

### Tardigrade

It rows through the air and minds its own business. Hit it and it rolls up into
a ball that hardly anything hurts. Put it on a lead and float behind it: it
swims to where you look and pulls you along.

### Shardling

A lump of the same rock that woke up. It pulls Loftite out of the ore without
breaking it. Give it Loftite until it follows you. Then it carries two stacks
for you, in the circle of pebbles around it. Give it something with a full
hand and take it back with an empty one. What it digs out it brings to you.

## Hidden Oasis

![Three sandgrouse at a turquoise pool between date palms, papyrus and prickly pears, with daylight falling from the roof](../../docs/deepwild-oasis.webp)

*Midday, ninety blocks below the desert.* The cave is as the game generated it,
near (2136, −22, −2088) on seed `5`. We only called the birds. The screenshot
uses [Skyreach](../skyreach) with ray tracing, 10% brightness and no night
vision. The date palms come from [Food & Festivities](../foodandfestivities).
Without it, palms with trunks of jungle wood grow here.

Caves with a pool in the middle lie under deserts and badlands. They generate in
new chunks, usually a few hundred blocks apart. Look for a canyon in the sand,
or for sticks of pale glass that stand out of the ground. The canyon leads down
to six rooms on two loops, so you can walk through all but one of them and never
turn back. With cheats enabled, use `/locate structure deepwild:hidden_oasis`.

| Room | What is there |
| --- | --- |
| Hourglass | Sand runs from the roof onto a dune. Jump onto it to get down, and take the ledge along the wall to get out. |
| Glass Forest | The most fulgurite of all rooms. |
| Oasis | Water, date palms, and most of the plants and animals. |
| Cistern | A still pool with stepping stones, below an old well. The well is a short way in, if you dare to jump. |
| Funnels | Antlions, and a path between them. |
| Lost Caravan | A dead end with barrels, and with suspicious sand to brush. |

### Fulgurite

Lightning melted the sand into tubes of glass. A tube that touches the open sky
passes the light on to all the glass it is joined with, however far down it goes,
and the light falls out of the lower ends. It is as bright as the sky above:
level 15 by day, 8 at night, and it flashes when lightning strikes nearby.

Use it to bring daylight into your base. Put a tube under the open sky, build down
from it, and leave the last one hanging from the ceiling.

- A tube gives 1–3 shards, up to four with Fortune. Silk Touch takes the block.
  Four shards make a new one.
- If you break a line, both ends look for each other within eight blocks and grow
  together again, also through sand and rock. A block of new glass takes
  30 seconds. Right after lightning struck within 96 blocks it takes a moment.
- Use a honeycomb on a torn end and it stays as it is.
- Crops grow in its light by day. At night it is too dim for them, and they can
  fall out of the soil when a block next to them changes, so give them a lamp too.

### Plants

![The same pool at night, with large white flowers open on the shore](../../docs/deepwild-oasis-night.webp)

*The same place at midnight.* The Queens of the Night open after dark.

| Plant | What it does |
| --- | --- |
| Papyrus | Grows up to four blocks high on wet sand or mud, and on sand or soil right next to water. Three make three sheets of paper. |
| Prickly Pear | Pick the fruit and it grows back. Eat it, or make magenta dye from it. |
| Queen of the Night | A cactus that opens at night and shines with light level 9. |

### Animals

| Animal | What it does |
| --- | --- |
| Sandgrouse | Drinks at the pool, soaks its feathers and carries the water away over the dunes. If you are lost, its trail of drops leads back to the water. |
| Jerboa | Sleeps by day. At night it buries seeds in wet sand, and papyrus or a prickly pear comes up. Give it seeds and it digs up something for you: fulgurite, gold nuggets, a fruit, and once in a while an emerald or a pottery sherd. |
| Antlion | Waits at the bottom of a funnel of loose sand. Whoever steps in slides down to its jaws. |
| Antlion Lacewing | A grown antlion. It harms nobody. At night it flies over the water and visits prickly pears, whose fruit ripens then. |

### Antlion

![A player slides down a funnel of loose sand towards the jaws of an antlion](../../docs/deepwild-antlion.webp)

*One step too far.* We staged this in the Funnels of the same caves.

It bites for two and a half hearts and rests for a moment after that, which is
your chance to climb out. Sneak and the sand doesn't move. Throw it three pieces
of meat and it turns into a lacewing. It does not hunt on Peaceful.

## Hot Springs

![Two Springbacks at a pool of turquoise water, with horsetails of different heights on the shore](../../docs/deepwild-springs.webp)

Pools of hot water step down from a spring, and snow falls in through a
chimney above it. The caves generate in new chunks under snowy plains,
snowy taiga, groves, snowy slopes and ice spikes. A tunnel leads down from
the surface. You can also follow the geyser, which shoots out of the
chimney. With cheats enabled, use `/locate structure deepwild:hot_springs`.

What floats on the water shows how hot it is. Rust is warm, yellow and
green are hot, and white flakes float where it scalds. The colours are only
a sign. No pool hurts you.

### Hot water

- **Bathe.** Five seconds in the water make you **Warmed Through** for three
  minutes. You don't freeze in powder snow. While you bathe, you regain half
  a heart every four seconds. In [Weatherfront](../weatherfront) the effect
  warms you like a fire next to you.
- **Cook.** Throw raw food into the water and stay within 12 blocks. Four
  pieces are done every ten seconds. It cooks what a campfire cooks, except
  kelp. Eggs turn into **Spring Eggs**.
- **Take it with you.** Fill a glass bottle to get a **Bottle of Spring Water**.
  Drinking it or eating a Spring Egg makes you Warmed Through for one minute.

### Geyser

![A column of water and steam above a snowy forest](../../docs/deepwild-geyser.webp)

It erupts every 45 seconds and throws whoever swims above it out of the
chimney, in the direction they look. The fall after it does no damage.
Sneak to stay in the water. The horsetails whistle five seconds before an
eruption.

You can mine the geyser with a pickaxe and build your own lift or bath.
Place it under up to 12 blocks of water. It heats the water within five
blocks. A redstone signal starts an eruption after a second and a half.

### Plants and stone

| Block | What it does |
| --- | --- |
| Whistling Horsetail | Grows in different heights. Stack it like bamboo. It whistles before a geyser erupts. |
| Embercup | Light level 11. Melts snow and ice within three blocks. |
| Snowmelt Lily | Light level 7. Floats in water. |
| Rust, ochre and algae mats and films | Craft them into orange, yellow and green dye. The film from the hottest pool gives cyan. |
| Travertine | A building stone with stairs and slabs. Pointed Travertine hangs and stands like pointed dripstone. |

With [Friends & Foes](../friendsandfoes#springback) installed, Springbacks
live here. They carry hot water on their backs and leave you alone unless
you hurt them.

## Brood Warrens

![The mother asleep on her sack of eggs in a hall of living flesh, between a pool of acid and hundreds of eggs](../../docs/deepwild-brood-warrens.webp)

A crack in a deep cave leads into a nest that has grown over the rock. Its
flesh beats, glands light the chambers, and yellow acid stands where
elsewhere there would be water. The passages end at the hall of the
**Brood Mother**. Nests generate in new chunks at the bottom of the world,
usually a few hundred blocks apart. With cheats enabled, use
`/locate structure deepwild:brood_warrens`. The command gives no height. The
nest lies between about Y −50 and −10.

Come for the **Gizzard Stone** in its walls. Every block holds raw iron,
copper, gold, redstone, lapis lazuli or a diamond.

### The scent

Whoever kills bugs, breaks eggs or cuts Gizzard Stone out of a wall starts to
smell of it. The more you smell, the more of the nest comes for you.

| Scent | What happens |
| --- | --- |
| I | Bugs notice you from 24 blocks, even when you sneak. |
| II, from 1 min | The Keeper leaves its gate and charges. |
| III, from 2 min | The mother wakes. |

- The scent fades by itself and never lasts longer than three minutes.
- A second in acid takes 30 seconds of it away.
- Running and jumping next to eggs cracks them. Sneak, or take them with
  Silk Touch.
- Wear a **Chitin Mask** and carry no scent, and the bugs take you for one of
  their own. The Keeper steps aside for you.

### Acid

You can see and swim through it, but it does one heart of damage a second,
goes through armour and wears it down. Bugs don't mind it. It fits into a
bucket. Throw Gizzard Stone into acid and stay within 16 blocks: it dissolves
and leaves about twice as much ore as a pickaxe gets out of it. With
[Angler](../angler#acid-lakes) you can fish in it.

### Bugs

![The Brood Mother asleep in the middle of her hall, with folded scythes and a glowing sack](../../docs/deepwild-brood-mother.webp)

| Bug | What it does | Drops |
| --- | --- | --- |
| Larva | Weak and quick, and never alone. Hatches from eggs. | Raw Larva |
| Spitter | Keeps its distance, shoots acid in an arc and hops back when you come close. | Acid Gland, slimeballs |
| Burrower | Hides in the floor with only its feelers out and bursts from it under your feet. Sneak past the feelers. | Burrower Claws, Brood Chitin Plates |
| Keeper | Shuts the way into the hall with its plate, which stops 85% of the damage from the front. Make it charge and strike while the plate hangs down, or hit it from behind. | 6–9 Brood Chitin Plates |
| Brood Mother | 110 hearts. Sleeps until somebody hits her or reeks of her brood. She cuts with her scythes, shakes the floor and lays larvae. Jump when the scythes come down on the floor. | Mother's Scythe, 2–3 Royal Jelly, 8–12 Brood Chitin Plates, and her head with [Furniture & Decor](../furnitureanddecor#the-head-of-the-brood-mother) |

Every nest has one Keeper and one mother, and they don't come back. With
[Essentials](../essentials) you can set how often the other three appear. No
bug attacks on Peaceful.

### What you bring home

| Item | What it does |
| --- | --- |
| Mother's Scythe | A full swing also cuts everybody within 3.4 blocks, except for players and tame animals. Use it on ripe crops to harvest and replant 3 × 3 blocks. |
| Chitin Shield | Takes most of the knockback, and acid doesn't eat it. Made from six Brood Chitin Plates and a Burrower Claw. |
| Chitin Mask | Hides you from the bugs. Made from five Brood Chitin Plates and two Brood Feelers. |
| Royal Jelly | Use it on eggs and a **Tame Larva** hatches. |
| Brood Membrane | Cut it from a wall of flesh with shears. Players and items pass through it, mobs don't. |
| Acid Gland and Cocoon | The gland is a lamp with light level 14. A cocoon holds what the nest has caught. |
| Chitin | A building stone. Four blocks make four Chitin Bricks. |

The Tame Larva follows you and eats cobblestone and cobbled deepslate from the
floor or from your hand. Now and then it spits out nuggets, coal, redstone or
raw ore, and very rarely a diamond. Use an empty hand to tell it to stay.

With [Wardrobe](../wardrobe#exterminators-outfit) you can dress up as an exterminator
or as a larva. Bugs don't fall for the costume. For that you need the mask.

## Build and test

Use Minecraft 26.4.1, Horizon `nightly-2026-12-28-a397cae`, the pinned
Horizon mod CLI, Rust 1.99.1, Node.js 24+ and Python 3. From the repository root run

```sh
tools/deepwild test
tools/deepwild pack
```

The build produces `dist/deepwild.hmod`. Copy it to `horizon-native-mods`
in the instance and rebuild native mods in the launcher.

For a reproducible check, create a fresh default world with seed
`318692349366415` and use spectator mode. The screenshots use Skyreach
at 2880 × 1800. Only the cleft interior uses Night Vision.

| Location | Coordinates | What to check |
| --- | --- | --- |
| Frost Garden | `1966.4 14.15 712` | Look west and slightly up for the Echo Blossom and Frost Mimosa. |
| Tunnel | `1991.8 -18.95 654.9` | Look south toward the lamps and the gold. |
| Glacier Heart | `1864.5 -15 639.75` | Face north, switch to Creative and tap the dark block at `1864 -14 638`. |
| Ice Rift | `2008.5 -16 589.1` | Look north over the gap, then descend below the ice ridge. |
| Ceiling cluster | `2004 5 681` | Lamps in the ceiling with crystals below them. |
| Icicles | `1946.25 -7.08 563.6` | Look east and slightly up at the ice above the ravine. |
| Ice cleft | `2021.5 -14.88 639.75` | Look north towards the dry ledge at `2021 -15 636`. Follow the crack down two steps. |

Fern Gardens has its own [design notes](design/fern-gardens). To see the
garden from the pictures, create a world with seed `20261228` and go to
`58 -7 -10` in spectator mode.

Mushroom Halls has [design notes](design/mushroom-halls) too. To see the hall
from the pictures, create a world with seed `21` and go to `-262 -18 1121` in
spectator mode. The moldy gallery ends at `-312 -22 1087`.

Hot Springs has [design notes](design/hot-springs) as well. To see the cave
from the pictures, create a world with seed `77` and go to `1040 33 703` in
spectator mode.

Brood Warrens has [design notes](design/brood-warrens) too. To see the hall
from the pictures, create a world with seed `318692349366415` and go to
`-1237 -36 3062` in spectator mode.

Crystal Caves has [design notes](design/crystal-caves) as well. For a violet cave,
create a world with seed `77` and go to `-240 2 -234` in spectator mode. The black
geode is at `-225 0 -225`. There is a honey cave at `380 1 -810` and a rose one at
`1523 12 -480`.

Hidden Oasis has [design notes](design/hidden-oasis) too. To see the oasis from the
pictures, create a world with seed `5` and go to `2148 -19 -2077` in spectator
mode. Look north-west. The funnels are around `2146 -14 -2010`.

For a controlled check, use `/give @s deepwild:echo_ice` and place it on
a thick stone wall. Leave one solid layer behind the ice. Compare a 2 × 2 × 2
air pocket, the same pocket filled with water and the wall filled with stone.
Tap again after each change.
