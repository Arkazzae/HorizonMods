"""Publish recipe discoveries after the shared achievement tree has been built."""
import json
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / 'mod/data/trailbound'


def discovery(recipe, ingredients):
    # Each family starts with its defining ingredient (wool, leather, calcite,
    # etc.). A stick or an arrow is too generic to announce a recipe.
    key = ingredients[0]
    if key in ('minecraft:stick', 'minecraft:arrow'):
        key = ingredients[1]
    return {
        'criteria': {
            'ingredient': {
                'trigger': 'minecraft:inventory_changed',
                'conditions': {'items': [{'items': key}]},
            },
            'known': {
                'trigger': 'minecraft:recipe_unlocked',
                'conditions': {'recipes': recipe},
            },
        },
        'requirements': [['ingredient', 'known']],
        'rewards': {'recipes': [recipe]},
    }


def build():
    out = DATA / 'advancement/recipes/equipment'
    out.mkdir(parents=True, exist_ok=True)
    for path in (DATA / 'recipe').glob('*.json'):
        source = json.loads(path.read_text())
        recipe = 'trailbound:' + path.stem
        unlock = discovery(recipe, source.get('ingredients') or [*source['key'].values()])
        (out / path.name).write_text(json.dumps(unlock) + '\n')

    # Discover both families in survival without ever possessing the product.
    for name, starter in [('caver_backpack', 'leather'), ('travel_sleeping_bag', 'white_wool')]:
        unlock = json.loads((out / (name + '.json')).read_text())
        assert unlock['rewards']['recipes'] == ['trailbound:' + name]
        assert ['ingredient', 'known'] in unlock['requirements']
        assert unlock['criteria']['ingredient']['conditions']['items'] == [{'items': 'minecraft:' + starter}]


if __name__ == '__main__':
    build()
