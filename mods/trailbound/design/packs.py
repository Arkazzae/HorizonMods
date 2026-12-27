"""Build collision boxes from the same model data used by the block entity renderer."""
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'mod/assets/trailbound'
SHAPES = (ROOT / 'mod/src/packs/shapes.rs').read_text()


def placed(name):
    kind = 'SACK' if name == 'sailcloth_sack' else name.split('_')[0].upper()
    body = SHAPES.split('const '+kind+':')[1].split('// Shoulder straps.')[0]
    boxes = [json.loads('['+line+']') for line in re.findall(r'Piece\((.+)\),', body)]
    base = min(lo[1] for lo, _, _ in boxes)
    height = max(hi[1] for _, hi, _ in boxes) - base
    scale = min(1., 16 / height)
    depth = (min(a[2] for a, _, _ in boxes) + max(b[2] for _, b, _ in boxes)) / 2

    def point(p):
        return [round(8 + p[0]*scale, 4), round((p[1]-base)*scale, 4), round(8 + (p[2]-depth)*scale, 4)]

    # The entity renderer handles the atlas at native resolution.
    model = {'textures': {'particle': 'trailbound:item/' + name}, 'elements': []}
    (ASSETS/'models/block'/(name+'.json')).write_text(json.dumps(model)+'\n')
    assert boxes and len(boxes) == body.count("Piece(")
    bounds = [min(point(a)[i] for a, _, _ in boxes)/16 for i in range(3)]
    bounds += [max(point(b)[i] for _, b, _ in boxes)/16 for i in range(3)]
    assert all(0 <= n <= 1 for n in bounds), (name, bounds)
    shapes = {}
    for direction in ['south','west','north','east']:
        shapes[direction] = [[round(n,6) for n in bounds]]
        a,b,c,d,e,f = bounds
        bounds = [1-f,b,a,1-c,e,d]
    return {'template':'minecraft:white_glazed_terracotta',
            'properties':{'hardness':0.6, 'explosion_resistance':1, 'sounds':'minecraft:white_wool',
                          'requires_tool':False, 'occludes':False, 'push_reaction':'IMMOVEABLE'},
            'shapes':{'properties':['facing'], 'values':shapes},
            'components':{'minecraft:max_stack_size':1}}
