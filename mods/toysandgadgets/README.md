# ![Toys & Gadgets](../../docs/banners/toysandgadgets.png)

![A player banking away under the glider at dawn, above a workshop with the musket, both grappling hooks, the snow launcher and the sonar, slime boots on a slime pad and ice skates on a small rink](../../docs/toysandgadgets-workshop.webp)

*All eight gadgets in game, with the [Skyreach](../skyreach) shaders and ray tracing on.*

Eight craftable items for Horizon 26.4.1. Install the mod on both the host and the players' clients.
The first-person models animate on their own. Install [Better Perspective](../betterperspective#resource-packs)
and enable Dynamics for hands using the player's skin and third-person arm movements.

![The musket on its own on the left and with Better Perspective on the right](../../docs/toysandgadgets.webp)

## Controls

Use the main hand for tools. In Creative, look for the **Toys & Gadgets** tab.

| Item | How to use it |
| --- | --- |
| Grappling Hook | Right-click to cast up to 24 blocks. Hold to reel at up to 10 blocks/s. |
| Chain Grappling Hook | Cast up to 40 blocks and reel at up to 13 blocks/s. The chain stretches less. |
| Snow Launcher | Hold right-click to fire snowballs from your inventory. A direct hit deals 3 damage. The splash slows nearby mobs for 3 seconds. |
| Glider | Right-click on the ground to equip, then press jump while falling with two blocks of clearance. Look to steer, hold back to brake and sneak to fold. A handheld glider still opens and closes with right-click in midair. |
| Handheld Sonar | Right-click for a 10-second scan through walls within 48 blocks. It recharges in one minute. |
| Ice Skates | Push off with W and release it to glide. Carve turns with A and D and brake sideways with S. Walking on ordinary ground is 25% slower. |
| Slime Boots | Bounce on landing and prevent fall damage. Hold sneak to land without bouncing. |
| Musket | Right-click to fire. Each shot uses one gunpowder and one iron nugget in Survival. Reloading takes about two seconds. |

With either hook, sneak to let out the line. Attack to release or jump while suspended to launch.
Steer with the movement keys, push against a swing to brake or release the keys to settle.
Reeling pulls small mobs and other players towards you. A Warden anchors the rope.
With a glider on your back, release jump after launching and press it again as you fall.
Changing hotbar items leaves the glider open. Landing folds it.

The glider shares the back slot with [Trailbound](../trailbound) packs and
[Wardrobe](../wardrobe) accessories. Equipping one returns the old item to your hand.
Toys & Gadgets supplies the slot when installed alone.

Sneak with either weapon to aim. Creative players can shoot without ammunition.

Right-click a shelf, or a weapon rack or display stand from
[Furniture & Decor](../furnitureanddecor), to put a tool on show instead of using it.

![Equipped 3D ice skates and slime boots](../../docs/toysandgadgets-boots.webp)

## Build and test

Use Node.js 24+ and the [pinned Horizon tools](../../README.md#build-from-source).
Run these commands from the repository root.

```sh
tools/toysandgadgets pack
tools/toysandgadgets test
```

Both commands test the models and physics and check the native package.
The pack command writes `dist/toysandgadgets.hmod`.

The six handheld tools, their textures and sound effects come from MerryChristmasCraft.
The wearable models and inventory pairs share the geometry in `design/boots.mjs`.
The repository includes all inputs. To refresh the imported assets from a local checkout,
run `node design/import.mjs /path/to/merrychristmascraft` from this module's directory.
