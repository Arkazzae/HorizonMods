import {test} from 'node:test';
import assert from 'node:assert/strict';
import {catches,fillet} from './fish.mjs';

test('each Angler fillet loses volume in three steps with valid texture coordinates',()=>{
  assert.equal(new Set(catches.map(f=>f.id)).size,catches.length);
  for(const fish of catches){
    const {stages,png:bytes}=fillet(fish);
    const png=Buffer.from(bytes);
    assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[64,64]);
    assert.equal(stages.length,3);
    let volume=Infinity;
    for(const {textures,elements} of stages){
      assert.equal(textures.skin,'betterperspective:block/meal/angler_'+fish.id);
      const next=elements.reduce((sum,{from,to,faces})=>{
        for(const {uv,texture} of Object.values(faces)){
          assert.equal(texture,'#skin');
          assert.ok(uv.every(n=>n>=0&&n<=16),fish.id);
          assert.ok(uv[0]!==uv[2]&&uv[1]!==uv[3],fish.id);
        }
        assert.ok(from.every((n,i)=>n<to[i]));
        return sum+from.reduce((v,n,i)=>v*(to[i]-n),1);
      },0);
      assert.ok(next>0&&next<volume,fish.id);
      volume=next;
    }
  }
});
