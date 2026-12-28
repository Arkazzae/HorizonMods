import test from 'node:test';
import assert from 'node:assert/strict';
import {catalog,vanillaStart} from './catalog.mjs';
import {vanillaModels} from './food/export-vanilla.mjs';
import {harvest} from './food/harvest.mjs';
import {vanillaGroups} from './food/vanilla.mjs';
import {readFileSync} from 'node:fs';

const items=catalog.filter(i=>i.vanilla);
test('vanilla foods have icons, sources and the correct use times',()=>{
  for(const item of items){
    assert.ok(item.source&&item.rows&&vanillaGroups[item.vanillaSection-vanillaStart]);
    assert.ok(!item.id.endsWith('_bucket')||item.id==='milk_bucket');
  }
  assert.equal(items.find(i=>i.id==='dried_kelp').seconds,.8);
  assert.equal(items.find(i=>i.id==='honey_bottle').seconds,2);
});
if(process.env.HORIZON_ITEMS)test('item IDs and timing match the installed Horizon registry',()=>{
  const registry=JSON.parse(readFileSync(process.env.HORIZON_ITEMS,'utf8'));
  const all=Object.entries(registry).filter(([id,data])=>id.startsWith('minecraft:')&&data['minecraft:consumable']);
  assert.deepEqual(items.filter(i=>i.id!=='cake').map(i=>i.id).sort(),all.map(([id])=>id.slice(10)).sort());
  for(const [id,data] of all){
    const food=items.find(i=>'minecraft:'+i.id===id);
    assert.equal(food.seconds,data['minecraft:consumable'].consume_seconds??1.6,id);
  }
});
test('all vanilla states export finite cuboids, valid UVs and portable texture keys',()=>{
  const models=vanillaModels([...items,...harvest]);
  for(const item of [...items,...harvest])assert.ok(models[item.id]);
  for(const {textures,elements} of Object.values(models)){
    assert.ok(elements.length);
    for(const {from,to,faces} of elements){
      assert.ok(from.every((n,i)=>n>=0&&n<to[i]&&to[i]<=16));
      for(const {texture,uv} of Object.values(faces)){
        assert.match(textures[texture.slice(1)],/^christmasfestivities:item\/[a-z0-9_]+$/);
        assert.ok(uv.every(x=>Number.isFinite(x)&&x>=0&&x<=16));
      }
    }
  }
});
