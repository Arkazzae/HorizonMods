import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {Script} from 'node:vm';
import {decodePng} from './lib/png.mjs';
import {bounds,rotationMatrix} from './lib/model.mjs';
import {catalog} from './catalog.mjs';

const root=new URL('../mod/',import.meta.url);
const assets='assets/christmasdecor', data='data/christmasdecor';
const read=path=>readFileSync(new URL(path,root));
const json=path=>JSON.parse(read(path+'.json'));
const list=dir=>readdirSync(new URL(dir,root)).map(file=>file.split('.')[0]).sort();
const modelIds=catalog.flatMap(item=>item.id==='spruce_chair'?[item.id,'spruce_chair_near','spruce_chair_deep']:item.alt?[item.id,item.alt]:[item.id]).sort();

test('the Creative tab, both languages, inventory models and drops agree',()=>{
  const keys=catalog.map(({id})=>'christmasdecor:'+id);
  assert.equal(new Set(keys).size,79);
  assert.equal(keys.filter(key=>key.includes(':curtain_')).length,4);
  assert.ok(!keys.some(key=>key.endsWith('_glass')));
  assert.equal(keys.filter(key=>key.includes(':glass_')).length,12);
  assert.ok(keys.includes('christmasdecor:spruce_shelf'));
  assert.ok(!keys.some(key=>key.endsWith('_bookcase')));
  const tab=json(data+'/horizon/creative_tab/holiday');
  assert.deepEqual(tab.items,keys);
  assert.ok(keys.includes(tab.icon));
  for(const locale of ['pl_pl','en_us']){
    const lang=json(assets+'/lang/'+locale);
    assert.ok(lang[tab.title]);
    for(const {id} of catalog)assert.ok(lang['block.christmasdecor.'+id],id);
  }
  for(const {id} of catalog){
    assert.equal(json(assets+'/items/'+id).model.fallback.model,'christmasdecor:block/'+id);
    assert.equal(json(data+'/loot_table/blocks/'+id).pools[0].entries[0].name,'christmasdecor:'+id);
  }
});

test('each placement and alternate state resolves to its model and an outline',()=>{
  assert.deepEqual(list(assets+'/models/block'),modelIds);
  assert.equal(modelIds.length,120);
  for(const {id,alt} of catalog){
    const block=json(data+'/horizon/block/'+id);
    const states=json(assets+'/blockstates/'+id).variants;
    const strand=id.startsWith('strand_');
    const fire=block.template==='minecraft:campfire';
    assert.equal(!!block.state_properties?.alternate,!fire&&(!!alt||strand));
    for(const dir of ['north','south','west','east']){
      if(id==='spruce_bed'){
        assert.equal(block.template,'minecraft:white_bed');
        for(const occupied of [true,false]){
          const key='facing='+dir+',occupied='+occupied+',part=';
          assert.equal(states[key+'foot'].model,'christmasdecor:block/'+id);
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
      for(const box of block.shapes.values[dir+(wide?',center':strand?',row':id.startsWith('gift_')?',false':'')]){
        assert.ok([0,1,2].every(i=>0<=box[i]&&box[i]<box[i+3]&&box[i+3]<=1),id);
      }
      for(const model of alt?[id,alt]:[id]){
        const key='facing='+dir+(wide?',segment=center':'')+(fire?',lit='+(model===id):alt?',alternate='+(model===alt):'');
        assert.equal(states[key].model,strand?'christmasdecor:hanging/empty':'christmasdecor:block/'+model);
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
    assert.deepEqual(drop.condition,{type:'minecraft:match_block',blocks:'christmasdecor:'+id,state:{alternate:'false'}});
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
  for(const id of modelIds){
    const m=json(assets+'/models/block/'+id);
    assert.ok(m.elements.length,id);
    for(const {from,to,faces} of m.elements){
      assert.ok([0,1,2].every(i=>-16<=from[i]&&from[i]<=to[i]&&to[i]<=32),id);
      for(const face of Object.values(faces)){
        assert.ok(face.uv.length===4&&face.uv.every(v=>v>=0&&v<=16),id);
        const key=m.textures[face.texture.slice(1)];
        if(['minecraft:block/campfire_fire','minecraft:block/spruce_planks','minecraft:block/stripped_spruce_log','minecraft:block/dark_oak_planks'].includes(key))continue;
        assert.match(key,/^christmasdecor:block\/[a-z_]+$/);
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
  assert.equal(images.size,list(assets+'/textures/block').length);
});

test('offline gallery contains the compiled script and every model group',()=>{
  const html=read('target/christmasdecor.html').toString();
  const script=html.match(/<script>([\s\S]*)<\/script>/)[1];
  new Script(script);
  assert.doesNotMatch(html,/spruce_(tall_)?bookcase|merrychristmascraft|file:\/\/|<script src=/);
  for(const id of ['table_feast','advent_candles','tree_large','glass_frost','bell_copper','stocking_fir']){
    assert.ok(script.includes(id),id);
  }
});

test('room dimensions, upholstered seating and straight rug edges',()=>{
  const sizes={spruce_sofa:[46,21,17.98],
    brick_fireplace:[48,31.98,16],brick_hearth:[48,47.98,16],
    winter_rug_small:[32,.98,16],winter_rug:[48,.98,32],winter_rug_square:[48,.98,48]};
  for(const [id,size] of Object.entries(sizes)){
    const parts=json(assets+'/models/block/'+id).elements;
    const b=bounds(parts.map(e=>e.from.concat(e.to)));
    for(let i=0;i<3;i++)assert.ok(Math.abs(b[i+3]-b[i]-size[i])<.001,id);
    if(id.startsWith('winter_rug'))assert.ok(parts.every(e=>e.to[1]===1));
  }
  for(const c of ['navy','red','cream','green']){
    const model=json(assets+'/models/block/'+c+'_floor_cushion');
    assert.ok(model.textures[c+'_knit']);
  }
});

test('both fireplaces use the game campfire and keep their surround when extinguished',()=>{
  for(const id of ['brick_fireplace','brick_hearth']){
    const block=json(data+'/horizon/block/'+id);
    assert.equal(block.template,'minecraft:campfire');
    assert.deepEqual(block.state_light.values,{true:15,false:0});
    const hot=json(assets+'/models/block/'+id),cold=json(assets+'/models/block/'+id+'_unlit');
    assert.equal(hot.textures.fire,'minecraft:block/campfire_fire');
    assert.equal(cold.textures.fire,undefined);
    const wood=hot.elements.filter(e=>!e.light_emission);
    const geometry=parts=>parts.map(({from,to})=>[from,to]);
    assert.deepEqual(geometry(wood),geometry(cold.elements));
    assert.ok(wood.every(e=>Object.values(e.faces).every(f=>f.texture==='#skin')));
    const glows=parts=>parts.filter(e=>Object.values(e.faces).some(f=>
      ['0,11,10,14','0,14,10,16'].includes(f.uv.join(','))));
    assert.equal(glows(wood).length,3);
    assert.equal(glows(cold.elements).length,0);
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
  const keys=catalog.map(item=>item.id).sort();
  assert.deepEqual(list(assets+'/models/item'),keys);
  const sprites=keys.filter(id=>/^(strand_|curtain_)/.test(id));
  assert.deepEqual(list(assets+'/textures/item'),sprites);
  const unique=new Set();
  for(const id of keys){
    const ref='christmasdecor:item/'+id,block='christmasdecor:block/'+id;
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
      assert.ok(pixels.includes(null)&&pixels.filter(Boolean).length>45,id);
      unique.add(pixels.join(','));
      continue;
    }
    assert.equal(item.parent,block);
    unique.add(item.parent);
    const {rotation,translation,scale}=item.display.gui;
    const {elements}=json(assets+'/models/block/'+id);
    for(const [i,axis] of rotationMatrix(rotation).slice(0,2).entries()){
      const positions=elements.flatMap(({from,to})=>{
        const coords=[];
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

test('candle particles stay on the tips of the four lit wicks for every facing',()=>{
  const id='advent_candles';
  const light=json(data+'/horizon/block/'+id).state_light;
  assert.deepEqual(light.values,{false:13,true:0});
  const base=json(assets+'/models/block/'+id+'_unlit').elements;
  const wax=base.filter(({from,to})=>from[1]===4&&to[1]-from[1]>=4);
  assert.equal(wax.length,4);
  const generated=read('src/interactive.rs').toString();
  const wicks=JSON.parse(generated.match(/pub const WICKS: .* = (.*);/)[1]);
  assert.equal(wicks.length,4);
  for(const {from,to} of wax){
    const [x,,z]=from;
    assert.equal(to[0]-x,2);
    assert.equal(to[2]-z,2);
    let u=(x+1)/16,v=(z+1)/16;
    for(const row of wicks){
      assert.deepEqual(row.find(([a,,b])=>a===u&&b===v),[u,(to[1]+1.25)/16,v]);
      [u,v]=[1-v,u];
    }
  }
});

test('Advent decorations have a solid base, four glowing wick tips and a detachable bow',()=>{
  for(const [id,suffix] of [['advent_candles','_unlit'],['simple_wreath','_plain']]){
    const path=assets+'/models/block/'+id;
    const {elements}=json(path);
    const base=json(path+suffix).elements;
    assert.deepEqual(elements.slice(0,base.length),base);
    assert.ok(!base.some(e=>e.light_emission));
    const details=elements.slice(base.length);
    assert.ok(details.length>0);
    if(id==='advent_candles'){
      const flames=new Set();
      for(const {from,to,light_emission} of details){
        assert.equal(light_emission,15);
        flames.add([from[0]+to[0],from[2]+to[2]].join(','));
      }
      assert.equal(flames.size,4);
    }else{
      assert.ok(details.every(e=>e.from[2]>=3&&!e.light_emission));
      assert.ok(!base.some(e=>e.from[0]<10&&e.to[0]>6&&e.from[1]<10&&e.to[1]>6));
    }
    for(const [i,a] of elements.entries()){
      const attached=elements.some(b=>{
        const spans=a.from.map((v,k)=>Math.min(a.to[k],b.to[k])-Math.max(v,b.from[k]));
        return spans.every(v=>v>=0)&&spans.filter(v=>v===0).length===1;
      });
      assert.ok(attached,id+' floating element '+i);
      assert.ok(a.from.every((v,k)=>v>=0&&a.to[k]<=16));
      for(const [j,b] of elements.slice(0,i).entries()){
        assert.ok(a.from.some((v,k)=>v>=b.to[k]||a.to[k]<=b.from[k]),id+' '+i+' overlaps '+j);
      }
    }
  }
});
