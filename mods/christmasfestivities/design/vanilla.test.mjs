import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import {catalog,vanillaStart} from './catalog.mjs';
import {vanillaModels} from './food/export-vanilla.mjs';
import {harvest} from './food/harvest.mjs';
import {vanillaGroups} from './food/vanilla.mjs';
import {shapes} from './food/shapes.mjs';
import {mealPose} from './meals.mjs';
import {pose} from '../../betterperspective/design/motion.mjs';
import {readFileSync} from 'node:fs';

const items=catalog.filter(i=>i.vanilla);
test('vanilla covers the 26.4.1 consumables and the placed cake',()=>{
  assert.equal(items.length,44);
  assert.equal(items.filter(i=>i.style==='snack').length,35);
  assert.equal(items.filter(i=>i.style==='bowl').length,4);
  assert.equal(items.filter(i=>i.style==='bottle').length,3);
  assert.equal(items.filter(i=>i.style==='bucket').length,1);
  assert.equal(items.filter(i=>i.style==='cake').length,1);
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
  const originals=vanillaModels(),added=vanillaModels(harvest);
  assert.equal(Object.keys(originals).length,128);
  assert.equal(Object.keys(added).length,16);
  const models={...originals,...added};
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
test('every vanilla model plays, finishes and resets, including all seven cake slices',async()=>{
  globalThis.__ASSETS__={};
  const {maps}=await import('./geometry.js');
  const {foodModel,cakeProgress}=await import('./food/models.js');
  delete globalThis.__ASSETS__;
  for(const key of ['block_board','block_frame'])maps[key]=new T.Texture({width:16,height:16});
  for(const row of Object.values(shapes).flat())maps['gear_'+row[6]]=new T.Texture({width:16,height:16});
  for(const item of [...items,...harvest]){
    const model=foodModel(item);
    const visible=t=>{
      const p=pose(item,t,true),m=mealPose(item,p);
      model.move(p,m,new T.Vector3(8,15,14),true);
      model.root.updateMatrixWorld(true);
      const ids=[];
      model.root.traverseVisible(obj=>{
        assert.ok(obj.matrixWorld.elements.every(Number.isFinite),item.id);
        if(obj.isMesh)ids.push(obj.id);
      });
      return ids;
    };
    const start=visible(0);
    assert.ok(start.length,item.id);
    for(const t of [.18,.28,.46,.59,.78,.92,1])visible(t);
    if(item.style==='candy'){
      assert.ok(visible(.5).length<start.length);
      assert.equal(visible(1).length,item.id==='everlasting_candy'?start.length:0);
    }
    assert.deepEqual(visible(0),start);
  }
  for(let i=0;i<7;i++){
    assert.equal(cakeProgress((i+.6)/7).eaten,i);
    assert.equal(cakeProgress((i+.8)/7).eaten,i+1);
  }
});
