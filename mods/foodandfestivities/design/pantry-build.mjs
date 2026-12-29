// Writes the pantry: blocks, models, drops, recipes, tags and the constants for the mod.
import {facingShapes} from '../../furnitureanddecor/design/lib/model.mjs';
import {framing} from '../../furnitureanddecor/design/lib/icons.mjs';
import {rust} from '../../furnitureanddecor/design/lib/moving.mjs';
import {texturePng} from '../../furnitureanddecor/design/lib/png.mjs';
import {limit,materials,pantry,pieces,words} from './pantry.mjs';
import {filling,glasses,hooks,pantryModels,roll} from './pantry-models.mjs';

const facing=['south','west','north','east'];
const clip=(box,y)=>box.map((v,i)=>i%3===1?Math.max(0,Math.min(16,v-y)):v);

/** `out` holds the helpers of `native.mjs`. Returns the code of the mod. */
export function buildPantry({ns,assets,data,write,json,text,declare,recipe,props}){
  const key=id=>ns+':'+id,models=new Map();
  const skin=(id,pixels)=>write(assets+'textures/block/'+id+'.png',texturePng([pixels]));
  pantryModels((id,model)=>{
    models.set(id,model);
    json(assets+'models/'+(id.includes('/')?id:'block/'+id),model);
  },skin,ns);
  const fills=filling(skin,ns);
  json(data+'horizon/menu/store',{slots:1});
  for(const {id,keeps,sounds,outline,tall,wall,opens,recipe:pattern,items} of pantry){
    const halves=tall?{lower:0,upper:16}:{lower:0};
    // One outline for each value of a property.
    const by=(property,outlines)=>({properties:['facing',property],values:Object.fromEntries(Object.entries(outlines).flatMap(([value,boxes])=>
      Object.entries(facingShapes(boxes).values).map(([dir,list])=>[dir+','+value,list])))});
    const shape=boxes=>tall?by('half',Object.fromEntries(Object.entries(halves).map(([half,y])=>[half,boxes.map(box=>clip(box,y))]))):facingShapes(boxes);
    const states={...opens?{alternate:{type:'boolean'}}:{},...tall?{half:{type:'enum',values:Object.keys(halves)}}:{}};
    declare(id,{template:'minecraft:white_glazed_terracotta',properties:props(sounds),shapes:shape([outline]),
      // Nobody bumps into what hangs on a wall.
      collision_shapes:wall?facingShapes([]):shape([outline]),
      ...Object.keys(states).length?{state_properties:states,default_state:{...opens?{alternate:'false'}:{},...tall?{half:'lower'}:{}}}:{}},true);
    const body=key(models.has('pantry/'+id+'_body')?'pantry/'+id+'_body':'block/'+id),variants={};
    if(tall)json(assets+'models/pantry/'+id+'_upper',{textures:{particle:models.get(id).textures[models.get(id).textures.particle.slice(1)]},elements:[]});
    for(const [i,dir] of facing.entries())for(const half of Object.keys(halves))for(const open of opens?['false','true']:[null]){
      const state=[...open?['alternate='+open]:[],'facing='+dir,...tall?['half='+half]:[]].join(',');
      variants[state]=half==='upper'?{model:key('pantry/'+id+'_upper')}:{model:body,...i?{y:i*90}:{}};
    }
    json(assets+'blockstates/'+id,{variants});
    json(assets+'models/item/'+id,{parent:key('block/'+id),display:{gui:framing(models.get(id).elements,[22,28,0],15.4)}});
    json(assets+'items/'+id,{model:{type:'minecraft:select',property:'minecraft:display_context',
      cases:[{when:'gui',model:{type:'minecraft:model',model:key('item/'+id)}}],fallback:{type:'minecraft:model',model:key('block/'+id)}}});
    // A store never loses what it keeps: its contents move with the block, whatever breaks it.
    const kept={modifier:[{type:'minecraft:copy_components',source:'block_entity',include:['minecraft:custom_data']}]};
    const condition=tall?{type:'minecraft:match_block',blocks:key(id),state:{half:'lower'}}:null;
    json(data+'loot_table/blocks/'+id,{type:'minecraft:block',pools:[{rolls:1,...condition?{condition}:{},entries:[{type:'minecraft:item',name:key(id),...kept}]}]});
    recipe(id,{type:'minecraft:crafting_shaped',category:'misc',pattern,
      key:Object.fromEntries([...new Set(pattern.join('').replaceAll(' ',''))].map(letter=>[letter,materials[letter]])),result:{id:key(id)}});
    json(data+'tags/item/kept_in/'+id,{replace:false,values:items});
  }
  for(const {id,caption} of pantry)text(ns+'.store.'+id,...caption);
  for(const [id,both] of Object.entries(words))text(ns+'.'+id,...both);
  json('data/c/tags/block/kitchen_storage',{replace:false,values:pantry.map(({id})=>key(id))});

  const quote=JSON.stringify,number=v=>Number.isInteger(v)?v+'.0':String(+v.toFixed(5));
  const list=values=>'['+values.map(number).join(', ')+']',part=name=>key('pantry/bread_box_'+name);
  return 'use crate::household::{Leaf, Piece, Spot};\n'+
    '/// The number of kinds that fit into each store, and the most of one kind.\n'+
    'pub const STORES: &[(&str, usize)] = &['+pantry.map(({id,keeps})=>'('+quote(id)+', '+keeps+')').join(', ')+'];\n'+
    'pub const STORE_LIMIT: u32 = '+limit+';\n'+
    rust(ns,pieces,[...new Set(roll.slats),'grip'].map(part),'pantry')+
    '/// The slats of the bread box from the lowest up, and their track as heights and depths, in sixteenths.\n'+
    'pub const SLATS: &[&str] = &'+quote(roll.slats.map(part))+';\n'+
    'pub const GRIP: &str = '+quote(part('grip'))+';\n'+
    'pub const TRACK: &[[f32; 2]] = &['+roll.track.map(list).join(', ')+'];\n'+
    '/// Each jar with its corner, its width and the height of its filling, in sixteenths.\n'+
    'pub const JARS: &[[f32; 5]] = &['+glasses.jars.map(([x,h,z])=>list([x,0,z,5,h-1])).join(', ')+'];\n'+
    'pub const SPICES: &[[f32; 5]] = &['+glasses.spices.map(([x,y,z,w])=>list([x,y,z,w,2])).join(', ')+'];\n'+
    '/// A filling: its item, and the sprite and the texels of its side and its top.\n'+
    'pub struct Fill {\n    pub item: &\'static str,\n    pub side: (&\'static str, [f32; 4]),\n    pub top: (&\'static str, [f32; 4]),\n}\n'+
    'pub const FILLS: &[Fill] = &[\n'+fills.map(({name,side,top})=>
      '    Fill { item: '+quote(name)+', side: ('+quote(side[0])+', '+list(side[1])+'), top: ('+quote(top[0])+', '+list(top[1])+') },').join('\n')+'\n];\n'+
    'pub const HOOKS: &[[f32; 3]] = &['+hooks.map(p=>list(p.map(v=>v/16))).join(', ')+'];\n';
}
