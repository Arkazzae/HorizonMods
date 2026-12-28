import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readdirSync,readFileSync} from 'node:fs';
import './held.mjs';

const root=new URL('../mod/assets/snowbound/',import.meta.url);
const read=file=>JSON.parse(readFileSync(new URL(file,root)));
const path=name=>name.replace(/^snowbound:/,'');

test('all gear keeps its icon and has a textured model for each hand',()=>{
  const registered=readdirSync(new URL('../mod/data/snowbound/horizon/item/',import.meta.url));
  assert.deepEqual(readdirSync(new URL('items/',root)).sort(),registered.sort());
  const items=registered.filter(id=>!id.endsWith('_spawn_egg.json'));
  for(const file of items){
    const {cases,fallback}=read('items/'+file).model;
    assert.equal(cases[0].when,'gui');
    assert.equal(cases[0].model.model,'snowbound:item/'+file.slice(0,-5));
    const {elements,textures,display}=read('models/'+path(fallback.model)+'.json');
    assert.ok(elements.length,file);
    for(const view of ['firstperson','thirdperson']){
      for(const hand of ['lefthand','righthand']){
        assert.ok(display[view+'_'+hand].scale.every(x=>x>0&&x<=1),file);
      }
    }
    const used=new Set();
    for(const {faces,from,to} of elements){
      assert.ok(from.every((value,i)=>value<to[i]),file);
      for(const face of Object.values(faces))used.add(face.texture.slice(1));
    }
    for(const key of used){
      const texture=readFileSync(new URL('textures/'+path(textures[key])+'.png',root));
      assert.ok(texture.length>32,file);
    }
  }
});
