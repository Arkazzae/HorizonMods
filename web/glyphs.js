// Pixel icons on a grid of up to 9 x 9, drawn at two screen pixels per cell
// like the Frost Pixel headings beside them.
(() => {
  'use strict';
  const FrostUI = (globalThis.FrostUI ??= {});
  const mirror = (rows) => rows.map((row) => [...row].reverse().join(''));
  const transpose = (rows) => [...rows[0]].map((_, x) => rows.map((row) => row[x]).join(''));
  const art = (text) => text.trim().split(/\s+/);

  const undo = art(`
    ..#......
    .##......
    ######...
    .##...#..
    ..#....#.
    .......#.
    .......#.
    ......#..
    ..####...`);
  const left = art(`
    #........
    #.######.
    #.######.
    #........
    #.####...
    #.####...
    #........`);
  const center = art(`
    ....#....
    .#######.
    .#######.
    ....#....
    ..#####..
    ..#####..
    ....#....`);
  const chevron = art(`
    #.....#
    ##...##
    .##.##.
    ..###..
    ...#...`);

  const glyphs = {
    undo,
    redo: mirror(undo),
    left,
    right: mirror(left),
    center,
    top: transpose(left),
    bottom: transpose(mirror(left)),
    middle: transpose(center),
    down: chevron,
    up: [...chevron].reverse(),
    import: art(`
      ....#....
      ....#....
      ..#.#.#..
      ...###...
      ....#....
      #.......#
      #.......#
      #########`),
    export: art(`
      ....#....
      ...###...
      ..#.#.#..
      ....#....
      ....#....
      #.......#
      #.......#
      #########`),
    visible: art(`
      ..#####..
      .#.....#.
      #...#...#
      #..###..#
      #...#...#
      .#.....#.
      ..#####..`),
    hidden: art(`
      #.......#
      .#.....#.
      ..#####..
      .#..#..#.
      #...#...#`),
    text: art(`
      #######
      #..#..#
      ...#...
      ...#...
      ...#...
      ...#...
      ..###..`),
    panel: art(`
      #########
      #.......#
      #.......#
      #.......#
      #.......#
      #.......#
      #########`),
    button: art(`
      #########
      #.......#
      #.#####.#
      #.......#
      #########
      #########`),
    image: art(`
      #########
      #.......#
      #.##....#
      #.##.#..#
      #...###.#
      #.#######
      #########`),
    splash: art(`
      .#######.
      #...#...#
      #...#...#
      #.......#
      #...#...#
      .#######.
      ..##.....
      ..#......`),
    gauge: art(`
      #########
      #.......#
      #.####..#
      #.......#
      #########`),
    snow: art(`
      ....#....
      .#..#..#.
      ..#.#.#..
      ...###...
      #########
      ...###...
      ..#.#.#..
      .#..#..#.
      ....#....`),
    background: art(`
      ......##.
      ......##.
      ...#.....
      ..###.#..
      .#######.
      #########`),
    sound: art(`
      ...#..#..
      ..##...#.
      ####.#.#.
      ####.#.#.
      ####.#.#.
      ..##...#.
      ...#..#..`),
    blur: art(`
      #.#.#.#
      .#.#.#.
      #.#.#.#
      .#.#.#.
      #.#.#.#
      .#.#.#.
      #.#.#.#`),
    remove: art(`
      ...###...
      #########
      .#.....#.
      .#.#.#.#.
      .#.#.#.#.
      .#.#.#.#.
      .#.....#.
      .#######.`),
    copy: art(`
      ######...
      #....#...
      #..######
      #..#....#
      ####....#
      ...#....#
      ...######`),
    restore: art(`
      #..####..
      ###....#.
      ###.....#
      ........#
      #.......#
      .#.....#.
      ..#####..`),
    grid: art(`
      #########
      #...#...#
      #...#...#
      #...#...#
      #########
      #...#...#
      #...#...#
      #...#...#
      #########`),
    snap: art(`
      ###...###
      ###...###
      .........
      ###...###
      ###...###
      ####.####
      .#######.
      ..#####..`),
    play: art(`
      ##.....
      ####...
      ######.
      #######
      ######.
      ####...
      ##.....`),
  };

  function path(rows, top = 0) {
    let d = '';
    rows.forEach((row, y) => {
      for (const { index, 0: run } of row.matchAll(/#+/g))
        d += `M${index} ${y + top}h${run.length}v1h-${run.length}z`;
    });
    return d;
  }

  function svg(width, height, scale) {
    const node = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    node.setAttribute('viewBox', `0 0 ${width} ${height}`);
    node.setAttribute('width', width * scale);
    node.setAttribute('height', height * scale);
    node.setAttribute('shape-rendering', 'crispEdges');
    node.setAttribute('aria-hidden', 'true');
    return node;
  }

  function fill(node, d, color) {
    const shape = document.createElementNS(node.namespaceURI, 'path');
    shape.setAttribute('d', d);
    shape.setAttribute('fill', color);
    node.append(shape);
  }

  /** An SVG element in the current text colour. */
  FrostUI.glyph = (name) => {
    const rows = glyphs[name];
    const node = svg(rows[0].length, rows.length, 2);
    fill(node, path(rows), 'currentColor');
    return node;
  };

  // The lettering and its colour bands come from the README banner.
  const letters = art(`
    #####.####...###...####.#####...#...#.###
    #.....#...#.#...#.#.......#.....#...#..#.
    #.....#...#.#...#.#.......#.....#...#..#.
    ####..####..#...#..###....#.....#...#..#.
    #.....#.#...#...#.....#...#.....#...#..#.
    #.....#..#..#...#.....#...#.....#...#..#.
    #.....#...#..###..####....#......###..###`);
  FrostUI.wordmark = (scale = 3) => {
    const node = svg(letters[0].length, letters.length, scale);
    [
      [0, 3, '#fff8ea'],
      [3, 5, '#fbdf9f'],
      [5, 7, '#f2b04e'],
    ].forEach(([from, to, color]) => fill(node, path(letters.slice(from, to), from), color));
    return node;
  };
})();
