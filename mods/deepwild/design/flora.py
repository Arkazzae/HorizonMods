"""States, shapes and loot of the plants that deep-freeze/plants.mjs draws."""
PLANTS = ['echo_blossom', 'cryococoon', 'ice_fan', 'frost_mimosa', 'winter_heart']
HARVEST = ['cryo_spores', 'echo_stamen', 'echo_pollen', 'mimosa_seeds',
           'fan_rim', 'fan_plate', 'winter_petal', 'cryo_larva']
WALL = ['echo_blossom', 'ice_fan']
DIRECTIONS = ['south', 'west', 'north', 'east']
# In pixels. A plant on a wall is described as it hangs on the north wall and grows south.
SHAPES = {'echo_blossom': [2, 2, 0, 14, 14, 11], 'ice_fan': [0, 0, 0, 16, 13, 10],
          'cryococoon': [4, 1, 4, 12, 16, 12], 'frost_mimosa': [2, 0, 2, 14, 13, 14],
          'winter_heart': [2, 0, 2, 14, 13, 14]}
PODS = ['closed', 'closed', 'pair', 'long']


def turned(box, times):
    for _ in range(times):
        x, y, z, X, Y, Z = box
        box = [16-Z, y, x, 16-z, Y, X]
    return [v/16 for v in box]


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
        shapes = dict(default=[turned(SHAPES[name], 0)])
        if name in WALL:
            shapes = dict(properties=['mount'], values={d: [turned(SHAPES[name], i)] for i, d in enumerate(DIRECTIONS)})
        collision = dict(default=[])
        if name == 'ice_fan':
            # Both fans can be stood on, the upper one only while it is spread.
            boxes = {}
            for i, direction in enumerate(DIRECTIONS):
                for stage in stages:
                    parts = [[0, 1, 0, 16, 4, 10]] + ([[1, 10, 0, 15, 12, 8]] if stage == 'open' else [])
                    boxes[direction+','+stage] = [turned(part, i) for part in parts]
            collision = dict(properties=['mount', 'phase'], values=boxes)
        definition = dict(template='minecraft:moss_carpet', properties=dict(
            occludes=False, hardness=.3, sounds='minecraft:azalea', light=5 if name in
            ('cryococoon', 'winter_heart') else 0), shapes=shapes, collision_shapes=collision)
        if props:
            definition.update(state_properties=props, default_state={k:v['values'][0] for k,v in props.items()})
        save(data, 'horizon/block/'+name, definition)
        def look(shape, **turn):
            path = f'models/block/{name}_{shape}.json'
            assert (art/path).is_file(), path
            return dict(model=f'deepwild:block/{name}_{shape}', **turn)

        variants = {}
        for stage in stages:
            for i, direction in enumerate(DIRECTIONS if name in WALL else [None]):
                state = ('phase='+stage if len(stages)>1 else '') + (',mount='+direction if direction else '')
                if name == 'echo_blossom':
                    # Drawn as if it grew up from a floor.
                    variants[state] = look(stage, x=90, y=(180+90*i) % 360)
                elif direction:
                    variants[state] = look(stage, y=90*i)
                else:
                    shapes_ = PODS if name == 'cryococoon' else [stage]*4
                    variants[state] = [look(shape, y=90*n) for n, shape in enumerate(shapes_)]
        save(art, 'blockstates/'+name, dict(variants=variants))
        save(art, 'items/'+name, dict(model=dict(type='minecraft:model',model='deepwild:block/'+name+('_open' if name == 'echo_blossom' else '_closed'))))
        result = {'cryococoon':'cryo_spores','ice_fan':'fan_plate'}.get(name,name)
        loot = drop('deepwild:'+result, 3 if name=='cryococoon' else 1)
        save(data,'loot_table/blocks/'+name,dict(type='minecraft:block',pools=[
            dict(rolls=1,condition=dict(type='minecraft:survives_explosion'),entries=[loot])]))
