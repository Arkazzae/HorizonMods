// The winter collection's three-seat frame, armchair, rocker and cushions.
// Split timber longer than a block so it keeps the same pixel density.
import {readFileSync,writeFileSync} from 'node:fs';
import {bounds,display} from './model.mjs';
import {cornersOf} from './preview.mjs';
import {pixels} from './props.mjs';
import {ideas} from './furniture-ideas.mjs';

const dark='dark_oak_planks', wood='spruce_planks', post='stripped_spruce_log';
const red='winter_red_fabric', brass='brass_trim';
const pair=(a,b,f)=>[a,b].flatMap(f);
function box(x,y,z,w,h,d,material,cap=material,front=material){
  const out=[];
  for(let i=0;i<w;i+=16)for(let j=0;j<h;j+=16){
    const from=[x+i,y+j,z],to=[x+Math.min(i+16,w),y+Math.min(j+16,h),z+d];
    const faces={};
    for(const side of ['up','down','north','south','east','west']){
      if((side==='west'&&i)||(side==='east'&&i+16<w)||(side==='down'&&j)||(side==='up'&&j+16<h))continue;
      const end=side==='up'||side==='down';
      let tile=end?cap:side==='south'?front:material;
      if(tile===red&&((side==='up'&&d>=5)||(side==='south'&&h>=5)))tile='winter_red_panel';
      const span=(axis,flip)=>{
        const size=to[axis]-from[axis], start=flip?16-to[axis]:from[axis];
        const offset=Math.min(16-size,(start%16+16)%16);
        return [offset,offset+size];
      };
      const [u,U]=span(side==='east'||side==='west'?2:0,side==='north'||side==='east');
      const [v,V]=span(end?2:1,side!=='up');
      const full=/_knit|_panel/.test(tile);
      faces[side]={texture:'#'+tile,uv:full?[0,0,16,16]:[u,v,U,V]};
    }
    out.push({from,to,faces});
  }
  return out;
}

function upholstered(sofa){
  const l=sofa?-15:-1,w=sofa?46:18;
  return [
    ...box(l+.04,4,1.02,w-.08,3,14.96,dark),...box(l+1,5,15.98,w-2,1,1.02,wood),
    ...box(l+1.02,7,.04,w-2.04,12.94,2.96,post),...box(l,19,.02,w,2,3.94,wood),
    ...pair(l,l+w-3,x=>[
      ...box(x+.02,0,1,2.96,20,2.98,post),...box(x,0,13,3,13,3,post),
      ...box(x,7,5,3,3,8,wood),...box(x,13,3,3,2,14,wood),
      ...box(x,15,3,3,1,12,dark),...box(x+1,11,15.98,1,1,1.02,brass),
    ]),
    ...(sofa?[[-12,13],[1,13],[14,14]]:[[2,12]]).flatMap(([x,width])=>[
      ...box(x,7,4,width,3.5,12,red),...box(x,10.5,3,width,8.5,3,red),
    ]),
    ...(sofa?[
      ...box(-11,10.5,6,7,7,3,'green_fabric','green_fabric','green_knit'),
      ...box(19,10.5,6,7,7,3,'cream_fabric','cream_fabric','cream_knit'),
      ...box(4,10.5,6,8,.5,11,red,'red_woven_band'),...box(4,3,17,8,8,1,'red_woven_band'),
    ]:[
      ...box(3,21,0,10,2,3,dark),...box(4,12,6,8,6,1,red,red,'cream_knit'),
      ...pair(0,15,x=>box(x,19,0,1,3,4,brass)),
    ]),
  ];
}

function rocker(){
  return [
    ...pair(1,12,x=>[
      ...box(x,0,3,3,2,10,dark),...box(x,1,-1,3,2,4,wood),...box(x+.02,1,13,2.96,2,4,wood),
      ...box(x+.02,2,3.02,2.96,22,2.98,post),...box(x,2,12,3,11,2.98,post),
      ...box(x,13,4,3,2,12,wood),...box(x+1,11,15,1,1,1,brass),
    ]),
    ...box(2,6,3,12,2,12,dark),...box(3,8,5,10,2,10,red,'red_knit'),
    ...[4,7,10].flatMap(x=>box(x,8,3,2,15,2,wood)),...box(1,23,2.02,14,3,3.96,dark),
    ...box(4,25,2,8,2,4,wood),...box(4,14,5,8,8,1,'green_woven_band'),
  ];
}

function cushion(colour){
  const fabric=colour==='red'?red:colour+'_fabric';
  return [
    ...box(2,0,2,12,1,12,fabric,'winter_'+colour+'_panel'),
    ...box(1,1,1,14,2,14,colour+'_woven_band'),
    ...box(2,3,2,12,2,12,fabric,colour+'_knit'),
    ...pair(0,14,x=>pair(0,14,z=>box(x,0,z,2,2,2,brass))),
  ];
}

export function lounge(dest,materials){
  // The game resolves wood through the player's pack. Offline wood uses our swatches.
  const planks={
    [dark]:['#321e11','#50321e','#462b19'], [wood]:['#62432a','#855733','#765031'],
    [post]:['#64462d','#835c37','#785131'],
  };
  function item(id,name,elements,pitch=.36){
    const skin={},textures=[];
    for(const e of elements)for(const f of Object.values(e.faces)){
      const tile=f.texture.slice(1);
      if(skin[tile])continue;
      if(planks[tile]){
        const ref=skin[tile]='minecraft:block/'+tile;
        materials[ref]??=Array.from({length:256},(_,i)=>{
          const line=tile===post?i%16:i>>4;
          const hex=planks[tile][line%4===0?0:1+((i*13>>5)&1)];
          return hex.slice(1).match(/../g).map(x=>parseInt(x,16));
        });
      }else{
        const ref=skin[tile]='christmasdecor:block/'+tile;
        const png=readFileSync(new URL('../materials/'+tile+'.png',import.meta.url));
        materials[ref]??=pixels(tile);
        textures.push({name:tile,png:png.toString('base64')});
        writeFileSync(new URL('textures/block/'+tile+'.png',dest),png);
      }
    }
    skin.particle='#'+textures[0].name;
    const model={parent:'minecraft:block/block',textures:skin,elements,display:display(bounds(elements.map(e=>e.from.concat(e.to))))};
    writeFileSync(new URL('models/block/'+id+'.json',dest),JSON.stringify(model,null,2)+'\n');
    const quads=elements.flatMap(e=>Object.entries(e.faces).map(([side,f])=>{
      const [a,b,,d]=cornersOf(e,side);
      return [[...a,...b,...d],0,[skin[f.texture.slice(1)],...f.uv]];
    }));
    return {id,name,model,quads,pitch,textures,png:textures[0].png,idea:ideas[id]??'Usiądź na poduszce.'};
  }
  return [
    item('spruce_armchair','Czerwony fotel',upholstered(false)),
    item('spruce_sofa','Czerwona kanapa',upholstered(true)),
    item('rocking_chair','Bujany fotel',rocker()),
    ...['red','green','navy','cream'].map((c,i)=>item(c+'_floor_cushion',
      ['Czerwona','Zielona','Granatowa','Kremowa'][i]+' poduszka',cushion(c),.55)),
  ];
}
