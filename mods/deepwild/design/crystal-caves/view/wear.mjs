// The Sloth Outfit on a player, for the preview.
import { clip, save } from '../../../../../shared/mobs/rig.mjs';
import { rig } from '../../../../wardrobe/design/sloth.mjs';
import { skins } from '../fur.mjs';

const place = new URL('../../../../../dist/crystal-caves/', import.meta.url);

const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const film = (seconds, pose) => (rig) => clip(rig, true, Array.from({ length: Math.round(seconds / 0.05) + 1 }, (_, i) => [+(i * 0.05).toFixed(3), pose(i * 0.05)]));
const CLIPS = {
  idle: film(6, (t) => ({
    turn: { head: [wave(t, 3) * 1.5, wave(t, 6) * 7, 0], arm_l: [wave(t, 3) * 2, 0, 3 + wave(t, 3)], arm_r: [-wave(t, 3) * 2, 0, -3 - wave(t, 3)], leg_l: [0, 0, 0], leg_r: [0, 0, 0], body: [0, 0, 0], pendant: [wave(t, 3) * -2, 0, 0], baby_head: [wave(t, 3) * 3, wave(t, 6, 0.3) * 10, wave(t, 6) * 4] },
    move: { body: [0, 0, 0], head: [0, wave(t, 3) * 0.12, 0] },
  })),
  walk: film(1, (t) => ({
    turn: { head: [0, wave(t, 1) * 2, 0], arm_l: [wave(t, 1) * -26, 0, 4], arm_r: [wave(t, 1) * 26, 0, -4], leg_l: [wave(t, 1) * 32, 0, 0], leg_r: [wave(t, 1) * -32, 0, 0], body: [3, wave(t, 1) * 3, 0], pendant: [wave(t, 0.5) * -8, 0, wave(t, 1) * 5], baby_head: [wave(t, 0.5) * 5, 0, wave(t, 1) * 4] },
    move: { body: [0, Math.abs(wave(t, 1)) * 0.5 - 0.2, 0], head: [0, 0, 0] },
  })),
  // The left arm goes up and waves back at the sloth.
  wave: film(3, (t) => ({
    turn: { head: [-4, 16 + wave(t, 3) * 4, 0], arm_l: [wave(t, 3) * 2, 0, 3], arm_r: [0, 0, -152 + wave(t, 0.75) * 14], leg_l: [0, 0, 0], leg_r: [0, 0, 0], body: [0, 0, 0], pendant: [wave(t, 1.5) * 3, 0, 0], baby_head: [wave(t, 1.5) * 4, 0, wave(t, 1.5) * 6] },
    move: { body: [0, 0, 0], head: [0, 0, 0] },
  })),
};

save({
  id: 'sloth_outfit',
  rig,
  skins,
  clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])),
  code: new URL('src/models/', place),
  assets: new URL('assets/deepwild/', place),
  source: 'design/crystal-caves/view/wear.mjs',
});
