import {cropStages} from './crops.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import {catalog,vanillaStart} from './catalog.mjs';
import {stations,gathering,stationFor} from './recipes.mjs';
import {blocks,tiles,palmLayout} from './blocks.mjs';

test('each kitchen result leads to one existing food animation',()=>{
  const results=stations.flatMap(s=>s.recipes);
  const ids=[...results.map(r=>r.id),...Object.keys(gathering)];
  assert.deepEqual(ids.sort(),catalog.filter(item=>item.section<vanillaStart).map(item=>item.id).sort());
  for(const recipe of results){
    assert.equal(catalog.filter(item=>item.id===recipe.id).length,1);
    assert.ok(recipe.source);
    if(!['dates','pineapple'].includes(recipe.id))assert.ok(recipe.ingredients.length);
    for(const {name,count,how,link} of recipe.ingredients){
      assert.ok(name&&how&&count>0);
      if(link)assert.ok(link!==recipe.id&&stationFor(link));
    }
  }
  assert.ok(results.some(r=>r.id==='dried_fruit_compote'));
  assert.ok(results.some(r=>r.id==='dates'));
});

test('palm placement uses distinct cells and known blocks',()=>{
  const cells=new Set();
  for(const [id,x,y,z] of palmLayout){
    assert.ok(blocks[id]&&[x,y,z].every(Number.isInteger));
    cells.add([x,y,z].join());
  }
  assert.equal(cells.size,palmLayout.length);
});
test('kitchen blocks fit a single cell without overlapping parts',()=>{
  for(const id of ['table','oven','hotplate','stove','wooden_plate','table_dumpling','barrel_cactus']){
    const {elements}=blocks[id];
    for(const [i,part] of elements.entries()){
      assert.ok([...part.from,...part.to].every(v=>v>=0&&v<=16));
      for(const other of elements.slice(i+1)){
        assert.ok(part.from.some((v,j)=>v>=other.to[j]||part.to[j]<=other.from[j]),id);
      }
    }
  }
});

const cutouts=new Set([...Object.values(cropStages).flat(2),'pineapple_pick']);
test('crop stages use distinct two-sided cutouts with transparent textures',()=>{
  for(const ages of Object.values(cropStages)){
    assert.equal(ages.length,4);
    assert.equal(new Set(ages.map(age=>age.join())).size,4);
  }
  for(const id of cutouts){
    const planes=blocks[id].elements;
    for(const plane of planes){
      assert.deepEqual(Object.keys(plane.faces).sort(),['north','south']);
      assert.equal(plane.shade,false);
      for(const face of Object.values(plane.faces)){
        const pixels=tiles[face.texture.slice(1)];
        assert.ok(pixels.some(Boolean)&&pixels.includes(null));
        assert.deepEqual(face.uv,[0,0,16,16]);
      }
    }
  }
});

test('block faces map to intact 16px tiles at one texel per unit',()=>{
  for(const [id,pixels] of Object.entries(tiles)){
    assert.equal(pixels.length,256);
    assert.ok(pixels.every(pixel=>pixel===null||/^#[a-f0-9]{6}$/.test(pixel)),id);
  }
  for(const [id,{textures,elements}] of Object.entries(blocks)){
    for(const {from,to,faces} of elements){
      const [x,y,z]=to.map((v,i)=>v-from[i]);
      assert.ok([x,y,z].every((v,i)=>Number.isInteger(v)&&(v>0||i===2&&v===0&&cutouts.has(id))));
      for(const [dir,face] of Object.entries(faces)){
        const key=face.texture.slice(1);
        assert.ok(tiles[key]&&textures[key]);
        assert.ok(face.uv.every(v=>Number.isInteger(v)&&v>=0&&v<=16));
        const [u,v,U,V]=face.uv;
        const expected=['up','down'].includes(dir)?[x,z]:['east','west'].includes(dir)?[z,y]:[x,y];
        assert.deepEqual([U-u,V-v],expected);
      }
    }
  }
});
