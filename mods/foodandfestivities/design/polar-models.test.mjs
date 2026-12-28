import {test} from 'node:test';
import assert from 'node:assert/strict';
import {polarItems} from './food/polar.mjs';
import {polarAssets} from './polar-models.mjs';

const assets=polarAssets();

test('polar icons and model materials are 16 by 16 PNGs',()=>{
  for(const [path,data] of assets){
    if(!path.endsWith('.png'))continue;
    assert.equal(data.toString('ascii',1,4),'PNG',path);
    assert.deepEqual([data.readUInt32BE(16),data.readUInt32BE(20)],[16,16],path);
  }
});

test('each polar item resolves its icon, held geometry and all six UV regions',()=>{
  assert.ok(Object.keys(polarItems).length);
  for(const id of Object.keys(polarItems)){
    assert.ok(assets.has('textures/item/icon/'+id+'.png'),id);
    const model=JSON.parse(assets.get('models/item/'+id+'_held.json'));
    assert.ok(model.elements.length,id);
    for(const texture of Object.values(model.textures)){
      assert.ok(assets.has(texture.replace('foodandfestivities:','textures/')+'.png'),texture);
    }
    for(const {from,to,faces} of model.elements){
      assert.ok(from.every((n,i)=>n>=0&&n<to[i]&&to[i]<=16),id);
      for(const side of ['up','down','east','west','north','south']){
        const {texture,uv}=faces[side];
        assert.ok(texture.startsWith('#')&&model.textures[texture.slice(1)],id);
        assert.ok(uv.every(n=>n>=0&&n<=16)&&uv[0]<uv[2]&&uv[1]<uv[3],id);
      }
    }
  }
});
