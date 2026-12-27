import test from 'node:test';
import assert from 'node:assert/strict';
import {book,names,createInventory,ingredients,heat} from './crafting.mjs';
import {craftIcons} from './craft-icons.mjs';
import {catalog} from './catalog.mjs';
import {futureFish,stations} from './recipes.mjs';

const recipe=id=>book.find(r=>r.id===id);
test('each food has a source or a recipe and each kitchen station can be built',()=>{
  for(const entry of catalog)assert.ok(recipe(entry.id)?.source,entry.id);
  for(const id of ['table','oven','hotplate','stove','wooden_plate']){
    assert.equal(recipe(id).station,'crafting_table');
  }
  assert.deepEqual(book.filter(r=>r.method==='future').map(r=>r.id).sort(),[...futureFish].sort());
  assert.deepEqual(book.filter(r=>r.id==='bread').map(r=>r.station),['oven','crafting_table']);
  for(const {recipes} of stations){
    for(const {id,ingredients} of recipes){
      assert.equal(recipe(id).slots.filter(Boolean).length,ingredients.reduce((n,i)=>n+i.count,0),id);
    }
  }
});

test('each ingredient, station and result has a named pixel icon',()=>{
  for(const r of book){
    for(const id of [r.id,...ingredients(r),r.station,...r.returns??[],'coal'].filter(Boolean)){
      assert.ok(names[id],r.id);
      if(catalog.some(c=>c.id===id))continue;
      const icon=craftIcons[id];
      assert.equal(icon?.length,256,id);
      assert.ok(icon.some(Boolean));
      assert.ok(icon.every(color=>color===null||/^#[\da-f]{6}$/i.test(color)));
    }
  }
});

test('all previews can be assembled exactly once per fill, with no costs for browsing',()=>{
  const inv=createInventory(),start={...inv.stock};
  for(const r of book){
    inv.select(r);
    inv.clear();
    assert.deepEqual(inv.stock,start,r.id);
    assert.ok(!inv.craft());
    inv.fill();
    if(r.group==='world'){assert.ok(!inv.craft());continue;}
    assert.equal(r.slots.length,9);
    assert.ok(r.slots.every(s=>s!==undefined));
    assert.ok(inv.ready(),r.id);
    const before={...inv.stock};
    assert.ok(inv.craft());
    assert.ok(!inv.craft());
    before[r.id]=(before[r.id]??0)+r.count;
    if(heat(r.station))before.coal--;
    for(const id of r.returns)before[id]=(before[id]??0)+1;
    assert.deepEqual(inv.stock,before,r.id);
    inv.reset();
  }
});

test('swapping, removing and changing recipes conserve unused items',()=>{
  const inv=createInventory();
  for(const [id,a,b] of [['baked_fish','cod','salmon'],['dried_fruit_compote','dates','sweet_berries']]){
    inv.select(recipe(id));
    inv.remove(inv.grid.indexOf(a));
    assert.ok(!inv.put('wheat'));
    assert.ok(!inv.craft());
    assert.ok(inv.put(b));
    assert.ok(!inv.put(b));
    assert.ok(inv.craft());
    assert.equal(inv.stock[a],8);
    assert.equal(inv.stock[b],7);
  }
  inv.select(recipe('cake'));
  inv.select(recipe('pierogi'));
  assert.equal(inv.stock.milk_bucket,8);
  inv.clear();
  assert.ok(inv.put('wheat'));
  inv.fill();
  assert.equal(inv.stock.wheat,6);
  assert.ok(inv.craft());
});

test('containers return to stock and one coal lasts eight heat cycles',()=>{
  const inv=createInventory();
  inv.select(recipe('cake'));
  inv.craft();
  assert.equal(inv.stock.bucket,3);
  const bottles=inv.stock.glass_bottle;
  inv.select(recipe('syrup_bottle'));
  inv.craft();
  assert.equal(inv.stock.glass_bottle,bottles);
  inv.select(recipe('honeyberry'));
  inv.craft();
  assert.equal(inv.stock.glass_bottle,bottles+1);
  inv.select(recipe('baked_potato'));
  for(let i=0;i<7;i++){
    assert.ok(inv.craft());
    inv.fill();
  }
  assert.equal(inv.stock.coal,7);
  assert.equal(inv.fire,0);
  assert.ok(inv.craft());
  assert.equal(inv.stock.coal,6);
  inv.fill();
  assert.ok(!inv.ready());
  inv.reset();
  assert.ok(inv.ready());
  assert.equal(inv.recent.length,0);
});

test('harvest and sweets preserve yields, bottles and the rare candy source',()=>{
  const seeds=recipe('sunflower_seeds'),juice=recipe('cactus_juice');
  assert.deepEqual(ingredients(seeds),['giant_sunflower']);
  assert.equal(seeds.count,4);
  assert.deepEqual(ingredients(juice),['barrel_cactus','glass_bottle']);
  assert.deepEqual(juice.returns,[]);
  for(const id of ['pineapple','everlasting_candy'])assert.equal(recipe(id).method,'gather');
  const drops=book.filter(r=>r.id.endsWith('_candy_drop'));
  assert.equal(drops.length,4);
  for(const drop of drops){
    assert.equal(drop.station,'table');
    assert.equal(drop.count,4);
    assert.ok(ingredients(drop).includes('sugar'));
  }
  assert.deepEqual(recipe('toffee_candy_drop').returns,['glass_bottle']);
});
