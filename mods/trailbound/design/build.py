"""Generate Horizon content from the model collection and vanilla ingredients."""
import json
from packs import pack_texture, placed
from pathlib import Path
from shutil import rmtree

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'mod/assets/trailbound'
DATA = ROOT / 'mod/data/trailbound'
T = 'trailbound:'
MC = 'minecraft:'
PACKS = dict(sailcloth_sack='white_wool', caver_backpack='diamond',
             miner_pack_frame='iron_pickaxe', stove_backpack='furnace')
BEDS = dict(travel_sleeping_bag='blue_wool', crew_quilt='yellow_wool')
# One signpost shows any of these, in the order of the picker (PICTURES in boards.rs).
PICTURES = ['blank', 'village', 'house', 'mine', 'cave', 'well', 'harbour', 'wreck', 'lake',
            'pines', 'glacier', 'observatory']
# One stick of chalk takes any of these, glow chalk is the only other one (PLAIN in chalk.rs).
CHALK = ['white', 'red', 'yellow', 'green', 'blue']
CHALK_USES = 32
# One trail marker takes any dye (DYES in boards.rs).
DYES = ['white', 'light_gray', 'gray', 'black', 'brown', 'red', 'orange', 'yellow', 'lime', 'green',
        'cyan', 'light_blue', 'blue', 'purple', 'magenta', 'pink']
# A block with a look for each value of a property: the first one is its own model.
LOOKS = dict(trail_sign=('picture', 'picture', PICTURES), trail_marker=('color', 'band', DYES))
FACING = ['south', 'west', 'north', 'east']
# The models that this script and packs.py write, as in .gitignore.
WRITTEN = ['block/trail_sign_*', 'block/trail_marker_*', 'block/*_backpack', 'block/*_pack',
           'item/*_backpack_model', 'item/*_pack_model']
# The side that a signpost points to, seen from its front.
POINTS = ['right', 'left']


def save(root, path, data):
    file = root / (path + '.json')
    file.parent.mkdir(exist_ok=True, parents=True)
    file.write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n', encoding='utf8')


def model(path):
    assert (ASSETS / 'models' / (path + '.json')).is_file(), path
    return {'type': MC+'model', 'model': T+path}


def rotation(path, turns):
    result = {'model': model('block/'+path)['model']}
    if turns:
        result['y'] = 90 * turns
    return result


def variants(name):
    if name in BEDS:
        result = {}
        for place in range(4 if name == 'crew_quilt' else 1):
            suffix = f',place={place}' if name == 'crew_quilt' else ''
            base = f'{name}_{place}' if suffix else name
            for occupied in (False, True):
                for part in ('head', 'foot'):
                    path = base + '_' + part + ('_occupied' if occupied else '')
                    for turns, face in enumerate(['north', 'east', 'south', 'west']):
                        key = f'facing={face},occupied={str(occupied).lower()},part={part}{suffix}'
                        result[key] = rotation(path, turns)
        return result
    if name == 'milestone':
        return {f'distance={i},facing={face}': rotation(name if i == 1 else f'{name}_distance_{i}', turns)
                for i in range(1, 10) for turns, face in enumerate(FACING)}
    if name == 'trail_sign':
        return {f'facing={face},picture={picture},points={side}':
                rotation(name + '_left' * (side == 'left') + f'_{picture}' * (picture != PICTURES[0]), turns)
                for side in POINTS for picture in PICTURES for turns, face in enumerate(FACING)}
    if name in LOOKS:
        key, _, values = LOOKS[name]
        return {','.join(sorted([f'{key}={value}', f'facing={face}'])):
                rotation(name if value == values[0] else f'{name}_{value}', turns)
                for value in values for turns, face in enumerate(FACING)}
    return {f'facing={face}': rotation(name, turns) for turns, face in enumerate(FACING)}


def to_left():
    # The board and its tip on the other side of the post. The picture stays as it is.
    model = json.loads((ASSETS/'models/block/trail_sign.json').read_text())
    for box in model['elements']:
        a, b = box['from'], box['to']
        a[0], b[0] = round(16 - b[0], 4), round(16 - a[0], 4)
        faces = box['faces']
        faces['east'], faces['west'] = faces['west'], faces['east']
        for side, other in (('east', 'west'), ('west', 'east')):
            if faces[side].get('cullface') == other:
                faces[side]['cullface'] = side
    save(ASSETS, 'models/block/trail_sign_left', model)


def both_ways(table):
    values = {}
    for face, boxes in table['values'].items():
        axis = 0 if face in ('south', 'north') else 2
        values[face+',right'] = boxes
        values[face+',left'] = left = [list(box) for box in boxes]
        for box in left:
            box[axis], box[axis+3] = round(1 - box[axis+3], 6), round(1 - box[axis], 6)
    return {'properties': ['facing', 'points'], 'values': values, 'default': table['default']}


def chalk(suffix):
    # A stick without a color yet is white.
    return {'type': MC+'select', 'property': MC+'custom_model_data',
            'cases': [{'when': color, 'model': model(f'item/{color}_chalk{suffix}')} for color in CHALK[1:]],
            'fallback': model(f'item/{CHALK[0]}_chalk{suffix}')}


def looks():
    to_left()
    signs = {'trail_sign_left': LOOKS['trail_sign']}
    for name, (_, slot, values) in (LOOKS | signs).items():
        for value in values[1:]:
            textures = {slot: T+f"block/{name.removesuffix('_left')}_{value}"}
            if name == 'trail_marker':
                textures['particle'] = textures[slot]
            save(ASSETS, f'models/block/{name}_{value}', {'parent': T+'block/'+name, 'textures': textures})


def content():
    # Remove obsolete outputs when a variant is retired. All three directories are generated.
    for path in (DATA, ASSETS/'items', ASSETS/'blockstates'):
        if path.is_dir():
            rmtree(path)
    for name in WRITTEN:
        for path in (ASSETS/'models').glob(name+'.json'):
            path.unlink()
    pack_texture()
    looks()
    entries = []
    recipes = set()
    # A template's tags do not carry over, so each block names the tool that breaks it.
    tools = {'axe': [], 'pickaxe': []}

    def add(name, ingredients, block=None, count=1, tip=None, row=False):
        assert name not in entries
        entries.append(name)
        ingredients = [item if ':' in item else MC + item for item in ingredients.split()]
        # Side by side, the order matters as well.
        recipe = tuple(ingredients if row else sorted(ingredients))
        assert 1 <= len(ingredients) <= (3 if row else 9) and recipe not in recipes
        recipes.add(recipe)
        shape = {'type': MC+'crafting_shaped', 'pattern': ['ABC'[:len(ingredients)]],
                 'key': dict(zip('ABC', ingredients))} if row else {
                 'type': MC+'crafting_shapeless', 'ingredients': ingredients}
        save(DATA, 'recipe/'+name, {**shape, 'category': 'equipment', 'result': {'id': T+name, 'count': count}})
        if block:
            info = placed(name) if name in PACKS else json.loads((ROOT / 'design/blocks' / (block+'.json')).read_text())
            if name in LOOKS:
                key, _, values = LOOKS[name]
                info['state_properties'] = {key: {'type': 'enum', 'values': values}}
                info['default_state'] = {key: values[0]}
            if name == 'trail_sign':
                info['state_properties']['points'] = {'type': 'enum', 'values': POINTS}
                info['default_state']['points'] = POINTS[0]
                for table in ('shapes', 'collision_shapes'):
                    info[table] = both_ways(info[table])
            save(ASSETS, 'blockstates/'+name, {'variants': variants(name)})
            pool = {'rolls': 1, 'entries': [{'type': MC+'item', 'name': T+name}]}
            if name in BEDS:
                state = {'part': 'head'}
                if name == 'crew_quilt':
                    state['place'] = '0'
                pool['condition'] = {'type': MC+'match_block', 'blocks': T+name, 'state': state}
                info['components'] = {MC+'max_stack_size': 1}
            # The block entity releases the original stack, including its contents.
            save(DATA, 'loot_table/blocks/'+name, {'type': MC+'block', 'pools': [] if name in PACKS else [pool]})
        else:
            info = {'template': MC+'feather', 'max_stack_size': 1}
        if name == 'return_crystal':
            info['components'] = {MC+'enchantable': {'value': 15}}
        if name.endswith('chalk'):
            info['components'] = {MC+'max_damage': CHALK_USES, MC+'damage': 0}
        if tip:
            info.setdefault('components', {})[MC+'lore'] = [
                {'translate': 'tip.trailbound.'+tip, 'color': 'gray', 'italic': False}]
        if name in ('meeting_crystal', 'return_crystal'):
            panel = 'meeting_panel' if name == 'meeting_crystal' else 'return_list'
            info['components'][MC+'lore'].append(
                {'translate': 'tip.trailbound.'+panel, 'color': 'gray', 'italic': False})
        save(DATA, 'horizon/'+('block/' if block else 'item/')+name, info)
        if block:
            tool = {MC+'spruce_planks': 'axe', MC+'stone': 'pickaxe'}.get(info['properties']['sounds'])
            if tool:
                tools[tool].append(T+name)
        if block and name not in BEDS and name not in PACKS:
            item = model('block/'+name)
        else:
            item = chalk('') if name == 'chalk' else model('item/'+name)
            if not name.endswith('_crystal'):
                item = {'type': MC+'select', 'property': MC+'display_context',
                        'cases': [{'when':'gui','model':item}],
                        'fallback': chalk('_model') if name == 'chalk' else
                        model('item/'+name+('_rolled' if name in BEDS else '_model'))}
        save(ASSETS, 'items/'+name, {'model': item})

    for name, material in PACKS.items():
        add(name, 'leather leather leather string string chest '+material, name, tip='pack')
    for name, material in BEDS.items():
        add(name, 'white_wool white_wool string string '+material +
            (' white_wool white_wool yellow_wool yellow_wool' if name=='crew_quilt' else ''), name, tip='sleep')
    add('chalk', 'calcite paper', tip='colors')
    add('glow_chalk', 'calcite paper glow_ink_sac', tip='chalk')
    add('trail_sign', 'spruce_sign stick', 'trail_sign', tip='picture')
    # The arrow lies on the side it points to. The game also takes a row in reverse,
    # so arrow_recipe in boards.rs picks between the two.
    add('mine_sign_left', 'arrow spruce_sign', 'mine_sign_left', row=True)
    add('mine_sign', 'spruce_sign arrow', 'mine_sign', row=True)
    add('trail_marker', 'spruce_log white_wool', 'trail_marker', 4, tip='dye')
    add('milestone', 'stone stone black_dye', 'milestone', tip='stone')
    add('return_crystal', 'amethyst_shard amethyst_shard ender_pearl gold_ingot', tip='crystal')
    add('meeting_crystal', 'amethyst_shard amethyst_shard ender_pearl ender_pearl prismarine_crystals',
        tip='meeting')
    save(DATA, 'enchantment/bond', {
        'description': {'translate': 'enchantment.trailbound.bond'},
        'supported_items': [T+'return_crystal'],
        'primary_items': [T+'return_crystal'],
        'weight': 5, 'max_level': 1,
        'min_cost': {'base': 10, 'per_level_above_first': 0},
        'max_cost': {'base': 50, 'per_level_above_first': 0},
        'anvil_cost': 4, 'slots': ['hand'], 'effects': {},
    })
    for tool, blocks in tools.items():
        save(DATA.parent, 'minecraft/tags/block/mineable/'+tool, {'replace': False, 'values': blocks})
    save(DATA, 'horizon/creative_tab/trailbound', {'title':'itemGroup.trailbound.gear',
         'icon':T+'caver_backpack','items':[T+k for k in entries]})
    return entries


def unique(pairs):
    # JSON keeps the last of two equal keys, so the first message would be lost in silence.
    data = dict(pairs)
    assert len(data) == len(pairs), [key for key, _ in pairs if [k for k, _ in pairs].count(key) > 1]
    return data


def verify(entries):
    assert len(entries) == 15
    assert len(list((DATA/'recipe').glob('*.json'))) == len(entries)
    assert all('lantern' not in key for key in entries)
    for name in ('chalk', 'glow_chalk'):
        stick = json.loads((DATA / f'horizon/item/{name}.json').read_text())
        assert stick['max_stack_size'] == 1
        assert stick['components'][MC+'damage'] == 0
        assert stick['components'][MC+'max_damage'] == CHALK_USES > 0
    bond = json.loads((DATA/'enchantment/bond.json').read_text())
    assert bond['supported_items'] == [T+'return_crystal'] and bond['max_level'] == 1
    table = json.loads((DATA.parent/'minecraft/tags/enchantment/in_enchanting_table.json').read_text())
    assert any(v.get('id') == T+'bond' for v in table['values'])
    mineable = {tool: json.loads((DATA.parent/f'minecraft/tags/block/mineable/{tool}.json').read_text())['values']
                for tool in ('axe', 'pickaxe')}
    assert mineable['pickaxe'] == [T+'milestone'] and len(mineable['axe']) == 4
    for path in (DATA/'horizon/block').glob('*.json'):
        # Without a matching tool such a block would drop nothing at all.
        if json.loads(path.read_text())['properties'].get('requires_tool'):
            assert T+path.stem in mineable['pickaxe'], path.stem
    languages = []
    for loc in ('en_us','pl_pl'):
        lang = json.loads((ASSETS / 'lang' / (loc+'.json')).read_text(encoding='utf8'), object_pairs_hook=unique)
        languages.append(set(lang))
        assert bond['description']['translate'] in lang
        assert '%s' in lang['message.trailbound.meeting_wait']
        assert '%s' not in lang['message.trailbound.meeting_pending']
        for tip in ('chalk','colors','sleep','stone','picture','dye','pack','crystal','meeting','meeting_panel','return_list'):
            assert 'tip.trailbound.'+tip in lang
        for key in ('done', 'hint', 'visits', 'visits_hint', 'visits_empty', 'visits_wait',
                    'visit_request', 'visit_allowed', 'visit_accept', 'visit_deny', 'visit_revoke',
                    'visits_tab', 'targets_tab', 'targets_hint', 'targets_empty', 'targets_wait',
                    'target_current', 'target_selected', 'target_available', 'target_select',
                    'return_title', 'return_hint', 'return_empty', 'return_save',
                    'sign_remove', 'sign_cancel', 'sign_dimension', 'sign_icon', 'sign_icon_default',
                    'rename_title', 'rename_hint', 'rename_save', 'picture_title', 'picture_hint', 'picture_drawn',
                    'points_left', 'points_right',
                    *('picture.'+picture for picture in PICTURES)):
            assert 'gui.trailbound.'+key in lang
        for key in ('brush', 'thin', 'medium', 'thick', 'size', 'small', 'normal', 'large', 'opacity', 'stroke', 'soft', 'smooth', 'grain', 'grid', 'hints'):
            assert 'setting.trailbound.'+key in lang
        for key in entries:
            assert any(kind+'.trailbound.'+key in lang for kind in ('item','block')), key
    assert languages[0] == languages[1]
    for name in PACKS:
        item = json.loads((ASSETS/'items'/(name+'.json')).read_text())['model']
        assert item['property'] == MC+'display_context'
        assert item['cases'] == [{'when': 'gui', 'model': model('item/'+name)}]
        assert item['fallback'] == model('item/'+name+'_model')
        held = json.loads((ASSETS/'models/item'/(name+'_model.json')).read_text())
        assert held['elements']
        for box in held['elements']:
            assert all(0 <= a < b <= 16 for a,b in zip(box['from'], box['to'])), name
            assert len(box['faces']) == 6
            for face in box['faces'].values():
                assert all(0 <= t <= 16 for t in face['uv']), name
    for name in BEDS:
        states=variants(name)
        assert len(states)==(64 if name=='crew_quilt' else 16)
    assert len(variants('milestone'))==36
    for path in (ASSETS/'models').rglob('*.json'):
        data = json.loads(path.read_text())
        for image in data.get('textures', {}).values():
            if image.startswith(T):
                assert (ASSETS/'textures'/(image[len(T):]+'.png')).is_file(), image
        for box in data.get('elements', []):
            for face in box['faces'].values():
                assert face['texture'][1:] in data['textures'], path
    # A sign and the entire painted surface must stay in the same block.
    board = json.loads((DATA/'horizon/block/trail_sign.json').read_text())
    for side, suffix, x in (('right', '', 0), ('left', '_left', 4)):
        boxes = json.loads((ASSETS/f'models/block/trail_sign{suffix}.json').read_text())['elements']
        assert boxes[1]['from'] == [x,5.25,10] and boxes[1]['to'] == [x+12,12.75,12], side
        for box in boxes:
            assert all(0 <= a < b <= 16 for a,b in zip(box['from'], box['to'])), side
        expected = [[n / 16 for n in e['from'] + e['to']] for e in boxes[1:]]
        for facing in FACING:
            actual = board['shapes']['values'][f'{facing},{side}'][1:]
            assert all(abs(a - b) < 1e-5 for p, q in zip(actual, expected, strict=True)
                       for a, b in zip(p, q, strict=True)), (side, facing)
            expected = [[1-f,b,a,1-c,e,d] for a,b,c,d,e,f in expected]
    for name, (key, slot, values) in LOOKS.items():
        states = variants(name)
        assert len(states) == 4 * len(values) * (len(POINTS) if name == 'trail_sign' else 1)
        for variant in states.values():
            assert (ASSETS/'models'/(variant['model'][len(T):]+'.json')).is_file(), variant
        base = json.loads((ASSETS/f'models/block/{name}.json').read_text())
        assert base['textures'][slot] == T+f'block/{name}_{values[0]}'
    print(f'Trailbound: verified {len(entries)} recipes and catalog entries')


if __name__ == '__main__':
    verify(content())
