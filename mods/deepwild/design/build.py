"""Compile Deep Freeze blocks for the pinned Horizon runtime."""
import json
from pathlib import Path

MOD = Path(__file__).resolve().parents[1] / 'mod'
DATA = MOD / 'data/deepwild'
ART = MOD / 'assets/deepwild'
NAMES = ['echo_ice', 'frost_moss', 'frost_flower', 'ice_fern', 'ice_crystal_lamp']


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
        definition = {
            'template': 'minecraft:packed_ice',
            'properties': {'requires_tool': True, 'hardness': 1.5},
            'components': {'minecraft:lore': [
                {'translate': 'tip.deepwild.listen', 'color': 'gray', 'italic': False},
                {'translate': 'tip.deepwild.silk', 'color': 'gray', 'italic': False}]}}
        condition = {'type': 'minecraft:all_of', 'terms': [
            'minecraft:tool/can_silk_touch',
            {'type': 'minecraft:match_tool', 'predicate': {'items': '#minecraft:pickaxes'}}]}
    elif name == 'ice_crystal_lamp':
        definition = {'template': 'minecraft:glowstone', 'properties': {'light': 11, 'hardness': 0.3}}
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

save(DATA, 'horizon/creative_tab/deepwild', {'title': 'itemGroup.deepwild', 'icon': 'deepwild:echo_ice',
                                           'items': ['deepwild:' + name for name in NAMES]})
sounds = json.loads((ART / 'sounds.json').read_text(encoding='utf-8'))
keys = {s['subtitle'] for s in sounds.values()} | {'message.deepwild.unknown', 'message.deepwild.unsupported'}
for lang in ['en_us', 'pl_pl']:
    translations = json.loads((ART / 'lang' / (lang + '.json')).read_text(encoding='utf-8'))
    assert keys | {'tip.deepwild.silk', 'tip.deepwild.listen'} <= translations.keys()
    assert all('block.deepwild.' + n in translations for n in NAMES)
for sound in sounds.values():
    for path in sound['sounds']:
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
