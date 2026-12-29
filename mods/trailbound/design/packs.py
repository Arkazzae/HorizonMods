"""Build held models and collision boxes from the block entity geometry."""
import json
from pathlib import Path
import re
from shutil import copyfile
import struct

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'mod/assets/trailbound'
SHAPES = (ROOT / 'mod/src/packs/shapes.rs').read_text()


def pack_texture():
    # The item renderer resolves only item and block sprites. Keep the whole
    # rectangular atlas, including its last row, at the worn model's resolution.
    source = ASSETS/'textures/entity/packs.png'
    with source.open('rb') as png:
        png.seek(16)
        assert struct.unpack('>II', png.read(8)) == (320, 304)
    copyfile(source, ASSETS/'textures/item/packs.png')


def held(boxes, point):
    def face(window, flip_u=False, flip_v=False):
        # packs/model.rs maps the same texel axes to opposite sides. JSON
        # faces reverse U on east and north, and V on the underside.
        tile, x, y, w, h = window
        assert 0 <= tile < 20*19 and 0 <= x < x+w <= 16 and 0 <= y < y+h <= 16
        u = 16 * (tile % 20) + x
        v = 16 * (tile // 20) + y
        u0, u1 = (u+0.02)/20, (u+w-0.02)/20
        v0, v1 = (v+0.02)/19, (v+h-0.02)/19
        if flip_u:
            u0, u1 = u1, u0
        if flip_v:
            v0, v1 = v1, v0
        return {'texture': '#pack', 'uv': [round(n, 6) for n in (u0, v0, u1, v1)]}

    def show(rotation, height, size):
        return {'rotation': rotation, 'translation': [0, height, 0], 'scale': [size]*3}

    elements = []
    for lo, hi, (top, side, front, back) in boxes:
        elements.append({'from': point(lo), 'to': point(hi), 'faces': {
            'up': face(top), 'down': face(top, flip_v=True),
            'east': face(side, flip_u=True), 'west': face(side),
            'south': face(front), 'north': face(back, flip_u=True),
        }})
    display = {'ground': show([0, 0, 0], 3, 0.25), 'fixed': show([0, 180, 0], 0, 0.5)}
    for hand in ('right', 'left'):
        # Use the same dimensions as the placed bag. Leave room in front of
        # the camera by moving it forward rather than scaling the model down.
        display[f'firstperson_{hand}hand'] = {
            'rotation': [0, -25, 0], 'translation': [3, 6, -10], 'scale': [1, 1, 1]}
        display[f'thirdperson_{hand}hand'] = {
            'rotation': [75, 180, 0], 'translation': [4, 2.5, 2], 'scale': [1, 1, 1]}
    return {'textures': {'pack': 'trailbound:item/packs'}, 'display': display, 'elements': elements}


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
    (ASSETS/'models/item'/(name+'_model.json')).write_text(json.dumps(held(boxes, point))+'\n')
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
