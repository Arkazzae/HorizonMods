import test from 'node:test';
import assert from 'node:assert/strict';
import {catalog} from './catalog.mjs';
import {snackPose,offset,bites,mouth,crumb} from './snacks.mjs';
import {mealPose,trip,syrup} from './meals.mjs';
import {shapes} from './food/shapes.mjs';
import {pose,orbit} from '../../betterperspective/design/motion.mjs';
import {readFileSync} from 'node:fs';

test('holiday and everyday foods share the same actions',()=>{
  assert.equal(new Set(catalog.map(i=>i.id)).size,21);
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
test('17 original food animations and four simple foods are available',()=>{
  assert.equal(catalog.filter(i=>i.style!=='simple').length,17);
  for(const item of catalog){
    assert.ok(['eat','drink'].includes(item.kind));
    for(const enhanced of [false,true])for(let i=0;i<=100;i++){
      const frame=pose(item,i/100,enhanced);
      assert.ok(Object.values(frame).every(Number.isFinite));
      if(!enhanced)assert.equal(frame.nod,0);
      assert.ok(Math.abs(frame.nod)<.1);
      if(!enhanced||item.style==='simple')continue;
      const m=mealPose(item,frame);
      assert.ok([...m.at,...m.turn,...m.grip,m.size].every(Number.isFinite));
      if(item.style==='snack'&&m.bitten<3)assert.ok(shapes[item.part+'_'+m.bitten]);
    }
  }
});
test('three bites land at the mouth and change the cookie face and shape',()=>{
  const ready={charge:0,time:0,work:0,lift:0};
  assert.equal(snackPose('cookie',ready).fright,false);
  assert.equal(snackPose('cookie',{...ready,work:.31}).fright,true);
  for(const [part,[grip,size,,marks]] of Object.entries(bites)){
    for(const [i,mark] of marks.entries()){
      const charge=.15+i*.3;
      const snap=t=>snackPose(part,{charge:t,time:t*1.6,work:1,lift:1});
      assert.equal(snap(charge-.0001).bitten,i);
      const m=snap(charge+.0001);
      assert.equal(m.bitten,i+1);
      const by=offset(mark,m.turn,grip,size);
      assert.ok(Math.hypot(...by.map((v,k)=>v+m.at[k]-mouth[k]))<.01);
      assert.ok(crumb(0,m.bitten,m.since));
      assert.equal(crumb(0,m.bitten,.5),null);
    }
  }
});
test('a mug uses 32 ticks of potion motion, the cork precedes pouring',()=>{
  const mug=catalog.find(i=>i.id==='hot_cocoa');
  const sip=t=>pose(mug,(.36+t/20)/2.4,false);
  assert.equal(sip(4).bob,0);
  assert.ok(sip(12).bob>.99&&sip(14).bob<.01);
  assert.ok(sip(1).use>.55&&sip(1).use<.6);
  assert.equal(sip(32).charge,1);
  const bottle=catalog.find(i=>i.style==='bottle');
  const m=mealPose(bottle,pose(bottle,.28,true));
  assert.ok(m.cork[0]<0&&m.other);
  for(const angle of [0,45,95])for(const amount of [.1,.5,1]){
    assert.ok(Math.abs(syrup(amount,angle).reduce((a,b)=>a+b)-30*amount)<.001);
  }
});
test('fork and spoon lift three servings to the lips',()=>{
  for(const part of ['pierog','pancake','carp','bowl_borscht','bowl_soup']){
    const plate=!part.startsWith('bowl');
    for(let i=0;i<3;i++){
      const at=t=>trip(plate,part,plate?.13+(i+t)*.77/3:(i+t)/3,1);
      assert.equal(at(.22).stuck,i+1);
      assert.ok(at(.61).full&&at(.61).at[2]>17);
      assert.ok(!at(.8).full);
    }
  }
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
