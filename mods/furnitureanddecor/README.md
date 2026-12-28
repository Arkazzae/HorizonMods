# ![Furniture & Decor](../../docs/banners/furnitureanddecor.png)

Furnish a room with spruce cabinets, tables and chairs. Light the fireplace,
hang string lights or decorate for Christmas. This standalone Horizon mod adds 79 Creative blocks with
English and Polish names. The host and all players need the mod.

![A Christmas tree and presents between a glowing fireplace and a table set for six](../../docs/furnitureanddecor.webp)

*Captured at dusk in Horizon with [Skyreach](../skyreach).*

## In the game

Open **Furniture & Decor** in Creative or run
`/give @s furnitureanddecor:table_feast`. Right-click the block you placed
with an empty main hand. Use the sneak key (Left Shift by default) to stand up.

| Furniture or decoration | What you can do |
| --- | --- |
| Chair, stool, armchairs, bench and sofa | Sit down. The bench seats two and the sofa seats three. |
| Four floor cushions and three rugs | Sit on the floor. Rugs measure 2 × 1, 3 × 2 and 3 × 3 blocks. |
| Bed | Sleep under the same conditions as a regular two-block bed. |
| Trunk and wardrobe | Store 27 stacks in each. |
| Cabinet | Store nine stacks. |
| Stockings | Fill a single slot. The stocking shows a parcel while it contains an item. |
| Shelf and plain spruce table | Store a stack and display the item. The display uses the base item model. |
| Desk | Open a 3 × 3 crafting grid. Keep an item from your starting inventory with you to keep the menu open. |
| Six wrapped presents | Open once for a random reward. The empty box and lid stay as decorations. |
| Café, dining and Christmas dinner tables | Set or clear one, two or six places. |
| Curtains in four colors | Open or close the curtains. |
| Fireplace with or without a chimney | Light or extinguish the fire. A shovel also puts it out. |
| Advent candles | Light or extinguish four red candles together. Each wick emits a small flame and occasional smoke. |
| Trees, baubles and floor lamp | Toggle the light. |
| Seven light strands | Switch the lights and set the strand swinging. |
| Wreath | Add or remove a bow. |
| Brass, silver and copper bells | Ring the bell at its own pitch. |

### Finding presents

Explore newly generated Overworld chunks to find occasional wrapped treasure in
villages and roofed caves. Open it with an empty hand to collect one item, such
as an emerald, name tag or golden apple. Existing chests stay intact. If you
break the box and place it again, it becomes an ordinary present.

With [Friends & Foes](../friendsandfoes), about one in eight natural
presents grows legs and attacks. Defeat it for the treasure. Peaceful difficulty,
disabled mob spawning and player-placed gifts all bypass the ambush.

### Using decorations

Right-click the first support with a strand, then walk to the second
support and right-click again with the same design. A preview follows
your aim. The two hooks snap to face centers and need an empty cell
each. Space them 1–64 blocks apart, including the height difference.
Leave room for the curve below the hooks. Only the two ends occupy
cells and emit block light. Right-click either hook with an empty hand
to switch both ends. Removing a hook or support takes down the strand.

Sneak and right-click to cancel, or click the starting face again.
The selection expires after a minute. Without a selection, sneak and
right-click to place a single section. These sections still join their
neighbors in mixed runs of up to eight at the same height and facing.

Click any part of a fireplace with an empty hand to switch the fire.
Both designs have solid sides and a mantel. Extend the stack with up
to 24 brick chimney blocks above the center. Smoke exits at the first
open block above the stack. A solid cap stops the plume.

![A lit brick fireplace with Advent candles on the mantel and presents under the tree](../../docs/furnitureanddecor-fireplace.webp)

Six glass designs come in fixed panes and full blocks. Place them behind the curtains separately.

Sneak and right-click an empty spruce chair with an empty hand to slide
it under a table or pull it out. A regular right-click pulls it out before
you sit. Leave a free cell behind older chairs already under a tabletop
for their first move.

Click a sofa cushion to sit there. If occupied, another free seat is used.
Right-click either row of a curtain or any edge of a dining or dinner table.
The full tabletop stops movement, including at the corners. Breaking one
part removes the whole piece. The centered models need clear space on
both sides. Leave a 3 × 1 row for the sofa or dining table, a 3 × 3 area for the
dinner table and a 3 × 2 wall area for the curtains. Existing pieces fill
only empty cells when the world loads.

Place the tallest tree and the fireplace with a built-in chimney one
block above the floor. Their bases extend down one block.
The 3 × 2 fireplace without a chimney sits directly on the floor.

The collection includes 120 block models counting alternate states.
The inventory and hotbar show 62 textured models, six flat glass panes
and 11 pixel sprites for curtains and strands. In hand and in the world
all 79 items keep their full models.
This version is for Creative building and has no crafting recipes.

## Updating an existing world

Worlds made with the old `christmasdecor` mod ID do not migrate. Keep them on
their original build and start a fresh world for this one.
The following steps apply to earlier furniture changes within the same namespace.

Replace any older combined curtains with plain curtains before updating.
Keep glass and fabric in separate blocks.

Before updating, empty and remove any small or tall spruce bookcases
from earlier builds. The wall shelf still works. For a bookcase, use
Minecraft’s bookshelf or chiseled bookshelf.

## Build and test

Use Node.js 24+ and Python 3 for model archives. For the native mod, also
install the [pinned Horizon tools](../../README.md#build-from-source).
Run commands from the repository root.

| Command | Result |
| --- | --- |
| `tools/furnitureanddecor models` | Generate, test and export the models without Rust |
| `tools/furnitureanddecor test` | Generate assets, build and check the archive, run model and Rust tests |
| `tools/furnitureanddecor pack` | Run all checks and write both files below |

- [Install](../../README.md#install) `dist/furnitureanddecor.hmod` to register the blocks.
- Unzip `dist/furnitureanddecor-models.zip` to edit the JSON models, PNG textures and client definitions in `assets/furnitureanddecor`.

## Editing the collection

Edit the geometry and texture grids in [design/furniture.mjs](design/furniture.mjs)
and [design/lib](design/lib), or the source swatches in [design/materials](design/materials).
Add a row to [the catalog](design/catalog.mjs) with the local ID, English and
Polish names and any alternate model. The generator adds the
`furnitureanddecor:` prefix and creates the Creative entry and block data.
Set `seat` for the sitting height in sixteenths of a block, `slots` for
storage capacity (1, 9 or 27) or `pitch` for the sound of a bell. Rust uses
the same entries to register those interactions.

[Inventory views](design/lib/icons.mjs) frame the block models.
[Flat sprites](design/lib/item-sprites.mjs) show smaller details on a 16 × 16 grid. The build regenerates the namespace under `mod/assets` and
`mod/data` plus `mod/src/interactive.rs`. Keep edits in the sources.

To smoke-test a build, start a fresh Creative world with only this mod.
Place the Christmas dinner table and right-click it twice with an empty
hand. The settings should appear and disappear with the table still facing
the same way. Repeat on a curtain, then verify both the appearance
and the emitted light of the fireplace. Walk into each side, extinguish
it from a corner and relight it. Add a chimney block and check the outlet.

Hang a strand diagonally between two posts of different heights. Reload
the world, switch it off at one end and back on at the other. Remove a
post and check that both hooks disappear. Try again with a wall across
the gap and check that the second click leaves both cells empty.

Sit on a chair at ordinary building height. Check that the dismount hint
appears, press the sneak key and sit again. Put an item in a stocking,
reload the world and check that both the item and filled model persist.
Open a present twice and check that only one reward drops. Reload the
world and check that the box stays open. Breaking the empty box in
Survival should not give you another wrapped present.
