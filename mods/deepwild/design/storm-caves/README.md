# Storm Caves

Narrow caves under deserts and badlands. Lightning struck the sand above them, and the glass that it left brings the day down.

This page is about the design. The [Deepwild README](../../README.md#storm-caves) explains how to play with it.

`export.mjs` draws the glass and writes it into the mod, with all blocks, items, models and loot. `tools/deepwild` runs it before every build. Edit the scripts, not the files they write.

| Script | Draws |
| --- | --- |
| `palette.mjs` | Glass, crust and the kinds of rock, from shadow to light, and the colour of daylight for every hour |
| `fulgurite.mjs` | The tube and its open ends |
| `veins.mjs` | The glass in rock: cracks and glass for every way to join four sides, each in several drawings |
| `flora.mjs` | The Storm Flower, the Living Stones, the day lamp, the sconce and the bottle |
| `mirrors.mjs` | Mirrors, the light catcher and the sender |
| `frizzle.mjs`, `hermit.mjs`, `sandman.mjs` | Animals, with their clips, loot and spawn eggs. `hermit.mjs` also draws the two patterns for pots. |
| `film.mjs` | Nothing. It writes what the three above draw into the mod and into `dist/storm-caves`. |

## The network

`mod/src/storm/plan.rs` draws the caves from the seed of the world, without the game. Every chunk can ask for its part, in any order.

- **Passages.** Knots lie on a loose grid, and most neighbours are joined. Nothing is steeper than a player can walk. There are no rooms: a passage only gets wider where others meet it.
- **Slots.** A few passages climb up to the desert and end in a crack in the ground.
- **Bolts.** Glass goes straight down from the surface and through the roof. One or two tubes stand out of the sand, so a player can find the cave from above. The lowest one hangs from the ceiling and throws the light on the floor.
- **Veins.** From every bolt, glass runs along walls and ceilings and splits into twigs. It looks for its way around corners, so it never crosses the air. Where water or another cave cut the rock away, the vein brings its own.
- **Dark branches.** Many passages have no glass at all. The light at the next corner is what leads on.

`caves.rs` carves it. Caves keep away from water, sand over a passage turns to sandstone so that it does not fall, and the floor is sand. The step is `raw_generation`, so ores and plants come after it.

## The light

`light.rs` walks along the glass from every tube that touches the open sky. Only the open ends are lamps. The glass in the rock shines by itself but gives no light, or a shader pack would take the whole wall for a lamp.

The beat is in the pictures, so it costs the server nothing. Four pictures are a quarter of a beat apart, and every second block of a vein takes the next one.

The day lamp looks at the glass every five seconds. Crops cannot wait that long when it gets dark, so the glass itself lights the lamp under its open end, before its own light goes down.

## The storm

`sky.rs` makes the lightning, for the game has none where it never rains. What a player meets is a strike every 25 seconds or so. Six out of ten hit glass that stands out of the sand, or nobody in the caves would notice the storm.

`flash.rs` is the flash. It runs four blocks in a tick, every block stays white for five ticks, and then it gets its old place in the beat back. Glass that was saved in the middle of a flash is mended when its chunk loads. In the rock only ends and forks give light, one block in nine, and only for that quarter of a second. Four strikes in five seconds took the server 0.4 ms more for each tick.

Lightning out of a bottle leaves no charge. Otherwise one bottle would fill six.

## The beams

`beam.rs` follows the light from a mirror or a sender, one block after another, until something stops it. The way is kept, and it is followed again only when a block on it changes, when the light changes, and every five seconds to be sure. A beam is made of blocks, like the light that falls from an open end. That is why the game itself says when something is put in its way, and why it costs nothing to look at.

- **What changes is written once.** At most 640 blocks change in a tick, whatever happens. Ten senders with beams of 160 blocks took the server 0.1 ms for each tick, and 0.3 ms when all of them went on and off every second.
- **The signal is faster than the picture.** A beam stays in sight for half a second after its signal has gone. A quick redstone clock reaches the catcher in full and the beam isn't drawn again.
- **What nobody saw.** A source may go while its chunk isn't there. A catcher in the light and every block of a beam look from time to time whether they still have one, and leave it alone as long as the way there isn't loaded.

The cards of a beam end in its middle. Cards that cross hide parts of each other, and a beam along the ground shows that as a star at every block. None of them lies along another axis of the world, so a shader pack can tell from a card which way the beam goes.

## Plants and animals

`plants.rs` lets a plant look at the weather every two or three seconds. It asks for the weather of the whole world, so a plant under a hundred blocks of rock knows it too.

`herd.rs` keeps what an animal is doing, by its number in the world. Each step works on a copy, so nothing is locked while it talks to the game. What the animals wear and which clip they play is kept with the entity, so a statue is still a statue when the chunk comes back.

- **Settling.** Every four seconds one kind in turn looks for a place in the passages near a player. Nobody settles in open caves beside them.
- **The Frizzle** turns on light for 30 seconds. It uses the same walk along the glass as daylight does. The sun always wins over a spark, and a spark can't be bottled, or a Frizzle would be a well of lightning.
- **The Hermit** gets a real decorated pot of the game. The old one is a real one too, so it can be picked up, filled and broken like any other.
- **The Sandman** asks for the light where it wants to step, not where it stands. It is the reason to bring torches, and light is what these caves are about.

Twenty of any kind in one room cost the server as much as twenty pigs.

## The pictures

All drawings of veins lie on sheets of 64 × 64 pixels. The game gives every picture of a block as much room as the largest one, so one larger sheet would double the memory for all blocks.

## Rebuild and preview

Run these commands at the repository root with Node.js 24 or later.

```sh
node mods/deepwild/design/storm-caves/export.mjs
GAME=/path/to/assets/minecraft node mods/deepwild/design/storm-caves/view/build.mjs
```

The last one writes `dist/storm-caves/preview.html`, a page that opens in any browser with WebGL 2. `GAME` is the folder with the textures of the game, which are not part of this repository.
