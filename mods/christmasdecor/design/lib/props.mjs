import {readFileSync, writeFileSync} from 'node:fs';
import {decodePng, rgb} from './png.mjs';
import {bounds,display} from './model.mjs';
import {cornersOf} from './preview.mjs';

// The tray and candle stand share the same face-aligned UV mapping.
function part(x,y,z,X,Y,Z,surface,cap=surface){
  const faces={};
  function face(side,uv,material=surface) {
    faces[side]={texture:'#'+material,uv};
  }
  face('up',cap===surface?[x,z,X,Z]:[0,0,16,16],cap);
  face('down',[x,16-Z,X,16-z]);
  face('south',[x,16-Y,X,16-y]);
  face('north',[16-X,16-Y,16-x,16-y]);
  face('west',[z,16-Y,Z,16-y]);
  face('east',[16-Z,16-Y,16-z,16-y]);
  return {from:[x,y,z],to:[X,Y,Z],faces,...(surface==='flame'?{light_emission:15}:{})};
}

export function pixels(name){
  const png=decodePng(readFileSync(new URL('../materials/'+name+'.png',import.meta.url)));
  return Array.from({length:256},(_,i)=>{
    const colour=png.at(i%16,i>>4);
    return colour&&rgb(colour);
  });
}

export function adventCandles(dest,materials){
  const id='advent_candles', textures=[];
  const elements=[
    part(0,0,4,16,2,12,'spruce_planks'),
    part(1,2,5,15,4,11,'fir_needles'),
    part(6,1,11,10,4,13,'winter_red_fabric'),
  ];
  for(const [i,y] of [10,13,11,8].entries()){
    const x=i*4;
    elements.push(
      part(x,4,6,x+4,5,10,'brass_trim'),
      part(x+1,5,7,x+3,y,9,i===3?'winter_red_fabric':'cream_fabric'),
      part(x+1,y,7,x+2,y+2,8,'flame'),
    );
  }
  const planks='minecraft:block/spruce_planks';
  const skin={particle:planks,spruce_planks:planks};
  materials[planks]=Array.from({length:256},(_,i)=>rgb(i%64<16?'#62432a':'#855733'));
  for(const name of ['fir_needles','winter_red_fabric','brass_trim','cream_fabric','flame']){
    const png=readFileSync(new URL('../materials/'+name+'.png',import.meta.url));
    skin[name]='christmasdecor:block/'+name;
    materials[skin[name]]=pixels(name);
    textures.push({name,png:png.toString('base64')});
    writeFileSync(new URL('textures/block/'+name+'.png',dest),png);
  }
  const model={parent:'minecraft:block/block',textures:skin,elements,display:display(bounds(elements.map(e=>e.from.concat(e.to))))};
  writeFileSync(new URL('models/block/'+id+'.json',dest),JSON.stringify(model,null,2)+'\n');
  const quads=elements.flatMap(e=>Object.entries(e.faces).map(([side,f])=>{
    const [a,b,,d]=cornersOf(e,side);
    return [[...a,...b,...d],e.light_emission?1:0,[skin[f.texture.slice(1)],...f.uv]];
  }));
  return {id,name:'Świecznik adwentowy',model,quads,pitch:.36,textures,png:textures[0].png};
}

export function hotChocolate(materials){
  const red='winter_red_fabric', white='fff2d6';
  const elements=[
    part(1,0,1,15,1,15,'wood'),part(3,1,4,11,8,12,red),
    part(3,8,4,11,9,12,'cream_fabric','cocoa'),part(3,1,12,11,8,13,'red_woven_band'),
    part(11,2,6,15,3,9,red),part(11,7,6,15,8,9,red),part(14,3,6,15,7,9,red),
    part(5,9,6,7,10,8,white),part(7,9,9,9,10,11,white),
    part(4,9,5,5,14,6,'candy_cane_small'),part(3,14,5,5,15,6,red),part(2,13,5,3,15,6,white),
  ];
  return elements.flatMap(e=>Object.entries(e.faces).map(([side,f])=>{
    const [a,b,,d]=cornersOf(e,side), key=f.texture.slice(1);
    if(key!=='wood'&&key!==white)materials[key]??=pixels(key);
    return [[...a,...b,...d],0,[key==='wood'?0:key,...f.uv]];
  }));
}
