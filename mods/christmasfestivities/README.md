# Minecraft Christmas Food & Festivities

Compare the basic motion with [Better Perspective](../betterperspective)
in a single offline HTML file. The menu groups 17 original animated foods
and drinks from MerryChristmasCraft with four new three-dimensional models.

- Snacks take three bites. The gingerbread man changes expression before
  the first bite. The foot kicks and the bun drips jam. Gummies and berries
  follow a short arc from the palm.
- Drinks use the potion rhythm. The enhanced view uses mugs with falling
  liquid levels and a syrup bottle with a removable cork.
- Plates use a fork and bowls use a spoon. The second hand follows the
  utensil while the first holds the dish.
- In **Pozostałe**, the apple turns between bites, bread breaks off at
  the end of the loaf, dates disappear one at a time and the small fish
  gets shorter. The basic view keeps the original item sprites. Add
  `#apple` or `#bread` to the file URL to open that comparison directly.

The browser uses the original part dimensions, material swatches and
first-person motion curves. Third-person poses, liquid motion and particles
are adaptations for the preview. Neither prototype installs a game mod.

## Kitchen

Open **Kuchnia** or append `#kitchen`, `#oven`, `#stove` or `#palm` to
the URL to start at a particular station. Drag the model or use the
arrow keys to rotate it. Right-click, press Enter with the model focused,
or use the action button to preview a recipe. The button below the recipe
opens the matching eating or drinking animation.

- The knife chops filling on the kitchen table before the dumplings fold.
- Gingerbread, a berry bun or a loaf of bread rises and browns in the oven.
- The stove stirs and serves beet soup, cocoa or fruit compote.
- A desert palm drops a bunch of dates. Sweet berries also work in the
  compote so every dish has a recipe using only vanilla ingredients.

The build also writes Minecraft block model JSON and 16 × 16 PNG tiles
under `dist/christmasfestivities-models/assets/christmasfestivities/`.
The viewer uses those same cuboids and UVs. The knife, tray, spoon,
food and cooking effects are animated separately in the HTML.

These recipes and the palm's growth conditions are design proposals.
The preview does not simulate inventories, fuel, crop growth or fishing.

## Build the preview

Use Node.js 24 or newer. From the repository root, run

```sh
node mods/christmasdecor/design/build.mjs
cd mods/christmasfestivities
npm ci
npm test
npm run build
```

Open `dist/christmasfestivities.html` at the repository root in a browser
with WebGL 2. The single file embeds Three.js, the food textures, the
furniture preview's original player skin and the Christmas cabin models.
It works offline. The room and skin are only used in the preview.

Choose an item, then switch between first and third person. Both views
share playback, speed and the timeline. Scrubbing pauses playback.
Drag the right-hand view in third person to orbit, scroll to zoom, or
focus the canvas and use the arrow keys. The left view stays fixed.
