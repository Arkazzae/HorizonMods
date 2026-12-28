import test from 'node:test';
import assert from 'node:assert/strict';
import {catalog} from './catalog.mjs';
import {snackPose,offset,bites,mouth} from './snacks.mjs';
import {mealPose,pickup,syrup} from './meals.mjs';
import {shapes} from './food/shapes.mjs';
import {pose} from '../../betterperspective/design/motion.mjs';
import {readFileSync} from 'node:fs';

test('food IDs are unique and icons fit the 16px grid',()=>{
  assert.equal(new Set(catalog.map(i=>i.id)).size,catalog.length);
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
});
test('all holiday and vanilla foods use articulated models in the enhanced view',()=>{
  for(const item of catalog){
    assert.ok(['eat','drink'].includes(item.kind));
    for(const enhanced of [false,true])for(let i=0;i<=100;i++){
      const frame=pose(item,i/100,enhanced);
      assert.ok(Object.values(frame).every(Number.isFinite));
      if(!enhanced)assert.equal(frame.nod,0);
      assert.ok(Math.abs(frame.nod)<.1);
      if(!enhanced)continue;
      const m=mealPose(item,frame);
      assert.ok([...m.at,...m.turn,...m.grip,m.size].every(Number.isFinite));
      if(item.style==='snack'&&m.bitten<3)assert.ok(shapes[item.part+'_'+m.bitten]);
    }
  }
});
test('each bite advances the animation at the mouth',()=>{
  for(const [part,[grip,size,,marks]] of Object.entries(bites)){
    for(const [i,mark] of marks.entries()){
      const charge=.15+i*.3;
      const snap=t=>snackPose(part,{charge:t,time:t*1.6,work:1,lift:1});
      assert.equal(snap(charge-.0001).bitten,i);
      const m=snap(charge+.0001);
      assert.equal(m.bitten,i+1);
      const by=offset(mark,m.turn,grip,size);
      assert.ok(Math.hypot(...by.map((v,k)=>v+m.at[k]-mouth[k]))<.01);
    }
  }
});
test('each bite reduces volume without overlapping boxes',()=>{
  for(const item of catalog.filter(i=>(i.section===3||i.vanilla)&&i.style==='snack')){
    let previous=Infinity;
    for(let n=0;n<3;n++){
      const rows=shapes[item.part+'_'+n];
      let volume=0;
      for(const [i,b] of rows.entries()){
        const size=b.slice(0,3).map((v,k)=>b[k+3]-v);
        assert.ok(size.every(d=>d>0));
        volume+=size[0]*size[1]*size[2];
        for(let j=0;j<i;j++){
          const a=rows[j];
          const overlap=[0,1,2].map(k=>Math.min(a[k+3],b[k+3])-Math.max(a[k],b[k]));
          assert.ok(!overlap.every(d=>d>0),item.id);
        }
      }
      assert.ok(volume<previous);
      previous=volume;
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
test('a free hand brings three helpings to the mouth',()=>{
  for(const part of ['pierog','pancake','carp']){
    for(let i=0;i<3;i++){
      const lips=[2,10,19];
      const at=t=>pickup(part,.15+(i+t)*.79/3,1,lips);
      assert.equal(at(.22).stuck,i+1);
      assert.ok(at(.63).full);
      assert.deepEqual(at(.63).at.map(Math.round),lips);
      assert.ok(!at(.8).full);
    }
  }
});
test('both soups pivot at the lip of the bowl and use the drinking motion',()=>{
  for(const food of catalog.filter(i=>i.style==='bowl')){
    assert.equal(food.kind,'drink');
    const m=mealPose(food,pose(food,.62,true));
    assert.deepEqual(m.grip,[8,7,13.8]);
    assert.ok(m.hand[0]>8&&m.other[0]<8&&m.turn[0]>25);
  }
});
