// What the mobs of the Gravity Caves are like: their numbers, voices, loot and eggs.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { ramps } from '../../../../shared/mobs/rig.mjs';
import { COMMON } from './palette.mjs';

const INK = ramps({ ...COMMON, hide: '6d5a58 8a7370 a68e88 c2aaa0 dac6b8 eee0d2' });
const KEY = {
  ...Object.fromEntries([...'0123456'].map((d) => [d, ['umbra', +d]])),
  ...Object.fromEntries([...'abcd'].map((c, i) => [c, ['silver', i]])),
  ...Object.fromEntries([...'mnopqr'].map((c, i) => [c, ['hide', i]])),
  x: ['core', 0],
  y: ['core', 2],
};
const egg = (...rows) => {
  const px = Buffer.alloc(16 * 16 * 4);
  if (rows.length !== 16) throw Error(rows.length + ' rows');
  rows.forEach((row, v) => {
    if (row.length !== 16) throw Error(`row ${v} has ${row.length} pixels`);
    [...row].forEach((c, u) => { if (c !== '.') px.writeUInt32BE(INK[KEY[c][0]][KEY[c][1]] * 256 + 255, (v * 16 + u) * 4); });
  });
  return encodePng(16, 16, px);
};
const heard = (name, pitch = 1, volume = 1) => ({ name: 'minecraft:' + name, type: 'event', pitch, volume });

export const MOBS = {
  ring_keeper: {
    name: ['Ring Keeper', 'Strażnik Pierścienia'],
    size: [1.6, 1.5], health: 80, armor: 8, stands: 1, shadow: 0, monster: true,
    sounds: {
      step: [heard('block.deepslate.step', 0.7, 0.5), 'Stone feet tap', 'Stukot kamiennych nóg'],
      hurt: [heard('block.deepslate.break', 0.6), 'Ring Keeper cracks', 'Strażnik Pierścienia pęka'],
      death: [heard('block.end_portal_frame.fill', 0.5), 'Ring Keeper falls apart', 'Strażnik Pierścienia się rozpada'],
      wake: [heard('entity.warden.sonic_charge', 1.5, 0.7), 'Ring Keeper wakes', 'Strażnik Pierścienia się budzi'],
      leap: [heard('entity.breeze.jump', 0.6), 'Ring Keeper leaps', 'Strażnik Pierścienia skacze'],
      strike: [heard('item.mace.smash_ground', 0.8, 0.8), 'Ring Keeper strikes', 'Strażnik Pierścienia uderza'],
      mend: [heard('block.grindstone.use', 0.5), 'Ring Keeper mends', 'Strażnik Pierścienia się składa'],
    },
    egg: egg(
      '................', '......0000......', '.....034430.....', '....03444330....', '....03221230....', '...0321xx1220...', '...032xyyx120...', '...02xycycx20...',
      '..032xcdydcx20..', '..0321ycycx120..', '..03221xyx1220..', '..022221x12210..', '...0232212110...', '...0112211100...', '....00111000....', '......0000......',
    ),
  },
  tardigrade: {
    name: ['Tardigrade', 'Niesporczak'],
    size: [0.9, 0.8], health: 16, armor: 6, stands: 0, shadow: 0.4,
    sounds: {
      hurt: [heard('entity.armadillo.hurt_reduced', 0.8), 'Tardigrade rolls up', 'Niesporczak się zwija'],
      death: [heard('entity.armadillo.death', 0.8), 'Tardigrade dies', 'Niesporczak umiera'],
      peek: [heard('entity.armadillo.unroll_finish', 0.8, 0.7), 'Tardigrade unrolls', 'Niesporczak się rozwija'],
      ambient: [heard('entity.armadillo.ambient', 0.7, 0.6), 'Tardigrade snuffles', 'Niesporczak pochrumkuje'],
    },
    egg: egg(
      '................', '......mmmm......', '.....mopqom.....', '....mnqqqqnm....', '....mopqqpom....', '...mnmmnnmmnm...', '...mopqqqqpom...', '...mpqqqqqqpm...',
      '..mnqxqqqqxqnm..', '..moqqppppqqom..', '..mopqpxxpqpom..', '..mnppoxxoppnm..', '...mnopppponm...', '...mmnnoonnmm...', '....mmmnnmmm....', '......mmmm......',
    ),
  },
  shardling: {
    name: ['Shardling', 'Okruch'],
    size: [0.8, 0.9], health: 20, armor: 8, stands: 0.5, shadow: 0.4,
    sounds: {
      hurt: [heard('block.deepslate.break', 1.3), 'Shardling cracks', 'Okruch pęka'],
      death: [heard('block.end_portal_frame.fill', 1.3, 0.8), 'Shardling falls apart', 'Okruch się rozpada'],
      dig: [heard('block.grindstone.use', 1.5, 0.5), 'Shardling pulls at ore', 'Okruch wyciąga rudę'],
      take: [heard('entity.allay.item_given', 0.6), 'Shardling takes something', 'Okruch coś zabiera'],
      give: [heard('entity.allay.item_taken', 0.6), 'Shardling lets go', 'Okruch coś oddaje'],
      ambient: [heard('entity.allay.ambient_without_item', 0.5, 0.5), 'Shardling hums', 'Okruch mruczy'],
    },
    egg: egg(
      '................', '......0000......', '.....034540.....', '....03455430....', '....03444330....', '...0334433220...', '...0222322210...', '...0xxyyyyxx0...',
      '..0xxdxyyxdxx0..', '..0xxcxyyxcxx0..', '..0yxxxyyxxxy0..', '..033322233320..', '...0333333220...', '...0233322210...', '....00222100....', '......0000......',
    ),
  },
};
