"""Compile Deep Freeze blocks, the spawn eggs and the creative tab for the pinned Horizon runtime."""
import json
import flora
from pathlib import Path

MOD = Path(__file__).resolve().parents[1] / 'mod'
DATA = MOD / 'data/deepwild'
ART = MOD / 'assets/deepwild'
NAMES = ['echo_ice', 'frost_moss', 'frost_flower', 'ice_fern', 'ice_crystal_lamp']
# Fern Gardens, written by the scripts in design/fern-gardens.
GARDEN = ['river_fern', 'glowcaps', 'lamp_plant', 'glowing_vines', 'willow_leaves', 'willow_fronds',
          'blooming_azalea_leaves', 'glowcap', 'raw_glowcap_skewer', 'glowcap_skewer', 'fern_shoot', 'snatcher_fruit']
MOBS = ['icicle_lurker', 'vine_snatcher', 'moss_snail']


def save(root, path, value):
    out = root / (path + '.json')
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(value, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')


def drop(name, count=1):
    entry = {'type': 'minecraft:item', 'name': name}
    if count != 1:
        entry['modifier'] = [{'type': 'minecraft:set_count', 'count': count}]
    return entry


def crystal_loot():
    whole = {**drop('deepwild:ice_crystal_lamp'), 'condition': 'minecraft:tool/can_silk_touch'}
    crystals = drop('minecraft:ice_crystal', {'type': 'minecraft:uniform', 'min': 2, 'max': 4})
    crystals['modifier'].extend([
        {'type': 'minecraft:apply_bonus', 'enchantment': 'minecraft:fortune',
         'formula': 'minecraft:uniform_bonus_count', 'parameters': {'bonusMultiplier': 1}},
        {'type': 'minecraft:limit_count', 'limit': {'min': 1, 'max': 4}},
        {'type': 'minecraft:explosion_decay'}])
    return [{'rolls': 1, 'entries': [{'type': 'minecraft:alternatives', 'children': [whole, crystals]}]}]


for name in NAMES:
    block = 'deepwild:' + name
    texture = 'deepwild:block/' + name
    item = texture
    model = {'parent': 'minecraft:block/cube_all', 'textures': {'all': texture}}
    condition = {'type': 'minecraft:survives_explosion'}
    pools = None
    assert (ART / 'textures/block' / (name + '.png')).is_file()
    if name == 'echo_ice':
        model['render_type'] = 'minecraft:translucent'
        definition = {
            'template': 'minecraft:packed_ice',
            'properties': {'requires_tool': True, 'hardness': 1.5, 'occludes': False},
            'components': {'minecraft:lore': [
                {'translate': 'tip.deepwild.listen', 'color': 'gray', 'italic': False},
                {'translate': 'tip.deepwild.silk', 'color': 'gray', 'italic': False}]}}
        condition = {'type': 'minecraft:all_of', 'terms': [
            'minecraft:tool/can_silk_touch',
            {'type': 'minecraft:match_tool', 'predicate': {'items': '#minecraft:pickaxes'}}]}
    elif name == 'ice_crystal_lamp':
        definition = {'template': 'minecraft:glowstone', 'properties': {'light': 11, 'hardness': 0.3}}
        # The bright diagonal seams meet the crossed crystals on both ends.
        assert (ART / 'textures/block/ice_crystal_lamp_end.png').is_file()
        model = {'parent': 'minecraft:block/block',
                 'textures': {'particle': texture, 'side': texture, 'end': texture + '_end'},
                 'elements': [
                     {'from': [0, 0, 0], 'to': [16, 16, 16],
                      'faces': {face: {'texture': '#side', 'cullface': face}
                                for face in ['north', 'south', 'west', 'east']}},
                     {'from': [0, 0, 0], 'to': [16, 16, 16],
                      'shade': False, 'light_emission': 11,
                      'faces': {face: {'texture': '#end', 'cullface': face}
                                for face in ['up', 'down']}}]}
        pools = crystal_loot()
    else:
        definition = {
            'template': 'minecraft:poppy', 'properties': {'occludes': False},
            'shapes': {'default': [[0.08, 0, 0.08, 0.92, 0.48 if name == 'frost_moss' else 1, 0.92]]},
            'collision_shapes': {'default': []}}
        model = {'parent': 'minecraft:block/cross', 'textures': {'cross': texture}}
        item = 'deepwild:item/' + name
        save(ART, 'models/item/' + name, {'parent': 'minecraft:item/generated',
                                         'textures': {'layer0': texture}})
    save(DATA, 'horizon/block/' + name, definition)
    save(DATA, 'loot_table/blocks/' + name, {
        'type': 'minecraft:block', 'pools': pools or [
            {'rolls': 1, 'condition': condition, 'entries': [drop(block)]}]})
    save(ART, 'models/block/' + name, model)
    save(ART, 'blockstates/' + name, {'variants': {'': {'model': texture}}})
    save(ART, 'items/' + name, {'model': {'type': 'minecraft:model', 'model': item}})

flora.build(save, DATA, ART, drop)
for mob in MOBS:
    egg = mob + '_spawn_egg'
    assert (ART / 'textures/item' / (egg + '.png')).is_file()
    save(DATA, 'horizon/item/' + egg, {
        'template': 'minecraft:pig_spawn_egg',
        'components': {'minecraft:entity_data': {'id': 'deepwild:' + mob}}})
    save(ART, 'items/' + egg, {'model': {'type': 'minecraft:model', 'model': 'deepwild:item/' + egg}})
    save(ART, 'models/item/' + egg, {'parent': 'minecraft:item/generated',
                                     'textures': {'layer0': 'deepwild:item/' + egg}})
tab = NAMES + flora.PLANTS + flora.HARVEST + GARDEN + [mob + '_spawn_egg' for mob in MOBS]
assert all((ART / 'items' / (name + '.json')).is_file() for name in tab)
save(DATA, 'horizon/creative_tab/deepwild', {'title': 'itemGroup.deepwild', 'icon': 'deepwild:echo_ice',
                                           'items': ['deepwild:' + name for name in tab]})
sounds = json.loads((ART / 'sounds.json').read_text(encoding='utf-8'))
keys = {s['subtitle'] for s in sounds.values()} | {'message.deepwild.unknown', 'message.deepwild.unsupported'}
for lang in ['en_us', 'pl_pl']:
    translations = json.loads((ART / 'lang' / (lang + '.json')).read_text(encoding='utf-8'))
    assert keys | {'tip.deepwild.silk', 'tip.deepwild.listen'} <= translations.keys()
    assert all('block.deepwild.' + n in translations for n in NAMES)
for sound in sounds.values():
    for path in sound['sounds']:
        if isinstance(path, dict):
            if path.get('type') == 'event':
                continue
            path = path['name']
        assert (ART / 'sounds' / (path.split(':')[1] + '.ogg')).read_bytes().startswith(b'OggS')

# These are additive vanilla carvers. A thickness above one lets the main
# tunnel split into two branches on the pinned version.
modifier = json.loads((DATA / 'neoforge/biome_modifier/tunnels.json').read_text())
assert modifier['type'] == 'neoforge:add_carvers'
assert modifier['biomes'] == 'minecraft:ice_caves'
assert set(modifier['carvers']) == {'deepwild:glacial_passages', 'deepwild:deep_fissures'}
for key in modifier['carvers']:
    carver = json.loads((DATA / 'worldgen/carver' / (key.split(':')[1] + '.json')).read_text())
    assert carver['type'] == 'minecraft:cave' and carver['count'] > 0
    assert 0 < carver['probability'] <= 1
    assert carver['thickness']['min_inclusive'] > 1
    assert carver['y']['min_inclusive']['absolute'] < carver['y']['max_inclusive']['absolute']
