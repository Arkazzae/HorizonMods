import {readFileSync,readdirSync,writeFileSync} from 'node:fs';

const decimal=n=>Number.isInteger(n)?n+'.0':String(n);

// Keep spawning, rendering and Creative in the same order. Entity JSON owns the
// physical dimensions and combat stats used by both Horizon and the Rust code.
export function registerSpecies(root,ns,put){
  const species=readFileSync(new URL('species.txt',import.meta.url),'utf8').trim().split(/\s+/);
  const assets='assets/'+ns+'/',registry='data/'+ns+'/horizon/';
  const types=root+registry+'entity_type/';
  const pending=new Set(readdirSync(types).filter(file=>file.endsWith('.json')));
  const eggs=[],kinds=[],models=[],modules=[];
  let seat;
  for(const id of species){
    if(!/^[a-z][a-z0-9_]*$/.test(id)||!pending.delete(id+'.json')){
      throw Error('Invalid, missing or duplicate entity type '+id);
    }
    const type=JSON.parse(readFileSync(types+id+'.json'));
    const {width,height,attributes}=type;
    if(id==='feathered_raptor')seat=type.passenger_attachments[0].map(decimal);
    const damage=attributes['minecraft:attack_damage'];
    // Tamed raptors can stay in a peaceful world. Wild raptors remain hostile.
    const peaceful=type.allowed_in_peaceful&&id!=='feathered_raptor';
    kinds.push('    Kind { id: "'+ns+':'+id+'", width: '+decimal(width)+', height: '+decimal(height)+
      ', damage: '+decimal(damage)+', peaceful: '+peaceful+' },');
    modules.push('#[rustfmt::skip]\nmod '+id+';');
    models.push('    &'+id+'::'+id.toUpperCase()+',');
    if(id==='biting_present')continue;
    const egg=id+'_spawn_egg',texture=ns+':item/'+egg;
    put(registry+'item/'+egg+'.json',{
      template:'minecraft:pig_spawn_egg',components:{'minecraft:entity_data':{id:ns+':'+id}},
    });
    put(assets+'items/'+egg+'.json',{model:{type:'minecraft:model',model:texture}});
    put(assets+'models/item/'+egg+'.json',{parent:'minecraft:item/generated',textures:{layer0:texture}});
    eggs.push(ns+':'+egg);
  }
  if(pending.size)throw Error('Missing from species.txt: '+[...pending].join(', '));
  writeFileSync(root+'src/kinds.rs',
    'pub static SPECIES: [Kind; '+kinds.length+'] = [\n'+kinds.join('\n')+'\n];\n'+
    '#[cfg(test)] pub const RAPTOR_SEAT: [f32; 3] = ['+seat.join(', ')+'];\n');
  writeFileSync(root+'src/models/species_models.rs',modules.join('\n')+'\n'+
    'pub static MODELS: [&Model; '+models.length+'] = [\n'+models.join('\n')+'\n];\n');
  return eggs;
}
