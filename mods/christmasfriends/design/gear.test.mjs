import './gear.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';

const read=path=>JSON.parse(readFileSync(new URL('../mod/'+path+'.json',import.meta.url)));
const data='data/christmasfriends/', assets='assets/christmasfriends/';
const group=read(data+'horizon/creative_tab/animals').items;
const gear=group.filter(id=>!id.endsWith('_spawn_egg'));
test('each wildlife tool has a localized name, sprite, texture and held mesh',()=>{
  assert.equal(new Set(gear).size,13);
  assert.equal(group.length,33);
  assert.equal(group.filter(id=>id.endsWith('_spawn_egg')).length,20);
  assert.ok(!group.includes('christmasfriends:biting_present_spawn_egg'));
  for(const key of gear){
    const id=key.split(':')[1];
    if(id==='vine_rope')read(data+'horizon/block/'+id);
    else read(data+'horizon/item/'+id);
    for(const lang of ['en_us','pl_pl'])assert.ok(read(assets+'lang/'+lang)['item.christmasfriends.'+id]);
    const item=read(assets+'items/'+id).model;
    assert.equal(item.cases[0].when,'gui');
    const base=read(assets+'models/item/'+id);
    assert.equal(base.textures.layer0,'christmasfriends:item/'+id);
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
  assert.equal(recipes.length,9);
  for(const file of recipes){
    const name=file.split('.')[0];
    const {ingredients,result}=read(data+'recipe/'+name);
    assert.equal(result.id,'christmasfriends:'+name);
    assert.equal(result.count,counts[name]??1);
    assert.ok(ingredients.length>0&&ingredients.length<=9);
    for(const ingredient of ingredients)assert.ok(/^#?minecraft:/.test(ingredient)||gear.includes(ingredient));
  }
  assert.ok(read('data/minecraft/tags/item/arrows').values.includes('christmasfriends:poison_arrow'));
  assert.ok(read('data/minecraft/tags/block/climbable').values.includes('christmasfriends:vine_rope'));
});
test('worn centipede boots have a separate leg model with a grounded sole',()=>{
  const worn=read(assets+'models/gear/centipede_boot');
  assert.equal(worn.textures.boot,'christmasfriends:item/centipede_boots');
  assert.equal(Math.min(...worn.elements.map(b=>b.from[1])),0);
  for(const box of worn.elements){
    assert.ok(box.from[0]>=5.6&&box.to[0]<=10.4);
    assert.ok(box.to[1]<=6);
    assert.equal(Object.keys(box.faces).length,6);
  }
  const item=read(data+'horizon/item/centipede_boots');
  assert.equal(item.components['minecraft:equippable'].slot,'feet');
});
