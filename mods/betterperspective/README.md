# ![Better Perspective](../../docs/banners/betterperspective.png)

A free third-person camera for Horizon. Install `betterperspective.hmod` on
the client for the camera. Handcrafted adds 3D models for held items.
Dynamics animates players in first and third person.

![Third-person view of a player drinking hot cocoa by the fireplace](../../docs/betterperspective.webp)

*Captured in Horizon with [Skyreach](../skyreach) and [Furniture & Decor](../furnitureanddecor).*

## Resource packs

Copy either ZIP or both into the client's `resourcepacks/` folder. Enable
them in **Options → Resource Packs** in either order. Changes take effect
when the game reloads resources. If you have an older Better Perspective,
replace its `.hmod` and rebuild native mods in the launcher first.

| Pack | What it adds | Requires |
| --- | --- | --- |
| Handcrafted (`handcrafted.zip`) | 36 vanilla foods and drinks in either hand, the dishes of [Food & Festivities](../foodandfestivities) and the rods, tackle and fish of [Angler](../angler). Inventory icons keep their original appearance. | No mods |
| Dynamics (`dynamics.zip`) | Hands, body motion, combat, tool use, meals and gestures. The client animates the items you already have. | Better Perspective |

With both packs active, food gets smaller with each bite, bottles empty
and portions lift off plates. The camera works with both packs disabled.
Install [Food & Festivities](../foodandfestivities) on the host and clients
for its extra meals and drinks.

## Camera and controls

- Press **F5** for third person. Rotate the camera with the mouse. Move
  with **WASD** or diagonal combinations, on foot or on a horse, camel, pig
  or strider. The player turns into the walk while the camera keeps its
  heading. The head follows the camera.
- The crosshair passes over the player's head. Attack, mine, place or use
  an item and the player turns to what it shows. The block outline marks
  that block. Eating and drinking leave the view free. The server still
  determines reach.
- Hold **Left Alt** for a temporary orbit from first person. Release to
  restore first person.
- Hold **Left Alt** and scroll to change the distance from 1.5 to 6 blocks.
  Scrolling alone selects hotbar slots. The camera pulls in near walls.
- With **Dynamics**, press **I** to inspect the held item.

Rebind both keys in Controls.

## Hands and body

Enable **Dynamics** for these movements.

Swords cut left, right and down in a chain, thrust from a sprint and cleave
from a fall. A click that comes too early waits for the next cut. Hold the
button on a block and the sword strikes at the pace of its cooldown. Axes
and other tools chop across and then straight down, maces slam, tridents
and spears jab and bare fists trade punches. Pickaxes, axes and shovels
each have their own strokes while a block breaks. The tool stays in the
picture and the camera holds still. Items are drawn and put away when the
slot changes, also next to the rods of [Angler](../angler) and the gear of
[Toys & Gadgets](../toysandgadgets), which those mods draw themselves.

Blocks, saddles, packs and boots are held by the side, so that the hand
doesn't cover them. Large modelled items shrink until they fit the hand.

A sword lands about a tenth of a second after the click and heavier weapons
a little later. A blow stops for a moment in its target and jars the hand. Moves flow into each other at the speed the
hand already has. A tool trails behind the fist and swings past when it
stops, a mace more than a sword.

Bows, crossbows, shields, spyglasses, brushes and raised tridents have poses
of their own. A bow springs back when the arrow leaves, a crossbow kicks and
the arm follows a thrown trident. A shield jolts when it stops a blow. A hit
you take shoves the hands away from where it came from.

Held items lag behind a turn of the view and answer steps, leaps and
landings. The hands stay back when you set off and swing on when you stop. A lantern hangs from the fist and swings. The arms pump in a run,
pull in turn through the water and reach up a ladder.

In third person the same moves reach the whole body. Elbows and knees bend,
the chest turns with a blow and a foot steps into it. Riders strike from
the saddle. Swimmers do the crawl and strike under water, and in a low
tunnel the body drags itself along on hands and knees. Rowers hold the oars
and follow their strokes. The body leans into a start and a turn and back to
stop. A hit bends the chest, and someone who stands still shifts their weight.

Other players move the same way for you, whether or not they have the mod.
The pose with an elytra is only for your own player. Sleeping and emotes
keep the game's poses.

## Settings

Open **Options → Mods → Better Perspective → Config**. Settings are saved
in `config/betterperspective/client.toml` after joining a world.
The last five settings take effect with **Dynamics** enabled.

| Setting | Default | Effect |
| --- | --- | --- |
| Free camera in third person | On | Off restores the game's camera |
| Crosshair in third person | On | Shows the crosshair of the free camera |
| Camera to the left or right | 0% | Moves the camera to a shoulder, up to 0.9 blocks |
| Camera sway | 35% | Varies roll and distance with time and speed. The center ray stays fixed. |
| Hand animations in first person | On | Off restores the game's hands |
| Body animations in third person | On | Off restores the game's poses |
| Weight of held items | 100% | How far items lag behind a turn or a blow |
| Camera kick on blows | 60% | Half as strong in third person |
| Food and drink animations | On | Hand and body motion of meals and gestures |

## Food and drinks

With both packs enabled, the player's own skin holds the food in first person. Snacks have three
bites. Drinks tilt and empty, bowls use both hands and the free hand
picks food off a plate. Timing follows the active item's use duration.
In third person the local player's head, arms and elbows follow the
meal. The held model stays whole in third person.

| First person | Third person |
| --- | --- |
| ![Both hands holding a bowl of borscht in the kitchen](../../docs/betterperspective-borscht.webp) | ![A player lifting a dumpling from a plate to their mouth](../../docs/betterperspective-pierogi.webp) |

Dynamics covers 43 vanilla items, 51 from Food & Festivities and all
29 edible [Angler](../angler) catches. Each catch keeps its shape
and markings through three bites.
Cake stays a placed block. Drinkable potions share a blue bottle in
first person and keep the game's tint in third person. Handcrafted supplies
the held models. A higher-priority pack
that replaces the same item definitions can override them.
Turning off food and drink animations leaves the 3D models in hand.

## Feeding and equipment

Use food on a compatible animal in [Friends & Foes](../friendsandfoes)
or [Snowbound](../snowbound) to hold it out. The food leaves the hand once
the arm is stretched. The hand also reaches out to catch a jellyfish or
glowing fish in a water bucket and to attach a glowing lure to a boat. A
harness, saddle or muskox pack goes on with both hands. A whistle or echo
horn lifts to the mouth. The hand lowers to place a sled, raptor egg or vine
rope and to release a bucketed creature.

Enable Dynamics and turn on food and drink animations for these gestures.
They follow the hand setting in first person and the body setting in third
person. Each gesture shows an attempt. The server still checks ownership,
distance and feeding cooldowns.

With [Trailbound](../trailbound) chalk scribbles on the wall, a signal
rocket is held up to the sky and a crystal stays raised while it charges.
In first person, either hand grips a backpack at the outer seam so the
front pockets stay in view.
No companion mod is required for the vanilla animations.

## Build and test

Use Minecraft 26.4.1 on Horizon nightly-2026-12-28-a397cae, Rust 1.99.1,
cargo-horizon-mod, Node.js 24+ and Python 3.9+. From the repository root run

```sh
tools/betterperspective pack
tools/betterperspective test
```

The pack command writes `dist/betterperspective.hmod`, `dist/handcrafted.zip`
and `dist/dynamics.zip`. Both commands check all three archives and
run the Rust tests. Use `tools/resourcepacks pack` and `tools/resourcepacks test`
to rebuild and check just the ZIPs with Node.js and Python.

Edit [clips.json](../../resourcepacks/clips.json) for tool and gesture
keyframes. The [generator](design/build.mjs) reads the shared food designs
and samples their motion curves into 61 poses per item. The mod reads
the animation data on resource reload and handles playback, movement and
arm poses. Changes to the data only require updating the ZIPs.
