# ![Essentials](../../docs/banners/essentials.png)

Essentials gives a world host control over travel, sleep, dimension access, mob spawning and inventory recovery. Settings belong to the current world. The server checks permissions again when an action takes effect.

## Install and start

Build from the [repository root](../../README.md#build-from-source) with the pinned Horizon CLI.

```sh
tools/essentials pack
tools/essentials test
```

Install `dist/essentials.hmod` on your dedicated server or in the instance hosting single player or LAN. Joining players can use the built-in dialogs without installing Essentials. Other mods keep their own installation requirements.

- Run `/essentials help` to see your commands, delays and limits. `/qol` is a short name for `/essentials`.
- Switch your messages and menu labels with `/essentials lang pl` or `/essentials lang en`. English is the default. Command names and setting keys stay the same.
- As the owner or an administrator, open `/essentials admin`. Choose **Sleep**, enter `30%`, review the change and press **Apply**. With five eligible players, two now need to sleep. Reopen the panel to inspect the live value.

If dialogs are unavailable, follow the equivalent commands in chat. At the dedicated server console, omit the leading slash. Each preview supplies an `essentials apply <token>` command valid for that actor for 60 seconds. A new preview replaces the previous one. Use `essentials apply cancel` to discard it. A conflicting settings edit requires a fresh preview.

## Harvesting

- **TreeCapitator** follows the trunk and connected branches when you break a vertical log with an axe. It checks for soil below the trunk and natural leaves of the right species. This includes giant trunks and a stump below your cut. Scans stop at 192 logs, 40 blocks high or six blocks to either side. Leaves decay normally.
- **CropCapitator** harvests mature wheat, carrots, potatoes, beetroot and nether wart within a 5×5 square at the same height when you break a ripe plant with a hoe. It leaves younger plants alone. Replant by hand.

Sneak to break a single block. Both features skip creative mode and use your normal drops, tool wear and block permissions. They stop if the tool breaks or another mod blocks the break. Sneak near buildings that share logs with a tree.

## Sorting and quick transfers

Open your inventory, a chest, double chest, barrel, shulker box or Trailbound backpack. With an **empty cursor**, right-click outside the window to open **Storage**. This uses a server dialog and requires no client add-on.

| Action | Shortcut |
| --- | --- |
| Sort the main 27 inventory slots, including while a chest is open | Hover over hotbar slot 1 and press **1**, or run `/qol sort` in chat |
| Sort only the open container | Hover over hotbar slot 2 and press **2** |
| Open Storage from chat | `/qol storage` |

Sorting groups items by item ID and combines stacks that have identical components and damage. Armor, hotbar, crafting slots and offhand keep their layout.

Choose a direction such as **Worn pack → Open storage**, then **Move all** or **Move matching**. Matching moves only items with the same properties as items already in the destination. Both modes top up existing stacks first and leave excess at the source. If you have no worn Trailbound pack, select a shulker box in the hotbar before opening the chest to use it as a second container. You can also sort a pack or box separately. Pack filters still apply.

Storage reads the live slots on the server when you act. Each operation runs in one transaction. Closing or replacing a container invalidates its dialog. Put down any stack on the cursor before trying again.

Hosts can grant or deny `treecapitator`, `cropcapitator` and `storage` in **Access**. All three are available to players by default.

## Travel

| Commands | Behavior |
| --- | --- |
| `/sethome [name]`, `/home [name]`, `/homes`, `/delhome <name>` | Three private homes per player by default. Omit the name to use `default`. Overwriting and deleting need confirmation. |
| `/spawn`, `/setspawn` | Travel to the world spawn or the host's separate Overworld destination. Respawn anchors, beds and sleeping bags keep their usual behavior. |
| `/tpa <player>`, `/tpahere <player>` | Ask to visit a player or invite them to you. The prompt shows who will move. One outgoing request may be pending. |
| `/tpaccept [sender]`, `/tpdeny [sender]`, `/tpcancel`, `/tptoggle` | Accept once, decline, cancel your outgoing request or mute incoming requests. Specify the sender when multiple requests are waiting. |
| `/essentials tp <player>`, `/essentials tp <player> <target>`, `/essentials tp <player> <x> <y> <z>` | Travel to a player or move a player to another player or absolute coordinates in their current dimension. |
| `/tphere <player>`, `/essentials tphere <player>` | Bring someone to your position with direct teleport permission. |
| `/setwarp <name>`, `/delwarp <name>`, `/warp <name>`, `/warps` | Optional public destinations. Enable the individual commands you want. |
| `/back`, `/afk` | Optional return to the start of the last successful Essentials trip and temporary exclusion from the sleep count. Moving ends AFK. |

Use 1–24 ASCII letters, digits, underscores or hyphens for home names, warp names and backup labels. Names are case-insensitive. Direct teleports are initially reserved for admins. Moving someone else also requires `move_others`.

Travel normally takes three seconds. Movement or damage cancels the countdown. Essentials checks the border and looks for solid ground with two blocks of clear space nearby. On snow-covered ground it measures clearance from where your feet rest on the snow layers. Powder snow is unsafe. Essentials waits up to ten seconds for terrain and charges the 30-second cooldown only after observing arrival. Direct admin teleports default to zero delay and cooldown. Homes and requests start in the same dimension. Spawn and direct travel can cross dimensions.

**New worlds with Trailbound.** When Essentials first creates settings with Trailbound installed, `/home` has a 600-second cooldown. Only admins can send `/tpa` and `/tpahere` requests by default. Everyone can still respond. Use the Travel and Access panels to change these rules. Installing or removing a mod later keeps your saved settings.

To apply the same rules to an existing world, preview and confirm each command separately. Individual player overrides still take priority.

```text
/essentials config home.cooldown 600
/essentials access role player tpa deny
/essentials access role player tpahere deny
/essentials access role moderator tpa deny
/essentials access role moderator tpahere deny
```

**Vanilla commands.** By default, Minecraft handles `/tp` and `/teleport`. A dedicated server can enable `takeover` to replace both with Essentials syntax. Review existing command blocks, functions and automation first. Essentials accepts player names and absolute coordinates. It rejects selectors, relative coordinates, command blocks, function sources and player impersonation through `execute as`. LAN and single player keep vanilla commands. Dimension rules apply separately to player entry.

## Live settings

Use **Travel**, **Sleep**, **Dimensions**, **Mobs** and **Inventory** in the panel or run `/essentials config <key> [value]`. Omit the value to read a setting. Review and apply each edit before the next.

| Key | Values and defaults |
| --- | --- |
| `sleep` | `vanilla`, a fixed count from 1 to 65535, or `1%` through `100%`. Percentages round up. The fixed count is capped at the eligible population. |
| `nether`, `end` | `open` by default, `restricted` for players with the matching permission, or `closed`. |
| `homes_limit`, `ttl` | 1–100 homes, initially 3. Requests last 5–600 seconds, initially 60. |
| `<command>.enabled` | `on` or `off`. Warp commands, `back` and `afk` start off. |
| `<action>.delay`, `<action>.cooldown` | 0–300 and 0–86400 seconds respectively. |
| `<action>.cross`, `<action>.movement`, `<action>.damage` | Allow dimension changes, cancel on movement or cancel on damage. Each accepts `on` or `off`. |
| `mob.<name>`, `mobs.<group>` | `off`, `on` or a rate from `0%` to `400%`, initially `100%`. See [Mob spawning](#mob-spawning). |
| `takeover` | `off` by default. Dedicated servers can opt into replacing vanilla teleport commands. |
| `copies`, `interval` | Keep 1–100 normal copies per player, initially 10. Set 1–1440 minutes at 20 TPS for scheduled copies. Zero disables scheduling and is the default. |

Actions are `home`, `spawn`, `tpa`, `tpahere`, `tp`, `tphere`, `warp` and `back`. For example, `/essentials config home.delay 5` changes the countdown for homes. Direct teleport settings cover Essentials commands and any roots taken over on a dedicated server.

The sleep count follows Horizon's eligible players in each level. Spectators do not raise it. A vanilla `players_sleeping_percentage` above 100 disables night skipping entirely. The panel offers a separate confirmation to set that game rule to 100. The equivalent command is `/essentials config sleep_enable on`.

Closing a dimension preserves its terrain, portals and homes. The preview shows the number of people returning to the Overworld and the proposed landing point. Changes to that group or position invalidate the preview. Entry checks also cover portals, spectator travel, login and respawn. Exits remain available. An occupied dimension without a safe return point needs a safe spawn before closure. If the destination later becomes unsafe, a player who cannot be returned may be disconnected until the host fixes it.

## Mob spawning

Open **Mobs** in `/essentials admin` to turn a mob off or change how often it appears. Pick a group and then a mob, or type a name such as `polar bear`. The same settings work as commands. Apply each preview before the next.

```text
/essentials config mob.creeper off
/essentials config mob.friendsandfoes:penguin 200%
/essentials config mobs.monster 50%
```

- Vanilla groups are `monster`, `creature`, `ambient`, `axolotls`, `underground_water_creature`, `water_creature` and `water_ambient`. Each installed mod with its own mobs is one more group, for example `mobs.friendsandfoes`.
- A vanilla group's rate scales how many of its mobs the world holds at once. A mob's own rate changes how often it is chosen. Its place can go to another mob of the group, so lower the group to have fewer mobs in total.
- Both rates multiply. A mob at `50%` in a mod at `50%` appears a quarter as often. The combined rate stops at `400%`.
- Rates also cover patrols, sieges, phantoms and wandering traders. Spawner blocks stop only for a mob that is `off` itself. Its group and other rates leave them alone.
- Spawn eggs, `/summon`, breeding, raids and trial spawners always work. Mobs already in the world stay.
- New chunks come with fewer animals below `100%`, but never with extra ones.
- Bosses, golems, villagers and mobs that only an event or a structure brings are not on the list.

Rates for the animals of [Friends & Foes](../friendsandfoes), [Angler](../angler), [Deepwild](../deepwild) and [Snowbound](../snowbound) need versions of these mods built together with Essentials. They still keep their distance from each other, so a high rate refills an area sooner and does not crowd it.

## Permissions and history

The **Access** panel accepts a player's current name or UUID. The three roles are `player`, `moderator` and `admin`. Moderators begin with player rights. Single-player owners and operators at level 3 or higher start as admins. The host, level 4 operators and the dedicated console retain configuration and access recovery.

A disabled command stays disabled. Otherwise, a per-player override takes priority over a role override, followed by the default. Use `reset` to inherit again. Each command has a permission matching its name. Additional permissions are `move_others`, `nether`, `end`, `bypass`, `config`, `access`, `inspect`, `save`, `restore` and `history`. Admins have these by default except `bypass`, which allows entry even when a dimension is closed. Grant `access` only to trusted administrators.

To give a moderator inspection rights without granting inventory restoration, run each line and apply the preview before continuing.

```text
/essentials access assign Alex moderator
/essentials access role moderator inspect allow
/essentials access player Alex restore deny
```

- `/essentials access player Alex` shows effective rights and their sources. `/essentials access assign Alex reset` restores the automatic role.
- `/essentials history` shows the last 20 settings changes. Inspect the state before an edit with `/essentials history <revision>`. The host, level 4 operators or console can preview a rollback with `/essentials history <revision> restore`. This restores the whole settings revision, including warps and assignments.
- `/essentials history activity` shows recent inventory actions and sleep game rule edits. Restoring a settings revision leaves the vanilla game rule and player data untouched.

## Inventory recovery

1. Save a manual copy with `/essentials inv save Alex before_event`. The label is optional.
2. Run `/essentials inv list Alex`, then `/essentials inv preview Alex 3` using the selected copy number.
3. Check changed and cleared slots. Check storage and unloaded graves for items already moved elsewhere.
4. Use `/essentials inv restore Alex 3` and confirm. Restoring requires both `inspect` and `restore`. A changed inventory invalidates the preview.
5. The result names a separate recovery copy. Restore that number to undo the last replacement. Each successful backup before a restore replaces the previous undo copy.

The target must be online and alive with containers closed and an empty cursor. A restore replaces all 41 standard slots together, including the hotbar, armor, offhand and empty slots. Missing items, unreadable components and malformed container contents stop the operation. Failed slot writes roll back together. Ender chest contents, experience, mod equipment and progression data stay separate. Scheduled backups skip busy and unchanged inventories. Death never triggers automatic recovery.

## Other HorizonMods

Open **Integrations** for installed mod IDs. Build and install matching versions of the participating mods for their activity signals. Essentials also works alone.

| Mod | Interaction |
| --- | --- |
| [Lifeline](../lifeline) | Travel and inventory actions wait for a rescue to finish. A body with gear blocks its owner's inventory restore even after chunk unload or a restart. Bodies from older saves enter the index when first loaded after the update. Check older graves and items other players took before restoring. |
| [Trailbound](../trailbound) | A crystal charge blocks concurrent Essentials travel and inventory operations. TPA leaves Meeting Crystal grants and costs untouched. Standard slots preserve backpack components. |
| [Wardrobe](../wardrobe) | Preview shows equipped item IDs. Essentials leaves clothing and Trailbound's worn pack in their own slots and refuses to recreate an extra item of a worn type. |
| [Snowbound](../snowbound) | Dismount before travel or inventory recovery. Active drivers keep their sled and team together. [Mob rates](#mob-spawning) cover huskies and reindeer. |
| [Friends & Foes](../friendsandfoes), [Angler](../angler), [Deepwild](../deepwild) | [Mob rates](#mob-spawning) cover their natural encounters. |
| [He Knocks Twice](../heknockstwice) | Private escape realms cannot be used as homes, warps or Essentials travel destinations. Finish the encounter before travelling or restoring inventory. |

World data lives in `<world>/essentials/`. Back up this directory with the rest of the world. `settings.json` contains current rules and previous revisions. `players/` and `inventory/` use player UUIDs. `activity.json` retains up to 200 activity records. Stop the server before editing these files directly.
