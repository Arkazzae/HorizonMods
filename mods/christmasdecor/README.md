# Minecraft Christmas Furniture & Decor

Set a Christmas table for six, light the fireplace and hang stockings, bells
and paper stars. This standalone Horizon mod adds 76 Creative blocks with
English and Polish names. The host and all players need the mod.

![A furnished spruce cabin with a lit fireplace, table for six, tree, stockings and hanging lights in Horizon](../../docs/christmasdecor.png)

## In the game

Open **Christmas Furniture & Decor** in Creative or run
`/give @s christmasdecor:table_feast`. Place a block facing the space you
want to decorate. Use an empty main hand to switch between two looks.

| Decoration | Right-click |
| --- | --- |
| Café, dining and Christmas dinner tables | Set or clear one, two or six places |
| Curtains with or without glass | Open or close the curtains |
| Fireplace and Advent candles | Switch the flames and the light on or off |
| Wreath and stockings | Add or remove a bow or a decorative parcel |
| Brass, silver and copper bells | Ring the bell at its own pitch |

The collection includes 14 spruce furniture pieces, six wrapped presents,
12 baubles, three trees, seven straight light strands, and six glass designs
in both pane and full-block form. The 94 block models include the 18 alternate
states. Break a decoration to collect its base item.

Large models use one anchor block. Leave room around it for the rest
of the model. Only the anchor has a hitbox. Place the tallest tree and the
fireplace with chimney one block above the floor. Their bases extend down
one block. Panes are fixed panels. Place adjacent strands in the same direction.

This version is for Creative building. It has no crafting recipes. The
offline gallery also demonstrates seating, storage, moving parts, sagging
light strings and opening gifts. These interactions are preview features.
The in-game trunk and stockings are decorative and store no items.

## Build and test

Use Node.js 24 or newer, Python 3 and Bash. For the native mod, install Rust
1.99.1 and the Horizon mod SDK tools for Minecraft 26.4.1 on
`nightly-2026-12-25-0342a42`. Run the following from the repository root.

| Command | Result |
| --- | --- |
| `tools/christmasdecor models` | Generate and test the models, export the gallery and model ZIP without Rust |
| `tools/christmasdecor test` | Generate the assets, build and check the Horizon archive, run the model and Rust tests |
| `tools/christmasdecor pack` | Run all checks and write the three files below |

- Copy `dist/christmasdecor.hmod` to the instance's `horizon-native-mods` folder, enable the mod and build native mods in the launcher.
- Open `dist/christmasdecor.html` in a browser to rotate the models, try interactions and download individual JSON models and PNG textures. The gallery is in Polish and works offline.
- Unzip `dist/christmasdecor-models.zip` to get the gallery and the `assets/christmasdecor` tree for editing. This ZIP contains the art and client definitions. Install the HMOD to register the blocks.

## Editing the collection

Edit the geometry and texture grids in [design/furniture.mjs](design/furniture.mjs)
and [design/lib](design/lib), or the source swatches in [design/materials](design/materials).
[The catalog](design/catalog.mjs) maps identifiers to both languages and the
alternate models. The build regenerates the namespace under `mod/assets` and
`mod/data` plus `mod/src/interactive.rs`. Keep edits in the sources.

To smoke-test a build, start a fresh Creative world with only this mod.
Place the Christmas dinner table and right-click it twice with an empty
hand. The settings should appear and disappear with the table still facing
the same way. Repeat on a glazed curtain, then verify both the appearance
and the emitted light of the fireplace.
