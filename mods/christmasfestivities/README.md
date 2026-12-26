# Minecraft Christmas Food & Festivities

This is an offline animation preview for a planned food mod. The first six
items use the original holiday art. The apple, bread, sword and shield are
hand-drawn examples for testing [Better Perspective](../betterperspective).
All poses are browser simulations. Neither prototype installs a game mod.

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
