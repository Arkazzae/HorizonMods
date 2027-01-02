# ![Frost UI](../../docs/banners/frostui.png)

A client-only menu and HUD mod for the [pinned Horizon version](../../README.md#install).
New installations start with Vanilla. Existing layout files stay intact.
Turn on **Snow** for interactive snowfall.

## Start in the editor

Open [web/index.html](../../web/index.html) in Chrome, Edge or Firefox.
`tools/frostui pack` also makes a single portable file,
`dist/frostui-editor.html`.

A new project starts as Vanilla with the textures of Minecraft 26.3: its
panorama, logo, buttons, icons, letters, hotbar and inventory. They belong to
Mojang, so neither this repository nor the editor file contains them. The
browser reads them from Mojang's servers, about 9 MB on the first visit, and
keeps the interface textures for later. The panorama stays in the browser's
ordinary cache. No project data is sent. Offline, or if the servers do not
answer, plain shapes and a mountain view take their place and a note below the
canvas says so. **Load a resource pack** puts a pack ZIP on top of those textures. The
game's own client JAR works there too, without its panorama. Packs stay in the
tab and never enter a project.

- Pick a screen above the canvas. Drag a layer, pull its grips, or type its
  position. The arrow keys move by one unit, with Shift by ten. Edges meet
  edges and centres meet centres. Hold Alt to move freely.
- The bar below the canvas and the keys **1** to **5** add text, a panel, a
  button, an image or a splash. An image file can also be dropped on the window.
- In **Layers**, select covered elements, hide them with the eye and drag them
  or use the arrows to change stacking. **Snow**, **Background** and **Button
  sounds** are in the same list.
- **Captions in** changes the language of the preview. The **PL** and **EN**
  button changes the language of the editor.
- **Restore the original** returns one built-in layer to its first appearance,
  position and action. The arrow next to the project name starts over from
  Vanilla. Undo covers both.
- **Test menu** hides the tools. Buttons react and move between screens. They
  never join a server, open a world or run commands.
- An untouched Vanilla title or pause menu stays with the game, marked
  **Original**. After an edit Frost UI draws it with Horizon's current resource
  pack and font. Horizon's edition sprite says Rust Edition, so the Java Edition
  subtitle uses the game font. The version follows the host. Language,
  Accessibility and Key Binds open settings. Friends and Realms return to the
  original menu because Horizon has no direct actions for those pages.
- Editing the **Submenu** adds a **More** link to the title if needed. **Back**
  and **Esc** return to the title.
- A splash can show the game's own line or yours. Extra lines join a random
  choice whenever the menu opens. **Pulse** gently changes its size.
- Standard labels can use the game's translations. For your own, English and
  Polish always have a field. Pick another language above the canvas to add it.
  Missing translations fall back to English.

## Live Java preview

Studio is the same editor with a real Minecraft behind the title menu. Run it
from the repository root on Linux.

```sh
tools/frostui studio
```

Open [the local editor](http://127.0.0.1:18634/) in one tab, or use
`tools/frostui studio --port 0` to print a free port. Studio needs a
local PrismLauncher installation of Minecraft Java 26.3 with its libraries and
assets, JDK 25, Python 3, bubblewrap, Xvfb, xauth, xdotool and FFmpeg. It
runs a separate, muted client in a temporary profile with networking disabled.
The editor works at once and switches over when **Drawn by Java 26.3** appears.
A resource pack then covers only the widgets it has. Closing the server with
Ctrl+C removes the temporary profile. It also exits after 30 minutes without use.

## Media and export

**Background** takes an image or a clip, and **Button sounds** a click and a
hover sound with a shared volume. **Draw an image instead** replaces the look of
one layer and keeps its position and action. Files are converted locally with
the browser's decoders. Use a short WebM or MP4 that plays in the browser, a PNG
or JPEG, and WAV clips.

| Input | Result in game |
| --- | --- |
| Video up to 256 MiB | First 6 seconds in a silent 320 × 180 loop at 12 fps, cropped to fill |
| Background image up to 256 MiB | One centred 320 × 180 frame |
| Up to four images including replacements | 256 × 256 RGBA per image, stretched into its editable rectangle |
| Button audio up to 16 MiB per file | First 5 seconds at 24 kHz, mono, signed PCM16 |

1. Select **Export**. A layout without files downloads as `layout.json`.
   A project with media downloads as `frostui.zip`. Save the ZIP before
   closing the tab. The browser keeps only the latest draft without media.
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

## Achievements

With another mod from HorizonMods that has [achievements](../../README.md#achievements),
**Advancements** opens on one spruce with a branch for each mod. Every frame is
an achievement. It turns gold when you earn it and the branch around it grows
green, and a bar shows how far you are with one that takes several steps. A
finished branch blossoms. Hover over a frame to read what it asks for. Secrets
stay **???** until you find them out.

![The spruce with the branches of Furniture & Decor, Food & Festivities, Trailbound and Angler](../../docs/frostui-achievements.webp)

Scroll, drag, or press the arrow keys, **Page Up**, **Page Down**, **Home** and
**End** to move along the tree. The button in the corner and **F8** switch
between the spruce and the game's own tabs. Without Frost UI the same tree is
one of those tabs.

## Key bindings

**Options → Controls → Key Binds** shows a whole keyboard with the mouse
buttons next to it. Light keys do something, dark ones are free, and yellow ones
do two things at once. Press or click a key to list its actions. A free key asks
which action to put on it.

- Click an action in the list, then press its new key, click it on the picture or
  use a mouse button. **Esc** unbinds the action and a click elsewhere cancels.
- Actions of mods also take Shift, Ctrl and Alt together with a key. Those of the
  game take one key.
- When another action already listens to the new key, **Swap** gives it the old
  one. If that would only move the conflict elsewhere, **Unbind it** leaves the
  other action without a key.
- The tabs show conflicts, changed keys and actions without a key. Search finds
  an action, its category or its key, with or without accents. **Ctrl+F** starts
  a search.
- The arrow next to a changed action restores its default and **Defaults** restores
  all of them. **Undo** or **Ctrl+Z** takes back any change, one at a time.

**List** brings back the game's own list and **Keyboard** there returns to the
picture. In a world **F7** opens and closes the same keyboard. That key, **F8**
and **F9** are under **Frost UI** in the list and can be changed like any other.
For a button that opens this page, choose the action **Key Binds...** in the
editor. It works in the title menu and the submenu.

## Layout and build

The version 1 document contains `title`, `pause`, `hud` and optional
`submenu` arrays. Later entries paint on top. The editor uses a 480 × 270
area fitted and centred in the GUI. Native chat and boss bars use the
remaining travel on each axis. Colours are `#RRGGBB` or `#AARRGGBB`.
The limits are 32 widgets per screen, 64 characters per label, 32 extra
lines per splash and 64 KiB for the JSON.

### JavaScript API

[web/api.js](../../web/api.js) reads, checks and changes layouts. It needs no
page, so scripts can use it in Node.js as well.

```js
require('./web/api.js');
require('./web/defaults.js');

const project = FrostUI.create('vanilla');
project.move('title/worlds', 20, 60);
const ref = project.add('title', { type: 'text', text: { en_us: 'Hello', pl_pl: 'Cześć' } });
project.update(ref, { ink: '#ffcc00', scale: 2 });
project.configure({ snow: true, flakes: 200 });
require('node:fs').writeFileSync('layout.json', JSON.stringify(project));
```

| Call | Purpose |
| --- | --- |
| `FrostUI.create(preset)`, `await FrostUI.open(file)` | A new `Project` from a preset or layout, or from an exported JSON or ZIP |
| `FrostUI.validate(layout)` | Every problem as `{ path, code, … }`. `FrostUI.explain(problem, 'pl')` puts one into words |
| `widgets(screen)`, `widget(ref)`, `settings`, `media` | Read the project |
| `add`, `update`, `move`, `resize`, `align`, `reorder`, `duplicate`, `remove`, `restore` | Change widgets, named like `title/worlds` |
| `configure`, `attach`, `detach`, `replaceImage` | Change the snow, background, sounds and images |
| `undo`, `redo`, `gesture()` | History. A gesture joins many changes into one step |
| `on('change', listener)`, `export()` | Follow changes and get the file to install |

A refused change throws `FrostError` with a `code` and leaves the project as it
was. In a page, `new FrostUI.Stage(element, project)` draws a screen without the
editing tools. In the open editor, `FrostUI.editor.project` is the live project.

### Studio HTTP API

Studio listens on the loopback address only and refuses requests from other
sites. Errors are JSON: `{"error": {"code", "message", "path"}}`.

| Request | Purpose |
| --- | --- |
| `GET /api/v1/status` | State of the game, its version, the frame number and stored media |
| `GET /api/v1/frame?after=N` | The next PNG frame that differs from frame N. Waits up to 10 seconds, then answers 204 |
| `PUT /api/v1/scene` | What to draw, as JSON from `project.scene('title')` |
| `PUT`, `DELETE /api/v1/media/{image0…image3,video}` | Raw RGBA pixels of an image or the background |

Edit [the shared presets](../../web/defaults.js) to change defaults.
The build embeds the Vanilla layout as Rust source. The landscape is shared
by the editor and native GUI. To redraw it run
`node mods/frostui/design/range.mjs`. Use Node.js 24+ and the
[pinned toolchain](../../README.md#build-from-source).

```sh
tools/frostui pack
tools/frostui test
```

Packaging produces `dist/frostui.hmod` and `dist/frostui-editor.html`. Only
the mod archive belongs in the instance's `horizon-native-mods` folder.
After changing `alphabet.mjs`, run `node mods/frostui/design/font.mjs` to rebuild
the editor's typeface.

`tools/frostui test` covers the mod and both APIs. With Playwright and Chromium
installed, run the browser checks from the repository root. Set `CHROMIUM` to
use a specific browser executable.

```sh
node --test web/*.test.cjs
FROST_EDITOR=dist/frostui-editor.html node --test web/*.test.cjs
# Check that Mojang still serves the textures named in web/minecraft.js
FROST_MINECRAFT=1 node --test web/editor.test.cjs
# With Studio running and its browser tab closed
FROST_STUDIO=http://127.0.0.1:18634/ node --test web/editor.test.cjs
```
