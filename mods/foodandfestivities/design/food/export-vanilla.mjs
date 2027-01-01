import {mkdirSync,writeFileSync} from 'node:fs';
import {texturePng,encodePng} from '../../../furnitureanddecor/design/lib/png.mjs';
import {swatch} from './swatches.mjs';
import {shapes} from './shapes.mjs';
import {harvest} from './harvest.mjs';
import {catalog} from '../catalog.mjs';
import {icons} from '../icons.mjs';

// Keep the model states separate for import into a block model editor.
// Keys derived from a pixel code must survive case-insensitive filesystems.
const textureId=m=>m.startsWith('pixel_')?'tone_'+m.charCodeAt(6):m;
const drinks={syrup_bottle:'y',cactus_juice:'l',honey_bottle:'a',potion:'B',ominous_bottle:'J'};
export function itemStates({id,part,style}){
  if(style==='candy'){
    const wrap=shapes[id+'_wrap'];
    const other=wrap.map(([x,y,z,X,Y,Z,m])=>[16-X,y,z,16-x,Y,Z,m]);
    return [[...shapes[id],...wrap,...other],shapes[id]];
  }
  if(style==='toss')return [shapes[part]];
  if(style==='snack')return [0,1,2].map(n=>shapes[part+'_'+n]);
  if(style==='cake')return Array.from({length:7},(_,i)=>
    Array.from({length:7-i},(_,j)=>shapes['cake_slice_'+j]).flat());
  if(style==='bottle'){
    const glass=[...shapes.syrup_glass,...shapes.syrup_panes.map(box=>[...box.slice(0,6),'pane'])];
    return [[...glass,...shapes.syrup_cork,[5,1,5,11,6,11,'pixel_'+drinks[id]]],glass];
  }
  return [[...shapes[part],...shapes[part+'_top']],shapes[part]];
}
export function vanillaModels(items=catalog.filter(i=>i.vanilla),getStates=itemStates){
  const models={};
  for(const item of items){
    getStates(item,itemStates).forEach((boxes,n)=>{
      const textures={};
      const elements=boxes.map(([x,y,z,X,Y,Z,material])=>{
        const key=textureId(material);
        textures[key]='foodandfestivities:item/'+key;
        const faces={};
        for(const [side,a,b] of [['up',X-x,Z-z],['down',X-x,Z-z],['east',Z-z,Y-y],
          ['west',Z-z,Y-y],['north',X-x,Y-y],['south',X-x,Y-y]]){
          const u=Math.min(16-a,Math.max(0,Math.floor(x))),v=Math.min(16-b,4);
          faces[side]={texture:'#'+key,uv:[u,v,u+a,v+b]};
        }
        return {from:[x,y,z],to:[X,Y,Z],faces};
      });
      textures.particle=Object.values(textures)[0];
      models[item.id+(n?'_'+n:'')]={textures,elements};
    });
  }
  return models;
}
export function writeVanilla(base,images){
  writeItems(base,images,catalog.filter(i=>i.vanilla));
}
export function writeHarvest(base,images){
  writeItems(base,images,harvest);
}
/** The stand-in for an icon of the game. */
function drawn({rows,palette}){
  const pixels=Array(256).fill(null),top=Math.floor((16-rows.length)/2);
  const left=Math.floor((16-rows[0].length)/2);
  rows.forEach((row,y)=>[...row].forEach((c,x)=>{
    if(c!=='.')pixels[(top+y)*16+left+x]=palette[c];
  }));
  return pixels;
}
function writeItems(base,images,items){
  const root=base+'/assets/foodandfestivities/';
  for(const folder of ['models/item','textures/item','textures/icon'])mkdirSync(root+folder,{recursive:true});
  const models=vanillaModels(items);
  const used=new Set();
  for(const [name,model] of Object.entries(models)){
    writeFileSync(root+'models/item/'+name+'.json',JSON.stringify(model)+'\n');
    for(const key of Object.keys(model.textures))used.add(key);
  }
  for(const item of items){
    writeFileSync(root+'textures/icon/'+item.id+'.png',texturePng([icons[item.id]??drawn(item)]));
  }
  for(const [key,data] of Object.entries(images)){
    if(!key.startsWith('gear_'))continue;
    const name=textureId(key.slice(5));
    if(used.has(name))writeFileSync(root+'textures/item/'+name+'.png',data);
  }
  for(const code of Object.values(drinks)){
    const name='pixel_'+code;
    if(used.has(textureId(name))&&!images['gear_'+name])writeFileSync(root+'textures/item/'+textureId(name)+'.png',texturePng([swatch(name)]));
  }
  writeFileSync(root+'textures/item/pane.png',glassPane());
}
export function glassPane(){
  const pane=new Uint8Array(1024);
  for(let i=0;i<256;i++)pane.set([190,226,255,55],i*4);
  return encodePng(16,16,pane);
}
