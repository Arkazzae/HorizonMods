import {cropStages} from './crops.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import {catalog,vanillaStart} from './catalog.mjs';
import {stations,gathering,futureFish,stationFor} from './recipes.mjs';
import {blocks,tiles,palmLayout} from './blocks.mjs';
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
  const ids=[...results.map(r=>r.id),...Object.keys(gathering),...futureFish];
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

test('one upright trunk supports the crown and four harvestable clusters',()=>{
  const cells=new Map();
  for(const [id,x,y,z] of palmLayout){
    assert.ok(blocks[id]&&[x,y,z].every(Number.isInteger));
    cells.set([x,y,z].join(),id);
  }
  assert.equal(cells.size,palmLayout.length);
  const clusters=palmLayout.filter(([id])=>id==='cluster');
  assert.equal(clusters.length,4);
  for(const [,x,y,z] of clusters)assert.equal(cells.get([x,y+1,z].join()),'leaves');
  assert.equal(palmLayout.filter(([id])=>id==='trunk').length,6);
  for(let y=0;y<6;y++)assert.equal(cells.get([0,y,0].join()),'trunk');
  assert.equal(cells.get('0,6,0'),'leaves');
  assert.equal(blocks.trunk.elements.length,1);
  assert.ok(!blocks.trunk.elements[0].rotation);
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
test('crops use four ages of two-sided cutouts with a separate sunflower face',()=>{
  for(const [id,ages] of Object.entries(cropStages)){
    assert.equal(ages.length,4);
    assert.deepEqual(ages.map(age=>age.length),id==='pineapple'?[1,1,1,1]:[1,1,2,2]);
    assert.equal(new Set(ages.map(age=>age.join())).size,4);
  }
  for(const id of cutouts){
    const planes=blocks[id].elements;
    assert.deepEqual(planes.slice(0,2).map(p=>p.rotation.angle),[-45,45]);
    for(const plane of planes){
      assert.deepEqual(plane.from,[0,0,8]);
      assert.deepEqual(plane.to,[16,16,8]);
      assert.deepEqual(Object.keys(plane.faces).sort(),['north','south']);
      assert.equal(plane.shade,false);
      for(const face of Object.values(plane.faces)){
        const pixels=tiles[face.texture.slice(1)];
        assert.ok(pixels.some(Boolean)&&pixels.includes(null));
        assert.deepEqual(face.uv,[0,0,16,16]);
      }
    }
  }
  const face=blocks.giant_sunflower.elements[2];
  assert.notEqual(face.faces.north.texture,face.faces.south.texture);
  assert.equal(face.rotation.axis,'x');
  assert.equal(face.rotation.angle,-22.5);
});

test('the countertop uses three full-size low-detail dumplings on the block grid',async()=>{
  const workstation=await loadModels();
  const table=workstation(new T.Scene(),'table');
  table.move(1,'pierogi');
  const {maps}=await import('./geometry.js');
  const pastry=[];
  table.root.traverseVisible(obj=>{
    if(obj.isMesh&&obj.material.map===maps.block_pastry)pastry.push(obj);
  });
  assert.equal(pastry.length,3*blocks.table_dumpling.elements.length);
  for(const mesh of pastry){
    assert.equal(mesh.parent.position.y,16);
    assert.deepEqual(mesh.parent.scale.toArray(),[1,1,1]);
    assert.ok(Object.values(mesh.geometry.parameters).every(Number.isInteger));
  }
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
          snapshot.push([obj.id,obj.material.id,...obj.matrixWorld.elements]);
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
