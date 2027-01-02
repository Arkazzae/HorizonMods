# ![Trailbound](../../docs/banners/trailbound.png)

Leave directions at a fork, draw on the ceiling of a cave and set up camp
with a temporary respawn point. Trailbound adds 15 craftable items for
Horizon 26.4.1. Install it on the host and every client.

Collect leather to discover packs in the crafting table's recipe book.
White wool unlocks sleeping bags and quilts. Turn off the craftable-only
filter to see what else each recipe needs.

![A caver's backpack and lantern beneath a chalk map, with a campfire beside the trail](../../docs/trailbound-skyreach.webp)

*Captured with [Skyreach](../skyreach) at a mountain campsite.*

## Mark a trail

Craft chalk with calcite and paper. One stick draws in white, red, yellow,
green and blue. Add a glow ink sac to the recipe for glow chalk. Aim at any
solid face, including the ground and ceiling, a Trailbound signpost or a wall
arrow.

| Control | Action |
| --- | --- |
| Right-click with chalk | Place an arrow, then cycle through eight symbols on that surface |
| Sneak and right-click with chalk | Open the current drawing |
| Click a color above the drawing | Draw in that color from now on |
| Left drag / right drag | Draw / erase |
| Ctrl + Z / Ctrl + Shift + Z | Undo / redo a stroke (Command also works on macOS) |
| Backspace or Delete | Clear the drawing |
| Done or Enter | Save the drawing, or restore the original surface if the drawing is empty |
| Escape | Discard changes |

New chalk is white. The color you picked last stays on the stick when you
save, so its icon changes and a regular right-click uses that color too. To
change only the color, pick one and click Done without drawing. You can mix
all the colors in one drawing. Carry both kinds of chalk to add glowing
strokes to it. A regular right-click in the world replaces the drawing with
a preset.

Each stick lasts 32 uses in Survival. A preset costs one use. Saving a
drawing costs one use of chalk, however many strokes and colors you drew,
and one use of glow chalk if you drew with it too. Erasing, cancelling and saving an unchanged drawing cost nothing.

The editor previews signs on the same stripped spruce texture you see
in the world. Other blocks use stone in the preview and keep their own
texture under the chalk when you save.

Chalk fades at the outside edges of a drawing. Touching colors meet
without a gap. Ordinary chalk dims at night and in caves. Glow chalk
stays bright in the dark.

In **Options → Mods → Trailbound → Config**, choose **Soft edges** (the
default), **Smooth** or **Grainy** under **Chalk stroke**. The editor
previews your choice. Adjust **Chalk opacity** from 50% to 100%
(default 85%). You can also set the stroke width
(1–3 pixels), resize the preview, show a grid or hide the mouse hints.
These settings affect your view of new and existing drawings. Other players
can choose their own settings.

![The five colors of chalk and glow chalk above a drawing of mountains, pines and a stream on a sign](../../docs/trailbound-chalk.webp)

Each face holds a separate drawing. Blocks use a 32 × 32 grid, wooden
signposts use 48 × 30 and wall arrows use 36 × 30. The host checks the
surface, reach, previous drawing and the chalk you hold when you save.
You only need to carry the kind of chalk you add. Each chunk holds
up to 64 marks. Removing the supporting block clears its marks. Floor and
ceiling designs follow the direction you face when you draw them.

![A red warning on a mine wall and chalk arrows on the floor and ceiling pointing to the tracks](../../docs/trailbound-mine.webp)

### Signposts, arrows and markers

| To make | Combine | Then |
| --- | --- | --- |
| Signpost | Spruce sign and stick | Right-click it with an empty hand to choose one of 11 pictures, such as a village, a mine or a harbour, and whether it points left or right |
| Left Arrow | Arrow, then a spruce sign to its right | Hang it on a wall |
| Right Arrow | Spruce sign, then an arrow to its right | Hang it on a wall |
| 4 Trail Markers | Spruce log and white wool | Right-click one with any of the 16 dyes to color its band |
| Milestone | 2 stone and black dye | Right-click it with an empty hand to change its number from one to nine |

You can change a picture or a color as often as you like. A picture is free.
A color uses up one dye in Survival. Choosing a picture clears a chalk
drawing from the signpost. A drawing turns along with its board. A broken
signpost or marker drops blank.

### Drawing together

Other players see a mark as soon as you save it. They can add their own
strokes with a different color. If someone else saves first, reopen the
drawing to work on their latest version. Marks stay in the world after
players leave and the host restarts.

![A player with a caver's backpack looks at chalk arrows and a cross beside a mine entrance](../../docs/trailbound-multiplayer.webp)

## Return Crystal

Craft a Return Crystal with two amethyst shards, one Ender Pearl and a gold
ingot. Right-click a Trailbound signpost or wall arrow to save it and make
it your current destination. Each crystal keeps its own list. Clicking the
same sign again selects it without adding a duplicate.

**Sneak and right-click in the air** to open the list. Click the **icon**
or the **feather** beside a sign to edit its name and icon. The changes
belong to this crystal. Other crystals and the sign in the world stay
unchanged.

![Iron, diamond and gold icons distinguish three mines on one Return Crystal](../../docs/trailbound-return-list.webp)

Choose one of ten resource icons. For example, give *Old Shaft* a diamond
and *Gold Ravine* a gold ingot. You can change the icon without renaming
the sign. Picking an icon costs no items.

![Editing Old Shaft with the diamond selected in the icon row](../../docs/trailbound-rename.webp)

Type up to 32 characters for the name. To restore the defaults, pick the
first icon or clear the name field. Press **Enter** or click **Save** to
keep your changes, or press **Esc** to cancel. Hover over a custom name
in the list to see the full text and the original sign type.

Click **Select** to switch destinations for free, then close the list
with **Done** or **Esc**. The crystal's tooltip shows the selected name
and coordinates.

Use the mouse wheel or page buttons for longer lists. To forget a sign,
click **×** and confirm with **Delete**. Removing the selected sign leaves
the crystal without a destination until you choose another one.

Right-click in the air and keep the crystal in hand for three seconds.
You arrive beside the sign facing it. Switch items to cancel. The sign
must still be there, in the same dimension, with room to stand nearby.

- In Survival, a successful return consumes an ordinary crystal and its list.
- Enchant the crystal with **Bond** at an enchanting table to keep it.
  Each successful return then uses one Ender Pearl from your inventory.
- A cancelled or failed return costs nothing. Creative players travel for free.

The list, names, icons and selection survive reconnects and world restarts.
Crystals from older worlds start with their original sign selected.

![A player arrives at a hand-drawn mountain sign with an enchanted Return Crystal](../../docs/trailbound-crystal.webp)

## Meeting Crystal

Combine 2 Amethyst Shards, 2 Ender Pearls and 1 × Prismarine Crystals in
any order. You can reuse the Meeting Crystal without enchanting it.

1. Sneak and right-click a nearby player. Stay close and keep the crystal
   in hand while they answer.
2. They have one minute to click **Accept** or **Decline** in chat or in
   the permissions screen. Accepting lets you visit them again. To travel
   both ways, each player needs a crystal and permission from the other.
3. Right-click and keep the linked crystal in hand for three seconds.
   You arrive beside your friend at their current location. Both players
   must be online in the same dimension with space to land safely.

The crystal pulses in your hand while your friend hears a single chime.
On arrival the crystal spins up in a burst of sparks. Each successful
visit costs two Ender Pearls in Survival. Creative travel is free.

Wait 60 seconds between visits. All your Meeting Crystals share the wait.
Trying again shows the time left. Switch items to cancel, or have your
friend revoke access during the countdown. Failed and cancelled visits
cost no pearls and start no wait.

![A player receives a Meeting Crystal request with Accept and Decline buttons in LAN chat](../../docs/trailbound-meeting.webp)

### Teleport permissions

Hold any Meeting Crystal, aim into the air and **sneak + right-click**.
The **My visitors** tab shows who can teleport to you. New requests
appear at the top with a countdown. Click **Accept** or **Decline** to
answer. Click **Revoke** beside a visitor to stop future visits, even
while they are offline.

![The teleport permissions screen with a pending request and an allowed visitor on a LAN server](../../docs/trailbound-permissions.webp)

### Choose a destination

Open **Destinations** to see who you can visit. The list updates while
you browse. It shows available players in your dimension who have already
given you permission.

Click **Select** beside a name to set the destination of the crystal in
your hand. Switching targets costs nothing. Close the screen with **Done**
or **Esc**, then right-click to start the three-second countdown.

![The Destinations tab with one available player and one selected as the current target](../../docs/trailbound-destinations.webp)

Press **Tab** to switch tabs. Use the mouse wheel or arrow buttons to
change pages. Each crystal remembers its own target. Your permissions
apply to all your crystals and survive reconnects and world restarts.
Giving someone your crystal only lets them travel if they have permission.

## Backpacks

![The sailcloth sack, caver's backpack, miner's frame and stove pack on a wooden platform](../../docs/trailbound-packs.webp)

| Pack | Stacks | Takes | Key ingredient |
| --- | --- | --- | --- |
| Sailcloth Sack | 9 | Anything | White wool |
| Caver's Backpack | 27 | Anything | Diamond |
| Miner's Pack Frame | 27 | Stone, ores and minerals | Iron pickaxe |
| Stove Backpack | 9 | Food and fuel | Furnace |

Each recipe also needs 3 leather, 2 string and a chest. Packs cannot go
inside each other. In either hand you see the full 3D pack.

| Control | Action |
| --- | --- |
| Right-click while holding a pack | Open it in your hand |
| Drag a pack into the slot to the right of your character | Wear it alongside your chestplate in Survival |
| Sneak and right-click in the air with a pack | Put it on without opening the inventory |
| **B** | Open the pack on your back |
| Sneak and press **B** with an empty main hand | Take the pack off |
| Sneak and right-click the top of a solid block with a pack | Set it down |
| Right-click a placed pack with an empty hand | Open it and share its contents with other players |
| Break a placed pack | Pick it up with its contents intact |

Change **Open or remove backpack** in Controls to rebind **B**. When the
pack and Horizon's emote wheel both use the default **B**, Trailbound moves
the wheel to **Y** or another free key. Existing custom bindings stay in place.

With [Wardrobe](../wardrobe) or [Toys & Gadgets](../toysandgadgets), the
backpack, back accessory and glider share one slot. Sneak and right-click
in the air with a pack to exchange it for your accessory or glider. The
previous item returns to your hand. **B** and **Shift + B** only work on
backpacks. Drag any item out of the slot in Survival to take it off.

While [Lifeline](../lifeline) has you downed, the pack shortcut is disabled.
You keep the pack through a revival. On death, the pack drops intact with
your other gear, inside the body if Lifeline collects your drops. With
`keepInventory` enabled, it stays on your back.

![The backpack slot above the offhand slot in the Survival inventory](../../docs/trailbound-inventory.webp)

## Camp

![A sleeping bag and a camp quilt rolled out by a campfire](../../docs/trailbound-camp.webp)

Place the sleeping bag like a bed. The quilt takes a four-by-two
space for four players. Sneak and use an empty hand to roll it up.
Your earlier spawn point is restored when the sleeping bag is gone.

## Build and test

Use Python 3.9 or newer, Rust 1.99.1 and the Horizon mod SDK tools for
`nightly-2026-12-28-a397cae`. From the repository root run

```sh
tools/trailbound test
tools/trailbound pack
```

The test command generates the content, validates the catalog, compiles the
native library, checks the archive and runs the Rust tests. Pack also
writes `dist/trailbound.hmod`.

Copy the archive to the instance's `horizon-native-mods` directory, enable
it in Horizon and build the native mods. In a fresh Creative world, mark the
top, bottom and sides of one block. With two clients connected, draw with
two colors in one edit. Check the other client after saving, after rejoining
and after restarting the host with the same world. Break the block and
check that its marks disappear.
Put a preset and a glow drawing on different faces in Survival. Have the
other player break the block, replace it and reload the chunk. Check that
the marks stay gone and a neighboring block keeps its drawing. Compare
chalk durability before and after a multicolor edit, an erasure, a
cancelled edit and a rejected save.

In Survival, put supplies in a held pack, set it down and open it on two
clients. Check that transfers appear on both screens. Restart the world,
break the pack and check the item counts after equipping it through the
inventory slot. Roll up a quilt after everyone gets out of bed.

Bind a crystal with Bond on a Survival client, leave the sign's chunk
and reconnect. Check the tooltip, use the crystal and count the remaining
pearls. Repeat after restarting the host. Disconnect during the countdown
to check that the return is cancelled and costs nothing.

Save three mine signs and give each a different name and icon. Link the
first sign again and confirm it keeps both. Check the same sign on a second
crystal. After a restart, select the diamond mine and return to it. Verify
that all three icons remain on the enchanted crystal. Reset one icon and
confirm its name stays unchanged. Remove the selected entry and check that
right-clicking cannot send you to a different sign until you select one.

Open permissions on one Survival client and send a request from another.
Accept the request in the open screen. Restart the host, then
move the destination player during the countdown. Check the arrival spot
and the two-pearl cost. Repeat and click **Revoke** during the countdown.
Check that the visitor stays put and keeps both pearls.
Listen for a single chime on the recipient's client at the start of the
countdown. Only a successful visit should trigger the spinning crystal
and arrival sound. Try a second Meeting Crystal immediately, then after
the minute passes. Verify that a different visitor can travel throughout.

Have two players allow visits from the same friend. Select each player
in **Destinations** and check the tooltip, the pearl count and a second
crystal in the hotbar. Disconnect one player with the list open and
confirm they disappear until they reconnect.

The screenshots were captured in Creative and Survival with the native development
client on Horizon `0342a42` for Minecraft 26.4.1. The multiplayer screenshots
show a reconnected client, a Meeting Crystal request and both crystal
tabs in a LAN world.

The models, stencils and equipment logic were adapted from the author's
MerryChristmasCraft project.
