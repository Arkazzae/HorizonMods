// Item icons of every mod, drawn by hand at the size of a slot. The rules are those of the game: four to six shades of one
// colour, an outline in the darkest of them, light from the top left, and fish, tools and books lying at a slant.
const DIGITS = '0123456789abcdefghijklmnopqrstuvwxyz';
/** An empty set of icons and the function that draws into it. A row may leave out what is empty at its end. */
export function sheet() {
  const icons = {};
  const icon = (id, colours, art) => {
    const ramp = colours.split(' ');
    const rows = art.replace(/^\n|\n\s*$/g, '').split('\n').map((row) => row.trimEnd());
    if (icons[id]) throw Error(id + ' is drawn twice');
    if (rows.length > 16) throw Error(`${id} has ${rows.length} rows`);
    const pixels = Array(256).fill(null);
    rows.forEach((row, y) => {
      if (row.length > 16) throw Error(`${id}, row ${y}: ${row.length} pixels`);
      [...row].forEach((c, x) => {
        if (c === '.') return;
        const colour = ramp[DIGITS.indexOf(c)];
        if (!colour) throw Error(`${id}, row ${y}: no colour ${c}`);
        pixels[y * 16 + x] = '#' + colour;
      });
    });
    icons[id] = pixels;
  };
  return { icons, icon };
}
/** RGBA bytes of an icon. */
export const bytes = (pixels) => Buffer.from(pixels.flatMap((c) => (c ? [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)).concat(c.length > 7 ? parseInt(c.slice(7), 16) : 255) : [0, 0, 0, 0])));
