import './gear.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';

const read=path=>JSON.parse(readFileSync(new URL('../mod/'+path+'.json',import.meta.url)));
const data='data/friendsandfoes/', assets='assets/friendsandfoes/';
const group=read(data+'horizon/creative_tab/animals').items;
const gear=group.filter(id=>!id.endsWith('_spawn_egg'));
test('spawn eggs resolve to registered creatures, translated names and textures',()=>{
  assert.equal(new Set(group).size,group.length);
  const eggs=readdirSync(new URL('../mod/'+data+'horizon/item/',import.meta.url))
    .filter(file=>file.endsWith('_spawn_egg.json'))
    .map(file=>'friendsandfoes:'+file.slice(0,-5));
  assert.deepEqual(group.filter(id=>id.endsWith('_spawn_egg')).sort(),eggs.sort());
  assert.ok(!group.includes('friendsandfoes:biting_present_spawn_egg'));
  for(const egg of eggs){
    const id=egg.split(':')[1];
    const entity=read(data+'horizon/item/'+id).components['minecraft:entity_data'].id;
    read(data+'horizon/entity_type/'+entity.split(':')[1]);
    const ref=read(assets+'items/'+id).model.model;
    const texture=read(assets+'models/'+ref.split(':')[1]).textures.layer0;
    readFileSync(new URL('../mod/'+assets+'textures/'+texture.split(':')[1]+'.png',import.meta.url));
    for(const lang of ['en_us','pl_pl']){
      const names=read(assets+'lang/'+lang);
      assert.ok(names['item.'+egg.replace(':','.')],egg);
      assert.ok(names['entity.'+entity.replace(':','.')],entity);
    }
  }
});
test('each wildlife tool has a localized name, sprite, texture and held mesh',()=>{
  for(const key of gear){
    const id=key.split(':')[1];
    if(id==='vine_rope')read(data+'horizon/block/'+id);
    else read(data+'horizon/item/'+id);
    for(const lang of ['en_us','pl_pl'])assert.ok(read(assets+'lang/'+lang)['item.friendsandfoes.'+id]);
    const item=read(assets+'items/'+id).model;
    assert.equal(item.cases[0].when,'gui');
    const base=read(assets+'models/item/'+id);
    assert.equal(base.textures.layer0,'friendsandfoes:item/'+id);
    const file=readFileSync(new URL('../mod/'+assets+'textures/item/'+id+'.png',import.meta.url));
    assert.deepEqual([file.readUInt32BE(16),file.readUInt32BE(20)],[16,16]);
    const mesh=read(assets+'models/'+item.fallback.model.split(':')[1]);
    assert.ok(mesh.elements.length>0);
    for(const box of mesh.elements){
      for(let d=0;d<3;d++)assert.ok(box.from[d]>=0 && box.to[d]<=16 && box.from[d]<box.to[d],key);
      assert.equal(Object.keys(box.faces).length,6);
    }
    for(const view of ['firstperson','thirdperson'])for(const hand of ['lefthand','righthand']){
      assert.ok(mesh.display[view+'_'+hand]);
    }
  }
});
test('all ingredients work without companions and harvested parts have uses',()=>{
  const counts={vine_rope:8,poison_arrow:8,frost_charge:4};
  const recipes=readdirSync(new URL('../mod/'+data+'recipe/',import.meta.url));
  assert.ok(recipes.length);
  for(const file of recipes){
    const name=file.split('.')[0];
    const {ingredients,result}=read(data+'recipe/'+name);
    assert.equal(result.id,'friendsandfoes:'+name);
    assert.equal(result.count,counts[name]??1);
    assert.ok(ingredients.length>0&&ingredients.length<=9);
    for(const ingredient of ingredients)assert.ok(/^#?minecraft:/.test(ingredient)||gear.includes(ingredient));
  }
  assert.ok(read('data/minecraft/tags/item/arrows').values.includes('friendsandfoes:poison_arrow'));
  assert.ok(read('data/minecraft/tags/block/climbable').values.includes('friendsandfoes:vine_rope'));
});
test('centipede boots use the feet slot and a textured worn model',()=>{
  const worn=read(assets+'models/gear/centipede_boot');
  assert.equal(worn.textures.boot,'friendsandfoes:item/centipede_boots');
  assert.ok(worn.elements.length);
  const item=read(data+'horizon/item/centipede_boots');
  assert.equal(item.components['minecraft:equippable'].slot,'feet');
  assert.ok(item.components['minecraft:enchantable'].value>0);
  for(const tag of ['foot_armor','durability','equippable'])
    assert.deepEqual(read('data/minecraft/tags/item/enchantable/'+tag).values,['friendsandfoes:centipede_boots']);
});
