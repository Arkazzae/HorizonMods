"""Compile the garment table, atlas windows and recipes for the two sides."""
import csv
import json
import re
from pathlib import Path
from shutil import rmtree

ROOT = Path(__file__).resolve().parent
MOD = ROOT.parent / 'mod'
ART = MOD / 'assets/wardrobe'
DATA = MOD / 'data/wardrobe'
SHARED = MOD / 'data/c'
SLOTS = {
    'hat': ('Head', 'Głowa'), 'scarf': ('Neck', 'Szyja'),
    'sweater': ('Torso', 'Tułów'), 'pants': ('Trousers', 'Spodnie'),
    'boots': ('Boots', 'Buty'), 'mittens': ('Hands', 'Dłonie'),
    'ornament': ('Ornament', 'Ozdoba'),
}
BONES = {'Head': [0, 24, 0], 'Body': [0, 24, 0],
         'LeftArm': [5, 22, 0], 'RightArm': [-5, 22, 0],
         'LeftLeg': [2, 12, 0], 'RightLeg': [-2, 12, 0]}

# The five body layers, in slot order. Career outfits also include a belt.
BODY = ('scarf', 'sweater', 'pants', 'boots', 'mittens')
CAREERS = {
    'fisher': ('Fishing Outfit', 'Strój rybaka'),
    'forager': ('Forager’s Outfit', 'Strój grzybiarza'),
    'captain': ('Captain’s Outfit', 'Strój kapitana'),
    'gardener': ('Gardener’s Outfit', 'Strój ogrodniczki'),
    'mage': ('End Mage’s Outfit', 'Strój maga Endu'),
    'mechanic': ('Mechanic’s Outfit', 'Strój mechanika'),
    'miner': ('Miner’s Outfit', 'Strój górnika'),
    'ranger': ('Ranger’s Outfit', 'Strój tropiciela'),
}
# The winter pieces predate the outfits. Each pair of trousers and boots
# shares a name, while scarves and mittens go with several sweaters.
WINTER = {
    'santa': ('Santa Suit', 'Strój Mikołaja', 'striped_scarf', 'snowflake_sweater', 'mittens'),
    'elf': ('Elf Outfit', 'Strój elfa', 'green_striped_scarf', 'tree_sweater', 'green_mittens'),
    'polar': ('Polar Outfit', 'Strój polarny', 'snowman_scarf', 'snowman_sweater', 'navy_mittens'),
    'reindeer': ('Reindeer Outfit', 'Strój renifera', 'cream_striped_scarf', 'reindeer_sweater', 'cream_mittens'),
    'nordic': ('Nordic Outfit', 'Strój norweski', 'striped_scarf', 'nordic_sweater', 'cream_mittens'),
    'lights': ('Light-Up Outfit', 'Strój ze światełkami', 'navy_striped_scarf', 'light_up_sweater', 'navy_mittens'),
}


def outfits(rows):
    """Use exactly the same pieces for the recipe, icon and worn layers."""
    slots = {row['id']: row['slot'] for row in rows}

    def outfit(name, en, pl, layers):
        expected = BODY + ('ornament',) if name in CAREERS else BODY
        assert tuple(slots[item] for item in layers) == expected, name
        layers = ['wardrobe:' + item for item in layers]
        return dict(id=name + '_outfit', slot='sweater', en_us=en, pl_pl=pl,
                    layers=layers, ingredients=' '.join(layers))

    for name, (en, pl) in CAREERS.items():
        yield outfit(name, en, pl, [f'{name}_{slot}' for slot in (*BODY, 'ornament')])
    for name, en, pl in [('sloth', 'Sloth Outfit', 'Strój leniwca'),
                         ('exterminator', 'Exterminator’s Outfit', 'Strój tępiciela'),
                         ('larva', 'Larva Costume', 'Przebranie larwy')]:
        yield outfit(name, en, pl, [f'{name}_{slot}' for slot in BODY])
    for colour, en, pl in [('rose', 'Rose Sloth Outfit', 'Różany strój leniwca'),
                           ('honey', 'Honey Sloth Outfit', 'Miodowy strój leniwca')]:
        layers = [f'sloth_{slot}_{colour}' if slot in ('scarf', 'sweater')
                  else f'sloth_{slot}' for slot in BODY]
        row = outfit('sloth', en, pl, layers)
        row['id'] += '_' + colour
        yield row
    for name, (en, pl, scarf, sweater, mittens) in WINTER.items():
        yield outfit(name, en, pl, [scarf, sweater, name + '_pants', name + '_boots', mittens])


def save(folder, path, value):
    file = folder / (path + '.json')
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n', encoding='utf8')


def vector(xyz):
    assert len(xyz) == 3
    return str(list(map(float, xyz)))


def piece(parts, index):
    part = parts[index]
    bone = part['bone']
    parent = part.get('parent')
    if parent is not None:
        assert 0 <= parent < index and parts[parent]['bone'] == bone
    pivot = part.get('pivot', BONES[bone])
    glow = part.get('glow', 0)
    rest = part.get('rotation', [0, 0, 0])
    sway = part.get('sway', 'Still')
    blink = part.get('blink', 0)
    assert blink in (0, 1, 2) and 0 <= glow < 15
    result = [f'Piece {{ bone: HumanoidPart::{bone}, pivot: {vector(pivot)},',
              f'parent: {"None" if parent is None else f"Some({parent})"},',
              f'rest: {vector(rest)}, sway: Sway::{sway}, blink: {blink}, glow: {glow},',
              'models: Default::default(), boxes: &[']
    for lo, hi, grow, *uv in part['boxes']:
        assert all(b-a+2*grow > 0 for a,b in zip(lo,hi))
        assert len(uv) == 5
        for x,y,w,h in uv:
            assert 0 <= x < x+w <= 256 and 0 <= y < y+h <= 256
        result.append(f'Cuboid({vector(lo)}, {vector(hi)}, {float(grow)}, {uv}),')
    result.append(']},')
    return '\n'.join(result)


def recipe(text):
    """Things of the game need no namespace. `#` stands for a garment in any colour."""
    result = []
    for token in text.split():
        name, _, count = token.partition('*')
        assert re.fullmatch('(#?[a-z]+:)?[a-z_]+', name)
        result += [name if ':' in name else 'minecraft:' + name] * int(count or 1)
    assert 1 <= len(result) <= 9
    return result


def dependencies(ingredients):
    return {item.lstrip('#').split(':')[0] for item in ingredients} - {'minecraft', 'wardrobe'}


def needs(ingredients, required):
    """An outfit inherits the dependencies shared by all recipes of each piece."""
    mods = dependencies(ingredients)
    for item in ingredients:
        mods.update(required.get(item, ()))
    conditions = [{'type': 'neoforge:mod_loaded', 'modid': mod} for mod in sorted(mods)]
    return {'neoforge:conditions': conditions} if conditions else {}


def build():
    with (ROOT / 'garments.csv').open(encoding='utf8', newline='') as f:
        rows = list(csv.DictReader(f))
    patterns = json.loads((ROOT / 'patterns.json').read_text())
    for outfit in ('fisher', 'forager', 'sloth', 'exterminator', 'larva'):
        patterns.update(json.loads((ROOT / f'{outfit}.json').read_text()))
        assert (ART / f'textures/entity/{outfit}.png').is_file()
    assert {row['id'] for row in rows} == patterns.keys()
    assert {row['slot'] for row in rows} == SLOTS.keys()
    required = {'wardrobe:' + row['id']: set.intersection(*(
        dependencies(recipe(text)) for text in row['ingredients'].split('|')
    )) for row in rows}
    complete = list(outfits(rows))
    rows = ([row for row in rows if row['slot'] == 'hat'] + complete
            + [row for row in rows if row['slot'] != 'hat'])
    ids = ['wardrobe:' + row['id'] for row in rows]
    assert len(set(ids)) == len(rows) <= 255  # Appearance stores one byte per slot.
    for slot in SLOTS:
        assert (ART / f'textures/gui/sprites/slot/{slot}.png').is_file()
    assert (ART / 'textures/entity/cloth.png').is_file()
    for folder in (DATA, SHARED, ART/'items', ART/'models', ART/'lang'):
        if folder.is_dir():
            rmtree(folder)
    locales = ('en_us', 'pl_pl')
    for index, lang in enumerate(locales):
        names = {f'item.wardrobe.{row["id"]}': row[lang] for row in rows}
        names.update({f'gui.wardrobe.{slot}': pair[index] for slot,pair in SLOTS.items()})
        names['gui.wardrobe.outfit'] = ('Outfit', 'Strój')[index]
        names['gui.wardrobe.back'] = ('Back', 'Plecy')[index]
        names['itemGroup.wardrobe'] = ('Wardrobe', 'Garderoba')[index]
        names['tooltip.wardrobe.outfit'] = ('Complete outfit', 'Kompletny strój')[index]
        names['tooltip.wardrobe.piece'] = (
            'Wear alone or craft into an outfit', 'Załóż osobno lub połącz w strój')[index]
        names['tooltip.wardrobe.back'] = (
            'Shares the backpack slot', 'Zajmuje miejsce plecaka')[index]
        names['tooltip.wardrobe.weatherfront'] = (
            'Keeps you warm with Weatherfront', 'Grzeje z modem Weatherfront')[index]
        assert all(names.values())
        save(ART, 'lang/' + lang, names)
    save(DATA, 'horizon/creative_tab/wardrobe', {
        'title': 'itemGroup.wardrobe', 'icon': 'wardrobe:ranger_hat', 'items': ids})
    save(DATA, 'tags/item/back_accessories', {'replace': False, 'values': [
        'wardrobe:' + row['id'] for row in rows if row['slot'] == 'ornament']})
    # Coat racks and other furniture ask these tags how to hold a garment.
    hats = {row['id'] for row in rows if row['slot'] == 'hat'}
    for tag, chosen in (('hats', True), ('clothes', False)):
        save(SHARED, 'tags/item/' + tag, {'replace': False, 'values': [
            'wardrobe:' + row['id'] for row in rows if (row['id'] in hats) == chosen]})
    recipes = set()
    source = ['// Generated from design/garments.csv and design/patterns.json.',
              'static GARMENTS: LazyLock<Vec<Garment>> = LazyLock::new(|| vec![']
    for row in sorted(rows, key=lambda r: r['id']):
        name, slot = row['id'], row['slot']
        layers = row.get('layers', [])
        icon = layers[1].removeprefix('wardrobe:') if layers else name
        assert re.fullmatch('[a-z_]+', name)
        assert (ART / f'textures/item/{icon}.png').is_file()
        save(DATA, 'horizon/item/' + name,
             {'template':'minecraft:feather', 'max_stack_size': 1})
        for index, text in enumerate(row['ingredients'].split('|')):
            ingredients = recipe(text)
            signature = tuple(sorted(ingredients))
            assert signature not in recipes, name
            recipes.add(signature)
            save(DATA, f'recipe/{name}{"_again" * index}', {**needs(ingredients, required),
                 'type': 'minecraft:crafting_shapeless',
                 'category': 'equipment', 'ingredients': ingredients,
                 'result': {'id': 'wardrobe:' + name, 'count': 1}})
            for tag in {item for item in ingredients if item[0] == '#'}:
                family = tag.removeprefix('#wardrobe:')
                colours = [i for i in ids if re.fullmatch(f'wardrobe:{family}(_[a-z]+)?', i)]
                assert len(colours) > 1
                save(DATA, 'tags/item/' + family, {'values': colours})
        save(ART, 'models/item/' + name, {'parent': 'minecraft:item/generated',
             'textures': {'layer0': 'wardrobe:item/' + icon}})
        save(ART, 'items/' + name, {'model': {'type': 'minecraft:model',
             'model': 'wardrobe:item/' + name}})
        parts = [] if layers else patterns[name]
        assert parts or layers
        source.append(f'Garment {{ id: "wardrobe:{name}", slot: Slot::{slot.title()}, '
                      f'layers: &{json.dumps(layers)}, parts: vec![')
        source.extend(piece(parts, i) for i in range(len(parts)))
        source.append(']},')
    source.append(']);\n')
    (MOD / 'src/patterns.rs').write_text('\n'.join(source), encoding='utf8')
    print(f'Wardrobe: {len(patterns)} pieces, {len(complete)} outfits and {len(recipes)} recipes')


if __name__ == '__main__':
    build()
