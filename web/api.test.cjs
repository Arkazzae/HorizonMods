'use strict';
// The API has no DOM dependency, so these checks run in Node alone.
require('./api.js');
require('./defaults.js');
require('./media.js');
const { test } = require('node:test');
const assert = require('node:assert/strict');

const { FrostUI } = globalThis;
const pixels = (value) => new Uint8Array(256 * 256 * 4).fill(value);
const code = (expected) => (error) => error instanceof FrostUI.FrostError && error.code === expected;

test('presets are valid, frozen and recognised', () => {
  assert.deepEqual(FrostUI.validate(FrostUI.presets.vanilla), []);
  assert.equal(FrostUI.create('vanilla').preset, 'vanilla');
  const project = FrostUI.create();
  assert.throws(() => (project.toJSON().title[0].x = 3), TypeError);
  assert.throws(() => FrostUI.create('desert'), code('no-field'));
  assert.throws(() => FrostUI.create({ version: 2 }), code('invalid-layout'));
  project.move('title/worlds', 5, 5);
  const copy = FrostUI.create(project.toJSON());
  assert.deepEqual([copy.widget('title/worlds').x, copy.canUndo], [5, false]);
});

test('widgets use clear names and never expose the file format', () => {
  const project = FrostUI.create();
  const ref = project.add('title', {
    type: 'button',
    action: 'worlds',
    text: { en_us: 'Play', de_de: 'Spielen' },
    x: 10,
    y: 20,
    ink: '#ffee00',
    fill: '#80112233',
    scale: 1.5,
  });
  assert.equal(ref, 'title/button-1');
  const widget = project.widget(ref);
  assert.deepEqual([widget.type, widget.action, widget.ink, widget.scale], ['button', 'worlds', '#ffee00', 1.5]);
  assert.equal(widget.caption('de_de'), 'Spielen');
  assert.equal(widget.caption('fr_fr'), 'Solo');
  const raw = JSON.parse(JSON.stringify(project)).title.at(-1);
  assert.deepEqual([raw.en, raw.text, raw.color, raw.size], ['Play', '#ffee00', '#80112233', 1.5]);
  project.update(ref, { action: 'quit' });
  assert.equal(project.widget(ref).caption(), 'Play', 'custom text survives a new action');
  project.update('title/worlds', { action: 'quit' });
  assert.equal(project.widget('title/worlds').caption('pl_pl'), 'Wyjdź z gry');
});

test('a button can open the key bindings outside the pause menu', () => {
  const project = FrostUI.create();
  for (const screen of ['title', 'submenu']) {
    const ref = project.add(screen, { type: 'button', action: 'keys' });
    assert.equal(project.widget(ref).caption('pl_pl'), 'Przypisane klawisze…');
  }
  assert.throws(() => project.add('pause', { type: 'button', action: 'keys' }), { name: 'FrostError' });
});

test('a refused change names the field and leaves the project alone', () => {
  const project = FrostUI.create();
  const before = JSON.stringify(project);
  let events = 0;
  project.on('change', () => events++);
  assert.throws(
    () => project.update('title/worlds', { x: 400 }),
    (error) => {
      assert.equal(error.code, 'invalid-layout');
      assert.deepEqual(
        error.problems.map(({ path, code, widget, max }) => [path, code, widget, max]),
        [['title[3].x', 'range', 'worlds', 280]],
      );
      assert.match(FrostUI.explain(error, 'pl'), /worlds, title\[3\]\.x musi mieścić się między 0 a 280/);
      return true;
    },
  );
  assert.throws(() => project.update('title/worlds', { colour: 'red' }), code('no-field'));
  assert.throws(() => project.update('title/nope', { x: 1 }), code('no-widget'));
  assert.throws(() => project.update('title/worlds', { text: 'a\nb' }), code('invalid-layout'));
  assert.throws(() => project.update('pause/resume', { action: 'quit' }), code('invalid-layout'));
  assert.throws(() => project.remove('title/worlds'), code('protected'));
  assert.throws(() => project.update('hud/chat', { visible: false }), code('invalid-layout'));
  assert.equal(JSON.stringify(project), before);
  assert.equal(events, 0);
  assert.equal(project.canUndo, false);
});

test('moves and resizes stay on the screen and respect the minimum size', () => {
  const project = FrostUI.create();
  const box = () => {
    const { x, y, w, h } = project.widget('title/worlds');
    return [x, y, w, h];
  };
  project.move('title/worlds', 900, -50);
  assert.deepEqual(box(), [280, 0, 200, 20]);
  project.resize('title/worlds', { left: 100, bottom: 60.4 });
  assert.deepEqual(box(), [100, 0, 380, 60]);
  project.resize('title/worlds', { left: 479 });
  assert.deepEqual(box(), [472, 0, 8, 60]);
  project.resize('title/worlds', { right: 0, top: 500 });
  assert.deepEqual(box(), [472, 52, 8, 8]);
  project.align('title/worlds', 'center');
  project.align('title/worlds', 'bottom');
  assert.deepEqual(box(), [236, 262, 8, 8]);
  project.resize('hud/chat', { right: 400 });
  assert.equal(project.widget('hud/chat').w, 200);
});

test('a gesture is one undo step, and cancelling it leaves no trace', () => {
  const project = FrostUI.create();
  const reasons = [];
  const stop = project.on('change', ({ reason }) => reasons.push(reason));
  const drag = project.gesture();
  for (let x = 141; x < 150; x++) project.move('title/worlds', x, 115);
  assert.throws(() => project.undo(), code('busy'));
  drag.commit();
  assert.deepEqual([...new Set(reasons)], ['move', 'commit']);
  assert.equal(project.undo(), true);
  assert.equal(project.preset, 'vanilla');
  assert.equal(project.canUndo, false);
  project.redo();
  assert.equal(project.widget('title/worlds').x, 149);

  const cancelled = project.gesture();
  project.move('title/worlds', 0, 0);
  cancelled.cancel();
  assert.equal(project.widget('title/worlds').x, 149);
  // Returning to the start of a drag is not a change either.
  const idle = project.gesture();
  project.move('title/worlds', 0, 0);
  project.move('title/worlds', 149, 115);
  idle.commit();
  project.undo();
  assert.equal(project.preset, 'vanilla');
  stop();
  const count = reasons.length;
  project.redo();
  assert.equal(reasons.length, count);
});

test('the game keeps a menu until it is edited and gets it back when restored', () => {
  const project = FrostUI.create();
  const owners = () => [project.owner('title'), project.owner('pause')];
  assert.deepEqual(owners(), ['game', 'game']);
  project.move('title/language', 400, 187);
  assert.deepEqual(owners(), ['frost', 'game']);
  assert.equal(project.canRestore('title/language'), true);
  project.restore('title/language');
  assert.deepEqual(owners(), ['game', 'game']);
  project.configure({ snow: true });
  assert.deepEqual(owners(), ['frost', 'frost']);
  project.configure({ snow: false });
  assert.deepEqual(owners(), ['game', 'game']);
  project.configure({ blur: 3 });
  assert.deepEqual(owners(), ['game', 'game']);
  assert.equal(project.widget('title/submenu').visible, false);
  project.update('submenu/mods', { visible: false });
  assert.equal(project.widget('title/submenu').visible, true);
  assert.deepEqual(owners(), ['frost', 'game']);
});

test('images take free slots, are shared by copies and leave with the last widget', () => {
  const project = FrostUI.create();
  const refs = [1, 2].map((value) => project.add('title', { type: 'image', image: pixels(value) }));
  assert.deepEqual(refs, ['title/image0', 'title/image1']);
  project.replaceImage('title/language', pixels(3));
  assert.equal(project.widget('title/language').image, 'image2');
  assert.equal(project.widget('title/language').action, 'language');
  project.remove(refs[0]);
  assert.deepEqual(Object.keys(project.media), ['image1', 'image2']);
  assert.equal(project.toJSON().images, 6);
  const copy = project.duplicate(refs[1]);
  assert.equal(copy, 'title/image0');
  assert.equal(project.media.image0, project.media.image1);
  project.add('pause', { type: 'image', image: pixels(4) });
  assert.throws(() => project.add('hud', { type: 'image', image: pixels(5) }), code('no-slot'));
  project.replaceImage('title/language', null);
  assert.equal(project.widget('title/language').image, null);
  assert.equal(project.needsArchive, true);
});

test('adding steps past occupied spots, and copies get their own IDs', () => {
  const project = FrostUI.create();
  const first = project.widget(project.add('title', { type: 'text' }));
  const second = project.widget(project.add('title', { type: 'text' }));
  assert.deepEqual([second.x, second.y], [first.x, first.y + 10]);
  assert.equal(project.widget(project.add('title', { type: 'panel' })).type, 'panel');
  const copy = project.widget(project.duplicate('title/worlds'));
  assert.deepEqual([copy.type, copy.action, copy.x], ['button', 'worlds', 150]);
  assert.throws(() => project.duplicate('hud/boss'), code('protected'));
  assert.throws(() => project.add('hud', { type: 'button' }), code('no-field'));
  while (project.widgets('title').length < 32) project.add('title', { type: 'text' });
  assert.throws(() => project.add('title', { type: 'text' }), code('invalid-layout'));
});

test('one background is active, and a parked video can come back', () => {
  const project = FrostUI.create();
  assert.equal(project.settings.background, 'panorama');
  assert.throws(() => project.configure({ background: 'media' }), code('no-media'));
  project.attach('video', new Uint8Array(FrostUI.media.frameSize * 3));
  assert.equal(project.settings.background, 'media');
  assert.equal(project.toJSON().video, 3);
  project.configure({ background: 'landscape' });
  assert.deepEqual([project.toJSON().video, project.needsArchive], [0, false]);
  project.configure({ background: 'media' });
  assert.equal(project.toJSON().video, 3);
  project.detach('video');
  assert.equal(project.settings.background, 'color');
});

test('JSON and ZIP exports open again as the same project', async () => {
  const project = FrostUI.create('vanilla');
  project.update('title/worlds', { text: { pl_pl: 'Zażółć gęślą jaźń' }, gameText: false });
  let file = project.export();
  assert.equal(file.name, 'layout.json');
  assert.equal(JSON.stringify(await FrostUI.open(file)), JSON.stringify(project));
  assert.equal((await FrostUI.open(FrostUI.create().export())).preset, 'vanilla');

  project.attach('click', new Uint8Array([1, 0, 2, 0]));
  project.add('pause', { type: 'image', image: pixels(9) });
  file = project.export();
  assert.equal(file.name, 'frostui.zip');
  const opened = await FrostUI.open(file);
  assert.equal(JSON.stringify(opened), JSON.stringify(project));
  assert.deepEqual([...opened.media.click], [1, 0, 2, 0]);
  await assert.rejects(FrostUI.open(JSON.stringify(project)), code('missing-media'));
  await assert.rejects(FrostUI.open(new Blob(['PK', new Uint8Array(400)])), code('bad-archive'));
  await assert.rejects(FrostUI.open('{'), code('not-json'));
  await assert.rejects(FrostUI.open(new Blob([' '.repeat(70000)])), code('too-large'));

  await project.load('vanilla');
  assert.equal(project.preset, 'vanilla');
  project.undo();
  assert.equal(project.widget('pause/image0').image, 'image0');
});

test('older version 1 files gain the fields added later', async () => {
  const old = structuredClone(FrostUI.presets.vanilla);
  for (const key of ['java_title', 'submenu', 'images', 'volume', 'click', 'hover', 'video', 'stock'])
    delete old[key];
  const source = JSON.stringify(old);
  const project = await FrostUI.open(old);
  assert.equal(JSON.stringify(old), source, 'the input is untouched');
  const themed = await FrostUI.open({ ...FrostUI.presets.vanilla, alpine: false });
  assert.equal(themed.preset, 'vanilla', 'a dropped field does no harm');
  assert.deepEqual(FrostUI.validate(project.toJSON()), []);
  assert.equal(project.owner('title'), 'frost');
});

test('validation reports every problem with its path', () => {
  const layout = structuredClone(FrostUI.presets.vanilla);
  Object.assign(layout, { snow: 361, background: 'navy', extra: 1, images: 2 });
  layout.title[3].x = 281;
  layout.title[4].id = 'worlds';
  layout.pause[1].action = 'quit';
  layout.hud[0].w = 201;
  layout.submenu[0].translations = { xx_xx: 'a', de_de: 'ä'.repeat(65) };
  assert.deepEqual(
    FrostUI.validate(layout).map(({ path, code }) => path + ' ' + code),
    [
      'snow range',
      'background color',
      'extra unknown',
      'title[3].x range',
      'title[4].id duplicate',
      'submenu[0].translations.xx_xx unknown',
      'submenu[0].translations.de_de text',
      'pause[1].action action',
      'hud[0].w fixed',
      'images images',
    ],
  );
  for (const bad of [null, [], 'x', { version: 2 }]) assert.ok(FrostUI.validate(bad).length);
  for (const problem of FrostUI.validate({ version: 2 }))
    for (const language of ['en', 'pl']) assert.ok(FrostUI.explain(problem, language).length > 8);
});

test('a scene lists what Studio draws in stacking order', () => {
  const project = FrostUI.create();
  project.replaceImage('title/friends', pixels(1));
  const scene = project.scene('title', { locale: 'pl_pl', hover: 'title/worlds', skip: ['title/quit'] });
  const item = (id) => scene.items.find((entry) => entry.id === id);
  assert.deepEqual([scene.panorama, scene.video, scene.background], [true, false, '#151e42']);
  assert.deepEqual([item('worlds').label, item('worlds').hover, item('servers').hover], [
    'Tryb jednoosobowy',
    true,
    false,
  ]);
  assert.deepEqual([item('heading').logo, item('friends').art, item('splash-main').random], [true, 1, true]);
  assert.equal(item('quit'), undefined);
  assert.equal(item('mods'), undefined);
});
