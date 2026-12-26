import test from 'node:test';
import assert from 'node:assert/strict';
import {catalog} from './catalog.mjs';
import {pose,orbit} from '../../betterperspective/design/motion.mjs';
import {readFileSync} from 'node:fs';

test('holiday and everyday foods share the same actions',()=>{
  assert.equal(new Set(catalog.map(i=>i.id)).size,10);
  for(const entry of catalog){
    if(entry.rows){
      assert.ok(entry.rows.length<=16);
      for(const row of entry.rows){
        assert.ok(row.length<=16&&row.length===entry.rows[0].length);
        assert.ok([...row].every(px=>px==='.'||entry.palette[px]));
      }
    }else{
      const data=readFileSync(new URL('./food/'+entry.id+'.png',import.meta.url));
      assert.equal(data.readUInt32BE(16),16);
      assert.equal(data.readUInt32BE(20),16);
    }
  }
  assert.equal(catalog.find(i=>i.id==='apple').kind,catalog[0].kind);
});
test('all four actions loop cleanly and the basic camera stays level',()=>{
  for(const kind of ['eat','drink','slash','guard'])for(const enhanced of [false,true]){
    assert.deepEqual(pose(kind,0,enhanced),pose(kind,1,enhanced));
    for(let i=0;i<101;i++){
      const frame=pose(kind,i/100,enhanced);
      assert.ok(Object.values(frame).every(Number.isFinite));
      if(!enhanced)assert.equal(frame.nod,0);
      assert.ok(Math.abs(frame.nod)<.1);
    }
  }
  assert.ok(pose('drink',.7,true).sip>0);
  assert.ok(pose('slash',.5,true).swing>.9);
  assert.equal(pose('guard',.5,true).lift,1);
});
test('a full orbit returns to the same point and keeps the camera in the room',()=>{
  for(const pitch of [-4,0,.4,4])for(const distance of [-1,38,120]){
    const pos=orbit(.4,pitch,distance);
    const end=orbit(.4+2*Math.PI,pitch,distance);
    assert.ok(pos.every((x,i)=>Math.abs(x-end[i])<1e-10));
    assert.ok(pos[1]>1&&pos[1]<64);
    assert.ok(Math.abs(pos[0])<=53&&Math.abs(pos[2])<=53);
  }
});
