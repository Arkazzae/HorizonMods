# ![Frost UI](../../docs/banners/frostui.png)

A client-only menu and HUD mod for the [pinned Horizon version](../../README.md#install).
The bundled in-game theme has a snowy title screen and pause menu. Sweep the
mouse through the falling flakes or along the bottom to push snow aside.

## Start in the editor

Open [web/index.html](../../web/index.html) locally or open the portable
`dist/frostui-editor.html` after packaging. Both work offline. The editor
starts in English. **PL** switches the tools to Polish. The language
selector above the canvas changes only the game preview.

- **Vanilla** is the starting preset for new projects. Export it unchanged
  to let Horizon render the original menus with all their native controls.
  The canvas shows the editable equivalents, with sample scenery, fonts and
  splash text. Editing a menu switches that screen to Frost UI. Common
  effects such as snow and button sounds apply to both menus.
- Choose **Frost winter** for the snowy theme. It remains manual and
  independent of the calendar. The inventory panel sets the blur radius
  from 0 to 10. Zero leaves Horizon's setting alone.
- Pick a screen and drag a layer or move it with the arrow keys. Shift
  moves ten units. Hold Alt to bypass snapping. Use the bottom-right handle
  or size fields to resize. In the layers list, select covered elements,
  toggle visibility with the eye or use the arrows to change stacking.
- The **+** button adds text, a panel, an image, a button or a splash.
  Pick a button's action from the list. Editing **Submenu** adds a **More**
  link to the title if needed. **Back** and **Esc** return to the title.
  Test the link in **Preview**. Browser previews never join a server,
  launch a game or run commands.
- Select a splash and enable **Use game splash** to display the game's
  chosen line and respect its visibility preference. Disable it for your
  own text. Optional extra lines join the random selection whenever the
  menu opens. **Pulse** adds a gentle change in size to the tilted lettering.
- Standard menu labels can use Horizon's translations. Disable **Use game
  translation** for custom labels. English and Polish always have edit
  fields. Select German, French, Spanish or Japanese above the canvas to
  add that translation. Missing custom translations fall back to English.

## Media and export

Use **Media** to add a title background, separate click and hover sounds
and a shared volume. Add movable images from **Layers → + → Image**.
Files are converted locally using the browser's decoders. Use a short
WebM or MP4 that plays in the browser, a PNG or JPEG, and WAV clips.

| Input | Result in game |
| --- | --- |
| Video up to 256 MiB | First 6 seconds in a silent 320 × 180 loop at 12 fps, cropped to fill |
| Background image up to 256 MiB | One centred 320 × 180 frame |
| Up to four image layers | 256 × 256 RGBA per image, stretched into its editable rectangle |
| Button audio up to 16 MiB per file | First 5 seconds at 24 kHz, mono, signed PCM16 |

1. Select **Export**. A layout without files downloads as `layout.json`.
   A project with media downloads as `frostui.zip`. Save the ZIP before
   closing the tab. Browser storage retains the most recent text-only
   draft when available. Undo and redo cover the current session.
2. Place the JSON or extract the ZIP contents directly in the instance's
   `config/frostui/` folder. Check that `config/frostui/layout.json` exists
   alongside any binary files. The archive is also the editable project.
   **Import** accepts original editor ZIPs and standalone JSON layouts.
3. Press **F9** in the title or pause menu. Invalid edits and incomplete
   media sets leave the last good layout active. Horizon logs the error.
   **F8** toggles the original screen for a customized menu. **Original
   menu** also opens the full controls. With MerryChristmasCraft installed,
   its menus take precedence.

## What moves

Title, pause and one custom submenu support layer order, size, position,
colours and visibility. Buttons open built-in actions or the custom page.
Horizon owns settings, Realms, world creation and the server list. A root
menu with no available actions falls back to the original screen.

The HUD supports coordinates, the in-game clock, labels, images, unfocused
chat and boss bars. Chat and boss bars keep their original dimensions.
Chat returns to its standard location while typing. The hotbar, health,
hunger and inventory slots keep their game positions. Inventory blur uses
Horizon’s background pass in survival and creative. It leaves chests,
workstations and tooltips alone.

## Layout and build

The version 1 document contains `title`, `pause`, `hud` and optional
`submenu` arrays. Later entries paint on top. The editor uses a 480 × 270
area fitted and centred in the GUI. Native chat and boss bars use the
remaining travel on each axis. Colours are `#RRGGBB` or `#AARRGGBB`.
The limits are 32 widgets per screen, 64 characters per label, 32 extra
lines per splash and 64 KiB for the JSON.

Edit [the shared presets](../../web/defaults.js) to change defaults.
The build embeds the winter layout as Rust source. The landscape is shared
by the editor and native GUI. To redraw it run
`node mods/frostui/design/range.mjs`. Use Node.js 24+ and the
[pinned toolchain](../../README.md#build-from-source).

```sh
tools/frostui pack
tools/frostui test
```

Packaging produces `dist/frostui.hmod` and `dist/frostui-editor.html`. Only
the mod archive belongs in the instance's `horizon-native-mods` folder.

With Playwright and Chromium installed, run the browser checks from the
repository root. Set `CHROMIUM` to use a specific browser executable.

```sh
node --test web/*.test.cjs
FROST_EDITOR=dist/frostui-editor.html node --test web/*.test.cjs
```
