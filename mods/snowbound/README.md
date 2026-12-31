# ![Snowbound](../../docs/banners/snowbound.png)

Ride a sled downhill, hitch four huskies to a dog sled or take a reindeer out with a saddle or sled. The host and all players need Snowbound for Minecraft 26.4.1 on Horizon `nightly-2026-12-28-a397cae`. It runs independently of Merry Christmas Craft and uses its own entity and item IDs. Existing animals in a Merry Christmas Craft world stay with that mod.

![A reindeer facing four huskies harnessed to a sled on a snowy shore](../../docs/snowbound.webp)

*Captured in Horizon with [Skyreach](../skyreach).*

Sleds, harnesses, saddles, dog food, the whistle and reindeer fur use 3D
models in either hand. Inventory slots keep their pixel icons. Install
[Better Perspective](../betterperspective#resource-packs) and enable Dynamics for hand motions when offering
food, fitting equipment, using the whistle and placing sleds.

## Raise a team

Look for animals on open snow in the Overworld or use the spawn eggs in Creative. The host can change how often they appear in [Essentials](../essentials#mob-spawning). Give meals at least 20 seconds apart until you see hearts.

| Animal | Meals to tame | Food for taming | Food for care |
| --- | --- | --- | --- |
| Husky | 4 | Dog food, bone, raw cod, raw salmon or any raw [Angler](../angler) fish | Dog food |
| Reindeer | 3 | Wheat or sweet berries | Sweet berries |

Craft four portions of dog food from a fish and wheat. Right-click a tamed animal with an empty hand to switch between following and staying. Adult reindeer also give fur every 5–8 minutes. Sneak to skip brushing an unsaddled reindeer. Use a bucket for milk.

Food heals an injured pet first. Feed two healthy adult pets of the same species and owner near each other to breed them. Unharness them first. Parents rest for five minutes. Young animals grow up in 20 minutes and each meal takes two minutes off the clock. Puppies and calves inherit a coat from one parent. Huskies come in black, grey, red, white, cream, chocolate and silver. Reindeer have chestnut, umber or frosty coats. All have a dark nose, including animals from older saves.

## Hitch and ride

- Use a sled item on the ground. Right-click the sled to ride.
- Combine a sled, a lead and an iron ingot to make a dog sled. With four tame adult huskies nearby, use one harness per dog within eight blocks of the sled. Each harness takes leather, string and red wool.
- To hitch a tame adult reindeer, lead it to a regular sled and right-click the sled. To ride the reindeer alone, equip it with a saddle made from a regular saddle and spruce planks.
- Press **W** to accelerate, **A/D** to turn, **S** to slow down and reverse, **Space** to brake and **Shift** to get off. On a saddle, look where you want to go and hold then release **Space** to jump.
- Use the whistle while riding to head back towards the start of the ride. Steering or braking takes control again. On foot the whistle calls your last harnessed or driven dog team while loaded in the same dimension. Leave space for the team to turn.
- Sneak and right-click an empty sled to unhitch the team, then again to pack up. With a chest attached, sneaking opens storage instead. The pack saddle has storage too. Shears remove a saddle.

The animals run in formation. The visible chain links and reins sag and swing under acceleration, braking and steering. The sled and its team share one movement simulation.

## Build and test

Install Node.js 24 or later, Rust 1.99.1 and the Horizon mod SDK tools for the pinned nightly. From the repository root, run the following commands. The first build fetches the SDK and checks the package.

```sh
node --test mods/snowbound/design/held.test.mjs
tools/snowbound pack
tools/snowbound test
```

Copy `dist/snowbound.hmod` into the instance's `horizon-native-mods` directory and enable it in the launcher. Set `SNOWBOUND_RIDE_LOG=1` when launching a test client to log input, speed, terrain offsets and collisions.

For a ride regression check, place a sled on flat snow two blocks ahead, board it, then accelerate over snow, packed ice and snow layers. The seat should stay at the original sled position while boarding. On flat ground at steady speed, motion should be continuous between game ticks. Repeat after saving and reloading with a harnessed team.
