import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {decodePng} from './lib/png.mjs';
import {bounds,extent,rotationMatrix} from './lib/model.mjs';
import {catalog} from './catalog.mjs';
import {clocks,skies} from './lib/clock-models.mjs';
import {footprint,soft} from './lib/footprint.mjs';
import {further,states as own} from './lib/states.mjs';
import {exhibits,placesOf,slotsOf} from './exhibits.mjs';
import {tabs} from './recipes.mjs';
import {bodies,pieces} from './moving.mjs';
import {clashes} from './lib/planes.mjs';
import {pantry} from './pantry/pantry.mjs';

const root=new URL('../mod/',import.meta.url);
const assets='assets/furnitureanddecor', data='data/furnitureanddecor';
const read=path=>readFileSync(new URL(path,root));
const json=path=>JSON.parse(read(path+'.json'));
const list=dir=>readdirSync(new URL(dir,root)).map(file=>file.split('.')[0]).sort();
const modelIds=[...pantry.map(({id})=>id),...catalog.flatMap(item=>item.id==='spruce_chair'?[item.id,'spruce_chair_near','spruce_chair_deep']:[item.id,...item.alt?[item.alt]:[],...further(item)])].sort();
const everything=[...catalog,...pantry].map(({id})=>id);

test('the Creative tab, both languages, inventory models and drops agree',()=>{
  const keys=everything.map(id=>'furnitureanddecor:'+id);
  assert.equal(new Set(keys).size,keys.length);
  const tab=json(data+'/horizon/creative_tab/furniture');
  assert.deepEqual([...tab.items].sort(),[...keys].sort());
  assert.ok(keys.includes(tab.icon));
  for(const locale of ['pl_pl','en_us']){
    const lang=json(assets+'/lang/'+locale);
    assert.ok(lang[tab.title]);
    for(const id of everything)assert.ok(lang['block.furnitureanddecor.'+id],id);
  }
  for(const id of everything){
    assert.equal(json(assets+'/items/'+id).model.fallback.model,'furnitureanddecor:block/'+id);
    assert.equal(json(data+'/loot_table/blocks/'+id).pools[0].entries[0].name,'furnitureanddecor:'+id);
  }
});

test('axes break wood and pickaxes break brick and metal',()=>{
  const tag=tool=>json('data/minecraft/tags/block/mineable/'+tool).values.map(id=>id.split(':')[1]).sort();
  const sounds=(...names)=>everything.filter(id=>!id.startsWith('strand_')&&
    names.includes(json(data+'/horizon/block/'+id).properties.sounds.split(':')[1])).sort();
  assert.deepEqual(tag('axe'),sounds('spruce_planks'));
  assert.deepEqual(tag('pickaxe'),sounds('stone','copper_block'));
  assert.ok(tag('axe').includes('spruce_table')&&tag('pickaxe').includes('brick_hearth'));
});

test('each placement and alternate state resolves to its model and an outline',()=>{
  assert.deepEqual(list(assets+'/models/block'),modelIds);
  for(const {id,alt,moves} of catalog){
    const block=json(data+'/horizon/block/'+id);
    const states=json(assets+'/blockstates/'+id).variants;
    const strand=id.startsWith('strand_');
    const fire=block.template==='minecraft:campfire';
    assert.equal(!!block.state_properties?.alternate,!fire&&(!!alt||strand||!!moves));
    for(const dir of ['north','south','west','east']){
      if(id==='spruce_bed'){
        assert.equal(block.template,'minecraft:white_bed');
        for(const occupied of [true,false]){
          const key='facing='+dir+',occupied='+occupied+',part=';
          assert.equal(states[key+'foot'].model,'furnitureanddecor:block/'+id);
          const head=states[key+'head'].model.split(':')[1];
          assert.equal(json(assets+'/models/'+head).elements.length,0);
        }
        continue;
      }
      if(id==='spruce_chair'){
        assert.equal(block.default_state.slide,'out');
        for(const [pose,distance] of [['out',0],['near',6],['deep',12]]){
          const ref=states['facing='+dir+',slide='+pose].model;
          const chair=json(assets+'/models/'+ref.split(':')[1]);
          assert.equal(chair.elements[0].from[2],3+distance);
          const key=dir+','+pose;
          const boxes=block.collision_shapes.values[key];
          assert.equal(boxes.length,chair.elements.length);
          assert.deepEqual(block.shapes.values[key],[bounds(boxes)]);
          const [axis,sign]={south:[2,1],north:[2,-1],west:[0,-1],east:[0,1]}[dir];
          const base=block.collision_shapes.values[dir+',out'];
          for(const [i,b] of boxes.entries())assert.equal(b[axis]-base[i][axis],sign*distance/16||0);
        }
        continue;
      }
      const wide=!!block.state_properties?.segment;
      const outlines=Object.entries(block.shapes.values).filter(([key])=>key.startsWith(dir));
      assert.ok(outlines.length,id);
      for(const box of outlines.flatMap(([,boxes])=>boxes)){
        assert.ok([0,1,2].every(i=>0<=box[i]&&box[i]<box[i+3]&&box[i+3]<=1),id);
      }
      if(own[id]){
        for(const [name,value] of Object.entries(own[id].start))assert.equal(block.default_state[name],value,id);
        for(const [look,model] of own[id].looks){
          const key='facing='+dir+(wide?',segment=center':'')+','+look;
          assert.equal(states[key].model,'furnitureanddecor:block/'+model);
        }
        continue;
      }
      if(clocks[id]){
        const key='facing='+dir+(wide?',segment=center':'');
        assert.equal(states[key].model,'furnitureanddecor:hanging/'+id+'_case');
        continue;
      }
      if(bodies[id]){
        // The rest of it moves, so the mod draws it.
        for(const open of [true,false])assert.equal(states['facing='+dir+',alternate='+open].model,'furnitureanddecor:hanging/'+bodies[id]);
        continue;
      }
      for(const model of alt?[id,alt]:[id]){
        const key='facing='+dir+(wide?',segment=center':'')+(fire?',lit='+(model===id):alt?',alternate='+(model===alt):'');
        assert.equal(states[key].model,strand?'furnitureanddecor:hanging/empty':'furnitureanddecor:block/'+model);
      }
    }
  }
});

test('opened presents keep their paper and lid and cannot drop a fresh present',()=>{
  const gifts=catalog.filter(({id})=>id.startsWith('gift_'));
  assert.equal(gifts.length,6);
  const toggles=read('src/interactive.rs').toString().split('];')[0];
  for(const {id,alt} of gifts){
    assert.ok(!toggles.includes(id));
    const block=json(data+'/horizon/block/'+id);
    assert.equal(block.default_state.alternate,'false');
    assert.equal(block.default_state.wild,'false');
    assert.equal(block.state_properties.wild.type,'boolean');
    assert.equal(json(data+'/loot_table/treasure').pools[0].rolls,1);
    const empty=json(assets+'/models/block/'+alt);
    assert.deepEqual(empty.textures,json(assets+'/models/block/'+id).textures);
    assert.deepEqual(block.shapes,block.collision_shapes);
    for(const dir of ['north','south','west','east']){
      assert.deepEqual(block.shapes.values[dir+',false'],[[0,0,0,1,1,1]]);
      const shape=block.shapes.values[dir+',true'];
      assert.equal(shape.length,empty.elements.length);
      assert.equal(bounds(shape)[4],13/16);
      assert.ok(!shape.some(([x,y,z,X,Y,Z])=>x<.5&&X>.5&&z<.5&&Z>.5&&Y>.5));
    }
    const drop=json(data+'/loot_table/blocks/'+id).pools[0];
    assert.deepEqual(drop.condition,{type:'minecraft:match_block',blocks:'furnitureanddecor:'+id,state:{alternate:'false'}});
  }
});

test('table corners collide and each half of a curtain can be clicked in every orientation',()=>{
  for(const {id} of catalog.filter(({id})=>id.startsWith('curtain_')||['table_dining','table_feast'].includes(id))){
    const block=json(data+'/horizon/block/'+id);
    const variants=json(assets+'/blockstates/'+id).variants;
    const cloth=id.startsWith('curtain_');
    assert.equal(block.default_state.segment,'center');
    const parts=block.state_properties.segment.values;
    assert.equal(parts.length,cloth?6:id==='table_feast'?9:3);
    if(cloth)assert.ok(['upper','upper_left','upper_right'].every(s=>parts.includes(s)));
    for(const dir of ['north','south','west','east']){
      let area=0;
      for(const part of parts){
        const key=dir+','+part;
        const outline=block.shapes.values[key];
        const solid=block.collision_shapes.values[key];
        assert.ok(outline.length);
        for(const box of [...outline,...solid]){
          assert.ok([0,1,2].every(i=>0<=box[i]&&box[i]<box[i+3]&&box[i+3]<=1),id+' '+key);
        }
        if(part!=='center'){
          const ref=variants['facing='+dir+',segment='+part].model;
          assert.equal(json(assets+'/models/'+ref.split(':')[1]).elements.length,0);
        }
        if(cloth)assert.deepEqual(solid,[]);
        else{
          const top=solid.filter(b=>b[1]<=.9&&b[4]>.9);
          assert.ok(top.length,id+' '+key);
          for(const [x,,z,X,,Z] of top)area+=(X-x)*(Z-z);
        }
      }
      if(!cloth)assert.equal(area,id==='table_feast'?6:2);
    }
  }
});

test('dishes rest on the very top of each table',()=>{
  const tables=catalog.filter(item=>item.serves);
  assert.ok(tables.length);
  for(const {id,alt,slots} of tables){
    assert.ok(!alt&&!slots,id);
    for(const boxes of Object.values(json(data+'/horizon/block/'+id).shapes.values)){
      assert.equal(Math.max(...boxes.map(box=>box[4])),1,id);
    }
  }
});

test('sofa arms and cushions have solid sides in every direction',()=>{
  const block=json(data+'/horizon/block/spruce_sofa');
  assert.deepEqual(block.state_properties.segment.values,['center','left','right']);
  for(const [dir,axis,reverse] of [['south',0,false],['west',2,false],['north',0,true],['east',2,true]]){
    for(const part of ['left','right']){
      const key=dir+','+part;
      const boxes=block.collision_shapes.values[key];
      const low=(part==='left')!==reverse;
      assert.ok(boxes.some(b=>b[1]<=.875&&b[4]>.875&&
        (low?b[axis]===1/16:b[axis+3]===15/16)),key);
      assert.ok(boxes.some(b=>b[1]<.6&&b[4]>.6),key);
    }
  }
});

test('geometry, UVs and 16 × 16 textures are self-contained',()=>{
  const images=new Map();
  const parts=['hanging','pantry'].flatMap(dir=>list(assets+'/models/'+dir).map(id=>dir+'/'+id));
  for(const path of [...modelIds.map(id=>'block/'+id),...parts]){
    const m=json(assets+'/models/'+path),id=path.split('/')[1];
    assert.ok(m.elements.length||!path.startsWith('block/'),id);
    for(const {from,to,faces} of m.elements){
      assert.ok([0,1,2].every(i=>-16<=from[i]&&from[i]<=to[i]&&to[i]<=32),id);
      for(const face of Object.values(faces)){
        assert.ok(face.uv.length===4&&face.uv.every(v=>v>=0&&v<=16),id);
        const key=m.textures[face.texture.slice(1)];
        if(/^minecraft:block\/(campfire_(fire|log(_lit)?)|bricks|deepslate_bricks|terracotta|spruce_planks|stripped_spruce_log|dark_oak_planks|(red_)?candle(_lit)?|packed_ice|water_(still|flow))$/.test(key))continue;
        assert.match(key,/^furnitureanddecor:block\/[a-z_]+$/);
        if(!images.has(key)){
          const png=decodePng(read(assets+'/textures/'+key.split(':')[1]+'.png'),key);
          assert.deepEqual([png.width,png.height],[16,16],id);
          images.set(key,png);
        }
        if(id.startsWith('glass_')){
          const image=images.get(key);
          assert.ok(Array.from({length:256},(_,i)=>image.at(i%16,i>>4)).includes(null),id);
        }
      }
    }
  }
  // The mod draws the fillings of the jars itself.
  assert.equal(images.size,list(assets+'/textures/block').filter(id=>!id.startsWith('fills_')).length);
});

test('both fireplaces use the game campfire and keep their surround when extinguished',()=>{
  for(const id of ['brick_fireplace','brick_hearth']){
    const block=json(data+'/horizon/block/'+id);
    assert.equal(block.template,'minecraft:campfire');
    assert.deepEqual(block.state_light.values,{true:15,false:0});
    const hot=json(assets+'/models/block/'+id),cold=json(assets+'/models/block/'+id+'_unlit');
    assert.equal(hot.textures.campfire_fire,'minecraft:block/campfire_fire');
    assert.equal(cold.textures.campfire_fire,undefined);
    const still=hot.elements.filter(e=>!e.light_emission);
    const geometry=parts=>parts.map(({from,to})=>[from,to]);
    assert.deepEqual(geometry(still),geometry(cold.elements));
    const glowing=m=>Object.values(m.textures).includes('minecraft:block/campfire_log_lit');
    assert.ok(glowing(hot)&&!glowing(cold));
    assert.deepEqual(hot.elements.filter(e=>e.light_emission).map(e=>e.rotation.angle),[-45,45]);
  }
});

test('the inventory strand separates into one wire and independent pendants',()=>{
  const wire=json(assets+'/models/hanging/wire');
  assert.equal(wire.elements.length,1);
  for(const {id} of catalog.filter(x=>x.id.startsWith('strand_'))){
    const atlas=decodePng(read(assets+'/textures/block/'+id+'.png'),id);
    const [u,v,right,bottom]=wire.elements[0].faces.north.uv;
    for(let y=v;y<bottom;y++)for(let x=u;x<right;x++)assert.equal(atlas.at(x,y),'#101010',id);
    const files=list(assets+'/models/hanging').filter(f=>f.startsWith(id+'_'));
    assert.ok(files.length>0);
    const parts=files.flatMap(f=>json(assets+'/models/hanging/'+f).elements);
    assert.equal(parts.length+1,json(assets+'/models/block/'+id).elements.length);
  }
});

test('all seven strands switch their light and have six non-solid hook shapes plus the old row',()=>{
  const strands=catalog.filter(({id})=>id.startsWith('strand_'));
  assert.equal(strands.length,7);
  for(const {id} of strands){
    const block=json(data+'/horizon/block/'+id);
    assert.equal(block.default_state.mount,'row');
    assert.deepEqual(block.state_light,{properties:['alternate'],values:{false:11,true:0},default:11});
    assert.ok(Object.values(block.collision_shapes.values).every(boxes=>boxes.length===0));
    const faces={east:0,up:1,south:2,west:3,down:4,north:5};
    assert.deepEqual(new Set(block.state_properties.mount.values),new Set(['row',...Object.keys(faces)]));
    for(const dir of ['north','south','west','east']){
      for(const [face,side] of Object.entries(faces)){
        const [box]=block.shapes.values[dir+','+face];
        assert.equal(box[side],side<3?0:1);
        assert.ok([0,1,2].every(i=>0<=box[i]&&box[i]<box[i+3]&&box[i+3]<=1));
      }
    }
  }
});

test('each fireplace has one rendered center and solid, selectable sides including its stack',()=>{
  for(const [id,count] of [['brick_fireplace',6],['brick_hearth',7]]){
    const block=json(data+'/horizon/block/'+id);
    const variants=json(assets+'/blockstates/'+id).variants;
    const parts=block.state_properties.segment.values;
    assert.equal(block.default_state.segment,'center');
    assert.equal(parts.length,count);
    for(const dir of ['north','south','west','east']){
      for(const part of parts){
        const key=dir+','+part;
        const boxes=block.collision_shapes.values[key];
        assert.ok(boxes.length,id+' '+key);
        for(const box of boxes)assert.ok([0,1,2].every(i=>0<=box[i]&&box[i]<box[i+3]&&box[i+3]<=1));
        assert.deepEqual(block.shapes.values[key],[bounds(boxes)]);
        if(part==='center')continue;
        const model=variants['facing='+dir+',segment='+part].model.split(':')[1];
        assert.equal(json(assets+'/models/'+model).elements.length,0);
      }
    }
  }
});

test('strand parts and empty or filled wall stockings have no overlapping solids',()=>{
  const models=['block','hanging'].flatMap(dir=>list(assets+'/models/'+dir)
    .filter(id=>/^(strand_|stocking_)/.test(id)).map(id=>dir+'/'+id));
  for(const path of models){
    const {elements}=json(assets+'/models/'+path);
    for(const [i,a] of elements.entries()){
      for(const [j,b] of elements.slice(0,i).entries()){
        const overlap=[0,1,2].every(k=>Math.min(a.to[k],b.to[k])>Math.max(a.from[k],b.from[k]));
        assert.ok(!overlap,path+' elements '+i+' and '+j);
      }
    }
  }
});

test('moving pendants do not share side faces with the cable at their joints',()=>{
  const [wire]=json(assets+'/models/hanging/wire').elements;
  // In the renderer each pendant starts on the centerline of the wire.
  const center=(wire.from[1]+wire.to[1])/2;
  const bottom=wire.from[1]-center;
  for(const id of list(assets+'/models/hanging').filter(id=>id.startsWith('strand_'))){
    const {elements}=json(assets+'/models/hanging/'+id);
    const top=Math.max(...elements.map(e=>e.to[1]));
    assert.equal(top,wire.from[1],id);
    for(const part of elements.filter(e=>e.to[1]>top+bottom)){
      assert.notEqual(part.from[2],wire.from[2],id+' north');
      assert.notEqual(part.to[2],wire.to[2],id+' south');
    }
  }
});

test('inventory models keep the placed model in hand and fit inside one slot',()=>{
  const keys=[...everything].sort();
  assert.deepEqual(list(assets+'/models/item'),keys);
  const sprites=keys.filter(id=>/^(strand_|curtain_|simple_wreath)/.test(id));
  assert.deepEqual(list(assets+'/textures/item'),sprites);
  const unique=new Set();
  for(const id of keys){
    const ref='furnitureanddecor:item/'+id,block='furnitureanddecor:block/'+id;
    const {model}=json(assets+'/items/'+id);
    assert.equal(model.type,'minecraft:select');
    assert.equal(model.property,'minecraft:display_context');
    assert.deepEqual(model.cases,[{when:'gui',model:{type:'minecraft:model',model:ref}}]);
    assert.deepEqual(model.fallback,{type:'minecraft:model',model:block});
    const item=json(assets+'/models/item/'+id);
    if(id.endsWith('_pane')||sprites.includes(id)){
      const layer=id.endsWith('_pane')?block:ref;
      assert.deepEqual(item,{parent:'minecraft:item/generated',textures:{layer0:layer}});
      const png=decodePng(read(assets+'/textures/'+layer.split(':')[1]+'.png'),id);
      assert.deepEqual([png.width,png.height],[16,16]);
      const pixels=Array.from({length:256},(_,i)=>png.at(i%16,i>>4));
      assert.ok(pixels.includes(null)&&pixels.some(Boolean),id);
      unique.add(pixels.join(','));
      continue;
    }
    assert.equal(item.parent,block);
    unique.add(item.parent);
    const {rotation,translation,scale}=item.display.gui;
    const {elements}=json(assets+'/models/block/'+id);
    for(const [i,axis] of rotationMatrix(rotation).slice(0,2).entries()){
      const positions=elements.flatMap(e=>{
        const box=extent(e),from=box.slice(0,3),to=box.slice(3),coords=[];
        for(const x of [from[0],to[0]])for(const y of [from[1],to[1]])for(const z of [from[2],to[2]]){
          coords.push([x,y,z].reduce((v,c,j)=>v+axis[j]*(c-8)*scale[j],translation[i]));
        }
        return coords;
      });
      const lo=Math.min(...positions),hi=Math.max(...positions);
      assert.ok(lo>=-8.01&&hi<=8.01&&Math.abs(lo+hi)<.01,id);
    }
  }
  assert.equal(unique.size,keys.length);
});

test('candles are those of the game and their flames burn above each wick for every facing',()=>{
  const generated=read('src/interactive.rs').toString();
  for(const [id,texture] of [['advent_candles','red_candle'],['candelabra','candle'],['wall_sconce','candle']]){
    const lit=json(assets+'/models/block/'+id),cold=json(assets+'/models/block/'+id+'_unlit');
    assert.equal(lit.textures[texture+'_lit'],'minecraft:block/'+texture+'_lit');
    assert.equal(cold.textures[texture],'minecraft:block/'+texture);
    assert.ok(!cold.elements.some(e=>e.light_emission),id);
    assert.deepEqual(json(data+'/horizon/block/'+id).state_light.values.true,0);
    const wax=lit.elements.filter(e=>!e.light_emission&&Object.values(e.faces).some(f=>f.texture==='#'+texture+'_lit'));
    const wicks=JSON.parse(generated.match(new RegExp('"furnitureanddecor:'+id+'", (.*)\\),'))[1].replaceAll('&',''));
    assert.equal(wicks.length,4);
    assert.ok(wax.length&&wicks.every(row=>row.length===wax.length),id);
    for(const {from,to} of wax){
      let u=(from[0]+to[0])/32,v=(from[2]+to[2])/32;
      for(const row of wicks){
        // A wick is one pixel long and the flame starts one above it.
        assert.ok(row.some(([a,y,b])=>a===u&&b===v&&y===(to[1]+2)/16),id);
        [u,v]=[1-v,u];
      }
    }
  }
});

test('trees stand in their own cell with a solid pot and crown',()=>{
  for(const {id} of catalog.filter(({id})=>id.startsWith('tree_'))){
    const {shapes,collision_shapes}=json(data+'/horizon/block/'+id);
    for(const dir of ['north','south','west','east']){
      const boxes=collision_shapes.values[dir];
      assert.ok(boxes.length>1,id);
      assert.deepEqual(shapes.values[dir],[bounds(boxes)]);
    }
  }
});

test('the wreath is flat on its wall and its bow comes off',()=>{
  const path=assets+'/models/block/simple_wreath';
  const {elements}=json(path),plain=json(path+'_plain').elements;
  assert.ok(elements.length>plain.length&&plain.length>0);
  assert.deepEqual(elements.slice(0,plain.length),plain);
  let last=0;
  for(const {from,to,faces} of elements){
    assert.equal(from[2],to[2]);
    assert.ok(from[2]>0&&from[2]>=last&&from[2]<4,'the layers go from the wall to the front');
    assert.deepEqual(Object.keys(faces).sort(),['north','south']);
    last=from[2];
  }
});

test('a clock shows its case in the world and the whole piece in the hand',()=>{
  const at=e=>e.from.map((v,i)=>[v,e.to[i]]);
  const drawn=Array.from({length:skies},(_,i)=>{
    const {elements:[{faces:{south:{texture,uv}}}],textures}=json(assets+'/models/hanging/sky_'+i);
    const key=textures[texture.slice(1)].split(':')[1];
    const image=decodePng(read(assets+'/textures/'+key+'.png'),key);
    return Array.from({length:32},(_,p)=>image.at(uv[0]+p%8,uv[1]+(p>>3)));
  });
  assert.equal(new Set(drawn.map(p=>p.join())).size,skies);
  // Every sky fills the same window, so nothing jumps while the day goes by.
  assert.equal(new Set(drawn.map(p=>p.map(c=>!!c).join())).size,1);
  for(const [id,{sky,pendulum,cuckoo}] of Object.entries(clocks)){
    const still=json(assets+'/models/hanging/'+id+'_case').elements;
    const whole=json(assets+'/models/block/'+id).elements;
    assert.deepEqual(whole.slice(0,still.length),still);
    const [window,...swinging]=whole.slice(still.length);
    assert.deepEqual(window.from.slice(0,2),sky.slice(0,2));
    assert.ok(window.from[2]>sky[2]);
    assert.equal(swinging.length>0,!!pendulum);
    for(const part of still)assert.ok(!at(part).every(([a,b],i)=>i===2
      ?b>window.from[2]:Math.min(b,window.to[i])>Math.max(a,window.from[i])),id+' hides its sky');
    assert.equal(!!json(data+'/horizon/block/'+id).state_properties?.call,!!cuckoo);
  }
});

test('every cell of a wide piece can be aimed at and only loose things let you through',()=>{
  for(const {id} of catalog){
    const block=json(data+'/horizon/block/'+id),parts=block.state_properties?.segment?.values;
    if(!parts)continue;
    for(const dir of ['north','south','west','east'])for(const part of parts){
      const key=dir+','+part;
      assert.ok(block.shapes.values[key].length,id+' '+key);
      assert.equal(block.collision_shapes.values[key].length===0,soft(id),id+' '+key);
    }
  }
});

test('the carpentry table makes everything but itself and the head of a mob, and each recipe fits the grid',()=>{
  const made=tabs.flatMap(tab=>tab.recipes.map(recipe=>recipe.id));
  assert.deepEqual([...made].sort(),everything.filter(id=>!['carpentry_table','trophy_brood_mother'].includes(id)).sort());
  for(const {icon,recipes} of tabs){
    assert.ok(recipes.some(({id})=>id===icon));
    assert.ok(recipes.length<=27,'three rows of nine');
    for(const {id,slots,count} of recipes){
      assert.equal(slots.length,9,id);
      assert.ok(count>=1&&slots.some(items=>items.length),id);
      for(const item of slots.flat())assert.match(item,/^minecraft:[a-z_]+$/,id);
    }
  }
  const {pattern,key,result}=json(data+'/recipe/carpentry_table');
  assert.equal(result.id,'furnitureanddecor:carpentry_table');
  assert.deepEqual([...new Set(pattern.join('').replaceAll(' ',''))].sort(),Object.keys(key).sort());
});

test('everything on show has its place, its storage and a tag that exists',()=>{
  const generated=read('src/interactive.rs').toString();
  for(const {id,state={},...rest} of exhibits){
    const block=json(data+'/horizon/block/'+id);
    for(const [name,value] of Object.entries(state))assert.ok(block.state_properties[name].values.includes(value),id);
    const places=placesOf(rest);
    assert.ok(places.length&&places.length<=slotsOf(id),id);
    for(const [,at,scale] of places)assert.ok(at.every(v=>v>=0&&v<=16)&&scale>0&&scale<=1,id);
    assert.ok(generated.includes('("'+id+'", '+slotsOf(id)+')'),id);
  }
  const code=readdirSync(new URL('src',root)).map(file=>read('src/'+file)).join('');
  const tags=new Set(code.match(/slots::is_in\([^"]*"furnitureanddecor:\w+"/g).map(call=>call.match(/:(\w+)"/)[1]));
  assert.ok(tags.size);
  for(const tag of tags)assert.ok(json(data+'/tags/item/'+tag).values.length,tag);
});

test('a garland has bows at its free ends only and lamps that go out',()=>{
  const {looks}=own.fir_garland;
  const parts=({mount,left,right,off})=>{
    const [,name]=looks.find(([look])=>look==='alternate='+off+',left='+left+',mount='+mount+',right='+right);
    return json(assets+'/models/block/'+name).elements;
  };
  for(const mount of ['wall','top'])for(const off of [true,false]){
    const run=parts({mount,off,left:true,right:true}).length;
    const start=parts({mount,off,left:false,right:true}).length,end=parts({mount,off,left:true,right:false}).length;
    assert.ok(start>run&&start===end);
    assert.equal(parts({mount,off,left:false,right:false}).length-run,2*(start-run));
    assert.equal(parts({mount,off,left:true,right:true}).some(e=>e.light_emission),!off);
  }
});

test('an Advent calendar opens one more window each day and never closes them',()=>{
  const id='advent_calendar',block=json(data+'/horizon/block/'+id),{light}=own[id];
  const steps=own[id].looks.map(([,name])=>json(assets+'/models/block/'+name).elements);
  assert.equal(steps.length,25);
  const shining=steps.map(parts=>parts.filter(e=>e.light_emission).length);
  for(const [i,count] of shining.slice(1).entries())assert.ok(count>shining[i],'window '+(i+1));
  assert.deepEqual(block.state_light,light);
  assert.ok(light.values[24]>light.values[1]&&light.values[0]===0);
  const [entry]=json(data+'/loot_table/blocks/'+id).pools[0].entries;
  assert.deepEqual(entry.modifier[0].properties,['opened']);
  for(const table of ['advent','advent_last']){
    const [pool]=json(data+'/loot_table/'+table).pools;
    assert.equal(pool.rolls,1);
    for(const {type,items} of pool.entries){
      if(type==='minecraft:tag')assert.ok(json(data+'/tags/item/'+items.split(':')[1]).values.length);
    }
  }
});

test('no two faces of the kitchen lie in one plane and flicker',()=>{
  const {recipes}=tabs.find(({id})=>id==='kitchen');
  for(const {id:piece} of recipes)for(const id of [piece,catalog.find(item=>item.id===piece)?.alt].filter(Boolean)){
    assert.deepEqual(clashes(json(assets+'/models/block/'+id).elements),[],id);
  }
});

test('a shut cupboard looks the same in the hand and in the world',()=>{
  const places=elements=>elements.map(({from,to})=>[from,to].join()).sort();
  for(const [id,{leaves=[],spots,hides}] of Object.entries(pieces)){
    const part=name=>json(assets+'/models/hanging/'+id+'_'+name).elements;
    if(leaves.length){
      assert.deepEqual(places(['body',...leaves.map(leaf=>leaf.part)].flatMap(part)),places(json(assets+'/models/block/'+id).elements),id);
    }
    // Things may only hide behind something that opens.
    assert.equal(!!hides,leaves.length>0,id);
    for(const {at,leaf} of spots)assert.ok(at.every(v=>v>=0&&v<=16)&&(leaf==null||leaves[leaf]),id);
  }
});

test('kitchens can cook from every cupboard',()=>{
  const {values}=json('data/c/tags/block/kitchen_storage');
  for(const id of Object.keys(pieces))assert.ok(values.includes('furnitureanddecor:'+id),id);
});
