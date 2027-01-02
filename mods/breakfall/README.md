# ![Breakfall](../../docs/banners/breakfall.png)

One swing can fell a tree, split a vein or harvest a patch of ripe crops. **Sneak to break just one block.**

## Install

Build from the [repository root](../../README.md#build-from-source) and install `dist/breakfall.hmod` on the dedicated server or the computer hosting the world. Joining players see the falling blocks and use the menu without installing anything.

```sh
tools/breakfall pack
tools/breakfall test
```

**Upgrading Essentials** — TreeCapitator and CropCapitator moved here. Install the current builds of **both** mods to keep those tools and the existing access rules. An older Essentials still handles its own tree and crop harvesting and cannot supply permissions to Breakfall.

## Choose your tools

Run `/breakfall` and click a tool to switch it on or off. All three start on. The menu saves your choices with your player in this world, including the language. Choose **Polski** or use `/breakfall lang pl`. Return to English with `/breakfall lang en`.

| Tool | What to break | Command | Essentials permission |
| --- | --- | --- | --- |
| Pickaxe | One ore block with a pickaxe that can harvest it | `/breakfall veins on` | `veinminer` |
| Axe | A vertical log in the trunk of a tree | `/breakfall trees on` | `treecapitator` |
| Hoe | A ripe crop | `/breakfall crops on` | `cropcapitator` |

Replace `on` with `off` to turn a tool off. Creative and spectator modes skip all three. Each extra break runs through the player's usual block checks, loot, enchantments, experience and tool wear. A blocked break or broken tool stops the job. Blocks already broken stay harvested.

### VeinMiner

Cracks spread from the first hit. Heavy chunks come loose through the open faces of the vein. They tumble past walls and split on landing, throwing off smaller fragments and a puff of dust. The next wave advances from blocks you successfully mined. Crouch or switch slots to stop it.

- Faces, edges and corners connect. Stone and deepslate variants of the same ore connect for coal, copper, iron, gold, redstone, lapis, diamond and emerald. Nether quartz, Nether gold and ancient debris each form separate veins.
- A vein includes at most 64 blocks counting the first hit, up to eight blocks away on each axis. At most five extra blocks break per tick. Ordinary stone, storage blocks and raw metal blocks stay in place.

### TreeCapitator

Cut the lowest log to fell the whole tree. Cut higher to leave a stump. For example, cutting the third log leaves the bottom two in place, including all four columns of a 2×2 trunk. Only the cut log and connected wood at or above the cut use axe durability.

Stand on the side opposite the intended fall. The tree tips away along the nearest cardinal direction. The trunk and branches rotate together around the cut. Their mass distribution determines the acceleration. The trunk brushes through natural foliage and rebounds against solid terrain. Leaves scatter on contact and the remaining crown breaks apart before the logs disappear.

**Keep clear of the trunk.** Falling logs can crush mobs and players, including the woodcutter. A faster hit deals more damage, up to seven hearts before protection, and pins the target with Slowness VII for 0.7 seconds. A tree can hit each target once. Leaves do no damage. Hits on other players respect PvP and team rules.

Breakfall checks for soil, matching natural leaves and a connected trunk, including 2×2 trunks and stumps below the cut. The scan stops at 192 logs, 40 blocks high or six blocks to either side. It follows up to 768 natural leaves within six connected steps from the wood. Where two crowns touch, leaves closer to a surviving trunk of the same species stay with it. Ties also stay standing. Player-placed leaves stay in place. Sneak near builds that share logs with a tree.

Drops appear at the original blocks. The moving tree and ore fragments are temporary displays. They collide with terrain, leave structures intact and produce no extra block loot. Ore fragments are harmless. Each dimension can show up to 512 tree blocks and 64 pieces of ore debris at once, including up to 16 intact chunks.

### CropCapitator

A hoe harvests mature wheat, carrots, potatoes, beetroot and nether wart in a 5×5 square centred on the first plant at the same height. It also takes the pineapples, sunflowers, corn, cabbage and rice of [Food & Festivities](../foodandfestivities), but not its tomatoes and strawberries, which bear again when you pick them. On tall plants either half will do. Younger plants stay in place. Replant by hand.

## Host controls

Breakfall works alone. With [Essentials](../essentials), open **Access** under `/essentials admin` to set the permissions above for a role or player. For example, run `/essentials access role player veinminer deny` and confirm with **Apply**. The personal menu shows the host restriction. Use `reset` to inherit again.

Extra harvesting pauses during Lifeline rescues, Trailbound crystal charges and Snowbound rides, and in the private encounters of He Knocks Twice.
