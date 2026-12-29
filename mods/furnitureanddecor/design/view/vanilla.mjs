// Blocks of the game installed on this computer, for the rooms in the previews. Pages made with
// them hold textures of the game, so they stay on this computer.
import {execFileSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {homedir} from 'node:os';

const jar=process.env.MINECRAFT_JAR??homedir()+'/.local/share/horizon-launcher/minecraft/versions/26.4.1/26.4.1.jar';
if(!existsSync(jar))throw Error('Set MINECRAFT_JAR to the client of the game: '+jar);
const read=path=>execFileSync('unzip',['-p',jar,'assets/minecraft/'+path],{maxBuffer:1<<26});
const bare=id=>id.replace('minecraft:','');
/** Every texture asked for so far, as a function from a pixel to its colour. */
export const textures=new Map();
/** Loads the first frame of a texture and returns its name. */
export function texture(id){
  if(!textures.has(id)){
    const raw=execFileSync('magick',['png:-','-crop','16x16+0+0','+repage','-background','none','-extent','16x16','-depth','8','rgba:-'],{input:read(`textures/${id}.png`)});
    textures.set(id,(x,y)=>{const at=(y*16+x)*4;return raw[at+3]<26?null:'#'+raw.subarray(at,at+3).toString('hex');});
  }
  return id;
}
/** The boxes of a block model. */
export function vanilla(id){
  const names={};
  let elements;
  for(let next='block/'+id;next&&!next.startsWith('builtin');){
    const model=JSON.parse(read(`models/${bare(next)}.json`));
    for(const [k,v] of Object.entries(model.textures??{}))names[k]??=typeof v==='string'?v:v.sprite;
    elements??=model.elements;
    next=model.parent;
  }
  const find=t=>{while(t.startsWith('#'))t=names[t.slice(1)];return texture(bare(t));};
  return elements.map(({from,to,faces,...rest})=>({from,to,...rest,faces:Object.fromEntries(Object.entries(faces).map(([side,f])=>{
    const [x,y,z]=from,[X,Y,Z]=to;
    const uv=f.uv??{south:[x,16-Y,X,16-y],north:[16-X,16-Y,16-x,16-y],east:[16-Z,16-Y,16-z,16-y],west:[z,16-Y,Z,16-y],up:[x,z,X,Z],down:[x,16-Z,X,16-z]}[side];
    return [side,{texture:find(f.texture),uv,turn:(f.rotation??0)/90}];
  }))}));
}
