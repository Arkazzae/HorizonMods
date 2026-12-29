import {test} from 'node:test';
import assert from 'node:assert/strict';
import {existsSync,readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {clashes} from '../../furnitureanddecor/design/lib/planes.mjs';
import {materials,pantry,pieces} from './pantry.mjs';
import {fills,glasses,hooks,lid,moved} from './pantry-models.mjs';

const root=fileURLToPath(new URL('../mod/',import.meta.url)),ns='foodandfestivities';
const data=root+'data/'+ns+'/',assets=root+'assets/'+ns+'/';
const json=path=>JSON.parse(readFileSync(path+'.json','utf8'));
const elements=id=>json(assets+'models/'+id).elements;
const sides=['north','south','west','east'];

test('every store keeps things of its own, and the kitchen can cook from all of them',()=>{
  const seen=new Map(),{values:storage}=json(root+'data/c/tags/block/kitchen_storage');
  for(const {id,caption} of pantry){
    // Longer names run out of the menu.
    for(const name of caption)assert.ok(name&&name.length<=28,id);
    const {values}=json(data+'tags/item/kept_in/'+id);
    assert.ok(values.length,id);
    for(const value of values){
      // Another mod may be missing, but a thing of the game or of this mod may not.
      const name=value.id??value;
      assert.equal(typeof value==='string',/^(#?minecraft|foodandfestivities):/.test(name),name);
      if(name.startsWith(ns+':'))assert.ok(existsSync(assets+'items/'+name.slice(ns.length+1)+'.json'),name);
      assert.ok(!seen.has(name),name+' belongs to '+seen.get(name)+' and '+id);
      seen.set(name,id);
    }
    const [{condition,entries:[entry]}]=json(data+'loot_table/blocks/'+id).pools;
    assert.deepEqual(entry.modifier.map(({type,include})=>[type,include]),[['minecraft:copy_components',['minecraft:custom_data']]],id);
    // Only the half with the contents drops, and no explosion may eat them.
    const halves=json(data+'horizon/block/'+id).state_properties?.half;
    assert.deepEqual(condition?.state,halves?{half:'lower'}:undefined,id);
    assert.ok(storage.includes(ns+':'+id),id);
  }
});

test('a pantry piece has a name, a recipe, an icon and an outline in every direction',()=>{
  for(const {id,recipe,wall} of pantry){
    for(const locale of ['pl_pl','en_us'])assert.ok(json(assets+'lang/'+locale)['block.'+ns+'.'+id]?.trim(),id);
    const {pattern,key,result}=json(data+'recipe/'+id);
    assert.deepEqual(pattern,recipe);
    assert.equal(result.id,ns+':'+id);
    assert.deepEqual([...new Set(pattern.join('').replaceAll(' ',''))].sort(),Object.keys(key).sort());
    for(const letter of Object.keys(key))assert.ok(materials[letter],letter);
    const {shapes,collision_shapes}=json(data+'horizon/block/'+id);
    for(const dir of sides)for(const [state,boxes] of Object.entries(shapes.values).filter(([state])=>state.startsWith(dir))){
      assert.ok(boxes.length,id+' '+state);
      for(const box of boxes)assert.ok([0,1,2].every(i=>0<=box[i]&&box[i]<box[i+3]&&box[i+3]<=1),id+' '+state);
      assert.equal(collision_shapes.values[state].length===0,!!wall,id+' '+state);
    }
    const {variants}=json(assets+'blockstates/'+id);
    for(const {model} of Object.values(variants))assert.ok(existsSync(assets+'models/'+model.split(':')[1]+'.json'),model);
    assert.ok(elements('block/'+id).length,id);
  }
});

test('nothing in the pantry lies in one plane and flickers',()=>{
  for(const {id} of pantry)assert.deepEqual(clashes(elements('block/'+id)),[],id);
  // The roll of the bread box meets its frame at every step.
  const frame=elements('pantry/bread_box_body');
  for(let way=0;way<=6;way+=.5){
    const roll=lid(way).flatMap(([part,by])=>moved(elements('pantry/bread_box_'+part),by));
    assert.deepEqual(clashes([...frame,...roll]),[],'bread box at '+way);
  }
});

test('a shut store looks the same in the hand and in the world',()=>{
  const places=boxes=>boxes.map(({from,to})=>[from,to].join()).sort();
  for(const [id,{leaves=[],spots=[]}] of Object.entries(pieces)){
    const part=name=>elements('pantry/'+id+'_'+name);
    const moving=id==='bread_box'?lid(0).flatMap(([name,by])=>moved(part(name),by)):leaves.flatMap(({part:name})=>part(name));
    assert.ok(moving.length,id);
    assert.deepEqual(places([...part('body'),...moving]),places(elements('block/'+id)),id);
    if(spots.length)assert.equal(spots.length,pantry.find(piece=>piece.id===id).keeps,id);
  }
});

test('every jar, hook and grain of spice has its look',()=>{
  const kept=id=>json(data+'tags/item/kept_in/'+id).values.map(value=>value.id??value);
  for(const id of ['storage_jars','spice_rack'])for(const name of kept(id))assert.ok(fills[name],name);
  assert.ok(fills['']);
  const places={storage_jars:glasses.jars,spice_rack:glasses.spices,herb_rack:hooks};
  for(const [id,list] of Object.entries(places))assert.equal(list.length,pantry.find(piece=>piece.id===id).keeps,id);
});
