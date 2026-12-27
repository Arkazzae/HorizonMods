import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import {catalog} from './catalog.mjs';
import {stations} from './recipes.mjs';
import {blocks,tiles} from './blocks.mjs';
import {shapes} from './food/shapes.mjs';

async function loadModels(){
  globalThis.__ASSETS__={};
  const {maps}=await import('./geometry.js');
  const {workstation}=await import('./kitchen-models.js');
  delete globalThis.__ASSETS__;
  for(const id of Object.keys(tiles))maps['block_'+id]=new T.Texture({width:16,height:16});
  for(const row of Object.values(shapes).flat())maps['gear_'+row[6]]=new T.Texture({width:16,height:16});
  return workstation;
}

test('each kitchen result leads to one existing food animation',()=>{
  const results=stations.flatMap(s=>s.recipes);
  assert.equal(new Set(results.map(r=>r.id)).size,8);
  for(const recipe of results){
    assert.equal(catalog.filter(item=>item.id===recipe.id).length,1);
    assert.ok(recipe.ingredients.length&&recipe.source);
  }
  assert.ok(results.some(r=>r.id==='dried_fruit_compote'));
  assert.ok(results.some(r=>r.id==='dates'));
});

test('each recipe animates finite geometry and resets to its initial pose',async()=>{
  const workstation=await loadModels();
  for(const station of stations){
    const model=workstation(new T.Scene(),station.id);
    for(const recipe of station.recipes){
      const pose=t=>{
        model.move(t,recipe.id);
        model.root.updateMatrixWorld(true);
        const snapshot=[];
        model.root.traverseVisible(obj=>{
          if(!obj.isMesh)return;
          assert.ok(obj.matrixWorld.elements.every(Number.isFinite));
          snapshot.push([obj.id,...obj.matrixWorld.elements]);
        });
        return snapshot;
      };
      const initial=pose(0);
      assert.notDeepEqual(pose(.37),initial,recipe.id);
      assert.notDeepEqual(pose(1),initial,recipe.id);
      assert.deepEqual(pose(0),initial,recipe.id);
    }
  }
});

test('block faces map to intact 16px tiles at one texel per unit',()=>{
  for(const [id,pixels] of Object.entries(tiles)){
    assert.equal(pixels.length,256);
    assert.ok(pixels.every(pixel=>pixel===null||/^#[a-f0-9]{6}$/.test(pixel)),id);
  }
  for(const {textures,elements} of Object.values(blocks)){
    for(const {from,to,faces} of elements){
      const [x,y,z]=to.map((v,i)=>v-from[i]);
      assert.ok([x,y,z].every(v=>Number.isInteger(v)&&v>0));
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

test('the loaf rises before browning and smoke drifts independently',async()=>{
  const workstation=await loadModels();
  const oven=workstation(new T.Scene(),'oven');
  const loaf=()=>{
    const bread=[];
    oven.root.traverseVisible(node=>{
      if(node.userData.baked)bread.push(node);
    });
    return bread;
  };
  oven.move(0,'bread');
  const mesh=loaf()[0];
  const height=()=>{
    oven.root.updateMatrixWorld(true);
    return new T.Box3().setFromObject(mesh).getSize(new T.Vector3()).y;
  };
  const rawHeight=height(),rawColor=mesh.material.color.clone();
  oven.move(.56,'bread');
  assert.ok(height()>2*rawHeight);
  assert.ok(!mesh.material.color.equals(rawColor));
  oven.move(1,'bread');
  assert.equal(mesh.material,mesh.userData.baked);
  const smoke=oven.root.children.find(child=>child.isSprite);
  oven.fx(.3,1);
  const start=smoke.position.clone();
  oven.fx(.7,1);
  assert.ok(smoke.position.y>start.y);
  assert.ok(smoke.material.map.isDataTexture);
});
