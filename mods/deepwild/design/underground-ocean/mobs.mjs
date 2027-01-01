// What the animals of the Underground Ocean are like: their numbers, voices and names, and the colours of their eggs.
const heard = (name, pitch = 1, volume = 1) => ({ name: 'minecraft:' + name, type: 'event', pitch, volume });

export const MOBS = {
  blind_fish: {
    name: ['Blind Fish', 'Ślepa ryba'], size: [0.5, 0.4], health: 3, egg: ['#8d5a58', '#eec9bd', '#fff0e6', '#c98a84'],
    sounds: {
      hurt: [heard('entity.cod.hurt', 1.3), 'Blind Fish hurts', 'Ślepa ryba obrywa'],
      death: [heard('entity.cod.death', 1.3), 'Blind Fish dies', 'Ślepa ryba umiera'],
    },
  },
  glass_fish: {
    name: ['Glass Fish', 'Szklanka'], size: [0.4, 0.3], health: 2, egg: ['#5f7d7b', '#c9dcd6', '#f3fbf6', '#a06a62'],
    sounds: {
      hurt: [heard('entity.tropical_fish.hurt', 1.5), 'Glass Fish hurts', 'Szklanka obrywa'],
      death: [heard('entity.tropical_fish.death', 1.5), 'Glass Fish dies', 'Szklanka umiera'],
    },
  },
  crevice_eel: {
    name: ['Crevice Eel', 'Węgorz szczelinowy'], size: [0.5, 0.5], health: 14, egg: ['#231f19', '#5c523d', '#7d7050', '#c9b47a'],
    sounds: {
      hurt: [heard('entity.salmon.hurt', 0.7), 'Crevice Eel hurts', 'Węgorz obrywa'],
      death: [heard('entity.salmon.death', 0.7), 'Crevice Eel dies', 'Węgorz umiera'],
      hide: [heard('entity.fishing_bobber.splash', 1.5, 0.2), 'Crevice Eel hides', 'Węgorz chowa się w szczelinie'],
      bite: [heard('entity.nautilus.eat', 0.8), 'Crevice Eel bites', 'Węgorz gryzie'],
    },
  },
  catfish: {
    name: ['Giant Catfish', 'Wąsacz'], size: [1.5, 1.1], health: 40, egg: ['#3f3438', '#8a7a80', '#b3a3a5', '#5a4b52'],
    sounds: {
      hurt: [heard('entity.dolphin.hurt', 0.5), 'Giant Catfish hurts', 'Wąsacz obrywa'],
      death: [heard('entity.dolphin.death', 0.5), 'Giant Catfish dies', 'Wąsacz umiera'],
      ambient: [heard('entity.nautilus.ambient', 0.5, 0.6), 'Giant Catfish hums', 'Wąsacz mruczy'],
      eat: [heard('entity.dolphin.eat', 0.7), 'Giant Catfish eats', 'Wąsacz je'],
    },
  },
  lantern_fish: {
    name: ['Lanternfish', 'Latarnik'], size: [1.3, 1.2], health: 30, monster: true, egg: ['#1b2115', '#3b472b', '#5b6b40', '#f0d993'],
    sounds: {
      hurt: [heard('entity.guardian.hurt', 0.7), 'Lanternfish hurts', 'Latarnik obrywa'],
      death: [heard('entity.guardian.death', 0.7), 'Lanternfish dies', 'Latarnik umiera'],
      ambient: [heard('entity.guardian.ambient', 0.5, 0.5), 'Lanternfish gurgles', 'Latarnik bulgocze'],
      bite: [heard('entity.nautilus.eat', 0.6, 1.2), 'Lanternfish snaps', 'Latarnik kłapie paszczą'],
    },
  },
  leviathan: {
    name: ['Leviathan', 'Lewiatan'], size: [4, 3.6], health: 400, armor: 8, monster: true, egg: ['#12191b', '#2f4244', '#62827c', '#9fb5a8'],
    sounds: {
      hurt: [heard('entity.elder_guardian.hurt', 0.5, 2), 'Leviathan hurts', 'Lewiatan obrywa'],
      death: [heard('entity.elder_guardian.death', 0.4, 4), 'Leviathan dies', 'Lewiatan umiera'],
      roar: [heard('entity.warden.roar', 0.5, 5), 'Leviathan roars', 'Lewiatan ryczy'],
      bite: [heard('entity.ravager.attack', 0.5, 2), 'Leviathan bites', 'Lewiatan gryzie'],
      crash: [heard('item.mace.smash_ground_heavy', 0.5, 3), 'Leviathan hits rock', 'Lewiatan uderza w skałę'],
      breathe: [heard('entity.warden.heartbeat', 0.5, 3), 'Something big breathes', 'Coś wielkiego oddycha'],
      whirl: [heard('block.bubble_column.whirlpool_inside', 0.5, 3), 'Water whirls', 'Woda wiruje'],
    },
  },
};
/** The models have their origin in the middle of the body, and the game puts an animal where its feet would be. */
export const middle = (id) => MOBS[id].size[1] / 2;
