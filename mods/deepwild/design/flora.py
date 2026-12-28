"""One texel per model unit, using the five atlas plants' original tiles."""
PLANTS = ['echo_blossom', 'cryococoon', 'ice_fan', 'frost_mimosa', 'winter_heart']
HARVEST = ['cryo_spores', 'echo_stamen', 'echo_pollen', 'mimosa_seeds',
           'fan_rim', 'fan_plate', 'winter_petal', 'cryo_larva']
WALL = ['echo_blossom', 'ice_fan']
DIRECTIONS = ['south', 'west', 'north', 'east']


def model(name, stage):
    elements = []
    textures = {}

    def face(tile, w, h, x=0, y=0, turn=0):
        textures[tile] = 'deepwild:block/' + tile
        return dict(texture='#' + tile, uv=[x, y, x+w, y+h], rotation=turn)

    def box(a, b, tile, top=None, offset=0, axis=None, angle=0, pivot=None):
        w, h, d = [j-i for i, j in zip(a, b)]
        faces = {}
        if w and h:
            faces.update(south=face(tile, w, h), north=face(tile, w, h))
        if d and h:
            faces.update(east=face(tile, d, h), west=face(tile, d, h))
        if w and d:
            faces.update(up=face(top or tile, w, d, (16-w)/2 if offset else 0, offset),
                         down=face('fan_base' if top == 'fan_top' else tile, w, d))
        part = {'from': a, 'to': b, 'faces': faces}
        if angle:
            part['rotation'] = dict(axis=axis, angle=angle, origin=pivot)
        elements.append(part)
        return faces

    opened = stage == 'open'
    moving = stage in ('rising', 'folding')
    if name == 'echo_blossom':
        box([0, 0, 0.1], [16, 16, 0.1], 'echo_root')
        box([5, 5, 0], [11, 11, 4], 'stem')
        if stage != 'spent':
            box([6, 6, 4], [10, 10, 6], 'echo_gold')
        for side in (-1, 1):
            for horizontal in (True, False):
                for tip in (True, False):
                    if tip and stage == 'spent':
                        continue
                    w, h, tile = (4, 5, 'echo_filament') if tip else (9, 8, 'echo_leaf')
                    z = (4 if moving else 5) if tip else 2
                    low = 10 if side > 0 else 6-h
                    angle = 0 if opened else 22.5 if moving else 45 if tip else 22.5
                    if horizontal:
                        a, b = [low, 8-w/2, z], [low+h, 8+w/2, z]
                        turn, axis, pivot = (90 if side > 0 else 270), 'y', [8+2*side, 8, z]
                        angle *= -side
                    else:
                        a, b = [8-w/2, low, z], [8+w/2, low+h, z]
                        turn, axis, pivot = (0 if side > 0 else 180), 'x', [8, 8+2*side, z]
                        angle *= side
                    faces = box(a, b, tile, axis=axis, angle=angle, pivot=pivot)
                    for key in faces:
                        faces[key] = face(tile, w, h, turn=turn)
    elif name == 'cryococoon':
        box([6, 14, 6], [10, 16, 10], 'stem')
        box([5, 13, 5], [11, 14, 11], 'cap')
        box([4, 3, 4], [12, 13, 12], 'cryo_shell', 'cap')
        box([6, 1, 6], [10, 3, 10], 'cap')
        for angle in (-45, 45):
            box([0, 1, 8], [16, 15, 8], 'cryo_strand', axis='y', angle=angle, pivot=[8]*3)
    elif name == 'ice_fan':
        for x, y, size in [(8, 4, 1), (6, 12, .75)]:
            box([x-3, y-3, 0], [x+3, y+1, 2], 'stem')
            for w, d, start in [(16, 5, 0), (12, 3, 5), (8, 2, 8)]:
                if stage == 'spent' and start == 8:
                    continue
                a = [x-w*size/2, y-3*size, start*size]
                b = [x+w*size/2, y, (start+d)*size]
                faces = box(a, b, 'fan_edge', 'fan_top', start, 'x',
                            (22.5 if moving else 45) if y == 12 and not opened else 0, [x, y, 0])
                faces['up'] = face('fan_top', w, d, (16-w)/2, start)
    elif name == 'frost_mimosa':
        box([5, 0, 5], [11, 3, 11], 'stem')
        if stage != 'spent':
            box([6, 3, 6], [10, 5 if opened else 4, 10], 'seed')
        for sign in (-1, 1):
            # Two axes, folded against the stem or lowered to expose the seeds.
            n = 8+(3 if moving else 2)*sign
            angle = 45 if opened else 22.5
            box([4, 0, n], [12, 14, n], 'mimosa_leaf', axis='x', angle=angle*sign, pivot=[8, 0, n])
            box([n, 0, 4], [n, 14, 12], 'mimosa_leaf', axis='z', angle=-angle*sign, pivot=[n, 0, 8])
    else:
        for angle in (-45, 45):
            box([0, 0, 8], [16, 16, 8], 'winter_leaves', axis='y', angle=angle, pivot=[8]*3)
        y = 10 if opened else 8.5 if moving else 7
        box([5, y-3, 5], [11, y+3, 11], 'winter_core', axis='y', angle=45 if opened else 22.5 if moving else 0, pivot=[8]*3)
    # A thin, irregular frost footprint connects each root to its support.
    if name == 'ice_fan':
        box([0, 0, .04], [16, 16, .04], 'rime')
    elif name not in WALL:
        y = 15.96 if name == 'cryococoon' else .04
        box([0, y, 0], [16, y, 16], 'rime')
    textures['particle'] = next(iter(textures.values()))
    return dict(parent='minecraft:block/block', textures=textures, elements=elements)


def build(save, data, art, drop):
    for name in HARVEST:
        save(data, 'horizon/item/'+name, dict(template='minecraft:feather'))
        save(art, 'models/item/'+name, dict(parent='minecraft:item/generated',
             textures=dict(layer0='deepwild:item/'+name)))
        save(art, 'items/'+name, dict(model=dict(type='minecraft:model', model='deepwild:item/'+name)))
        assert (art/'textures/item'/(name+'.png')).is_file()
    for name in PLANTS:
        stages = ['closed', 'rising', 'open', 'folding', 'spent'] if name != 'cryococoon' else ['closed']
        props = dict(phase=dict(type='enum', values=stages)) if len(stages) > 1 else {}
        if name in WALL:
            props['mount'] = dict(type='enum', values=DIRECTIONS)
        shapes = dict(default=[[.1, 0, .1, .9, 1, .9]])
        collision = dict(default=[])
        if name == 'ice_fan':
            # Rotate collision along with the two shelf models.
            boxes = {}
            for i, direction in enumerate(DIRECTIONS):
                for stage in stages:
                    parts = [[0, 1, 0, 16, 4, 8 if stage == 'spent' else 10]]
                    if stage == 'open':
                        parts.append([0, 9.75, 0, 12, 12, 7.5])
                    for _ in range(i):
                        parts = [[16-Z, y, x, 16-z, Y, X] for x, y, z, X, Y, Z in parts]
                    boxes[direction+','+stage] = [[v/16 for v in b] for b in parts]
            collision = dict(properties=['mount','phase'], values=boxes)
        definition = dict(template='minecraft:moss_carpet', properties=dict(
            occludes=False, hardness=.3, sounds='minecraft:azalea', light=5 if name in
            ('cryococoon', 'winter_heart') else 0), shapes=shapes, collision_shapes=collision)
        if props:
            definition.update(state_properties=props, default_state={k:v['values'][0] for k,v in props.items()})
        save(data, 'horizon/block/'+name, definition)
        variants = {}
        for stage in stages:
            mesh = model(name, stage)
            for path in mesh['textures'].values():
                assert (art/'textures'/(path.split(':')[1]+'.png')).is_file()
            key = name+'_'+stage
            save(art, 'models/block/'+key, mesh)
            for i, direction in enumerate(DIRECTIONS if name in WALL else [None]):
                state = ('phase='+stage if len(stages)>1 else '') + (',mount='+direction if direction else '')
                variants[state] = dict(model='deepwild:block/'+key, y=90*i)
        save(art, 'blockstates/'+name, dict(variants=variants))
        save(art, 'items/'+name, dict(model=dict(type='minecraft:model',model='deepwild:block/'+name+'_closed')))
        result = {'cryococoon':'cryo_spores','ice_fan':'fan_plate'}.get(name,name)
        loot = drop('deepwild:'+result, 3 if name=='cryococoon' else 1)
        save(data,'loot_table/blocks/'+name,dict(type='minecraft:block',pools=[
            dict(rolls=1,condition=dict(type='minecraft:survives_explosion'),entries=[loot])]))
