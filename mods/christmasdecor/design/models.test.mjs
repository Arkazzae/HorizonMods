import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {Script} from 'node:vm';
import {decodePng} from './lib/png.mjs';
import {catalog} from './catalog.mjs';

const root=new URL('../mod/',import.meta.url);
const assets='assets/christmasdecor', data='data/christmasdecor';
const read=path=>readFileSync(new URL(path,root));
const json=path=>JSON.parse(read(path+'.json'));
const list=dir=>readdirSync(new URL(dir,root)).map(file=>file.split('.')[0]).sort();
const modelIds=catalog.flatMap(item=>item.alt?[item.id,item.alt]:[item.id]).sort();

test('the Creative tab, both languages, inventory models and drops agree',()=>{
  const keys=catalog.map(({id})=>'christmasdecor:'+id);
  assert.equal(new Set(keys).size,76);
  const tab=json(data+'/horizon/creative_tab/holiday');
  assert.deepEqual(tab.items,keys);
  assert.ok(keys.includes(tab.icon));
  for(const locale of ['pl_pl','en_us']){
    const lang=json(assets+'/lang/'+locale);
    assert.ok(lang[tab.title]);
    for(const {id} of catalog)assert.ok(lang['block.christmasdecor.'+id],id);
  }
  for(const {id} of catalog){
    assert.equal(json(assets+'/items/'+id).model.model,'christmasdecor:block/'+id);
    assert.equal(json(data+'/loot_table/blocks/'+id).pools[0].entries[0].name,'christmasdecor:'+id);
  }
});

test('each placement and alternate state resolves to its model and an outline',()=>{
  assert.deepEqual(list(assets+'/models/block'),modelIds);
  assert.equal(modelIds.length,94);
  for(const {id,alt} of catalog){
    const block=json(data+'/horizon/block/'+id);
    const states=json(assets+'/blockstates/'+id).variants;
    assert.equal(!!block.state_properties?.alternate,!!alt);
    for(const dir of ['north','south','west','east']){
      for(const box of block.shapes.values[dir]){
        assert.ok([0,1,2].every(i=>0<=box[i]&&box[i]<box[i+3]&&box[i+3]<=1),id);
      }
      for(const model of alt?[id,alt]:[id]){
        const key='facing='+dir+(alt?',alternate='+(model===alt):'');
        assert.equal(states[key].model,'christmasdecor:block/'+model);
      }
    }
  }
});

test('geometry, UVs and 16 × 16 textures are self-contained',()=>{
  const images=new Map();
  for(const id of modelIds){
    const m=json(assets+'/models/block/'+id);
    assert.ok(m.elements.length,id);
    for(const {from,to,faces} of m.elements){
      assert.ok([0,1,2].every(i=>-16<=from[i]&&from[i]<=to[i]&&to[i]<=32),id);
      for(const face of Object.values(faces)){
        assert.ok(face.uv.length===4&&face.uv.every(v=>v>=0&&v<=16),id);
        const key=m.textures[face.texture.slice(1)];
        if(['minecraft:block/glass','minecraft:block/spruce_planks'].includes(key))continue;
        assert.match(key,/^christmasdecor:block\/[a-z_]+$/);
        if(!images.has(key)){
          const png=decodePng(read(assets+'/textures/'+key.split(':')[1]+'.png'),key);
          assert.deepEqual([png.width,png.height],[16,16],id);
          images.set(key,png);
        }
        if(id.startsWith('glass_')){
          const image=images.get(key);
          assert.ok(Array.from({length:256},(_,i)=>image.at(i%16,i>>4)).includes(null),id);
        }
      }
    }
  }
  assert.equal(images.size,list(assets+'/textures/block').length);
});

test('offline gallery contains the compiled script and every model group',()=>{
  const html=read('target/christmasdecor.html').toString();
  const script=html.match(/<script>([\s\S]*)<\/script>/)[1];
  new Script(script);
  assert.doesNotMatch(html,/merrychristmascraft|file:\/\/|<script src=/);
  for(const id of ['table_feast','advent_candles','tree_large','glass_frost','bell_copper','stocking_fir']){
    assert.ok(script.includes(id),id);
  }
});
