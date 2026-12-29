// Block models built from whole pixels, where every face samples the texel it covers.
import {bounds,display,extent} from './model.mjs';

const fit=(start,size)=>Math.max(0,Math.min(16-size,((start%16)+16)%16));

/** A box with one material. `faces` replaces a side: a material, [material, u, v] or null for none. */
export function cube(x,y,z,w,h,d,material,faces={}){
  const out={};
  for(const [side,u,v,width,height] of [
    ['south',x,-y-h,w,h],['north',-x-w,-y-h,w,h],
    ['east',-z-d,-y-h,d,h],['west',z,-y-h,d,h],
    ['up',x,z,w,d],['down',x,-z-d,w,d],
  ]){
    const own=side in faces?faces[side]:material;
    if(!own)continue;
    const [name,left=fit(u,width),top=fit(v,height)]=[own].flat();
    out[side]={texture:'#'+name,uv:[left,top,left+width,top+height]};
  }
  return {from:[x,y,z],to:[x+w,y+h,z+d],faces:out};
}

/** Turns character rows into 256 colours. A dot is transparent. */
export function tile(palette,rows){
  if(rows.length!==16||rows.some(row=>row.length!==16))throw Error('A tile has 16 rows of 16 pixels');
  return [...rows.join('')].map(key=>{
    if(key==='.')return null;
    if(!palette[key])throw Error('No colour for '+key);
    return palette[key];
  });
}
export const ramp=(keys,hex)=>Object.fromEntries(hex.split(' ').map((colour,i)=>[keys[i],'#'+colour]));

export function blockModel(elements){
  // A face names a material of the mod or a texture of the game.
  const textures={};
  const parts=elements.map(e=>({...e,faces:Object.fromEntries(Object.entries(e.faces).map(([side,face])=>{
    const own=face.texture.startsWith('#'),key=own?face.texture.slice(1):face.texture.split('/').pop();
    textures[key]=own?'furnitureanddecor:block/'+key:face.texture;
    return [side,{...face,texture:'#'+key}];
  }))}));
  return {parent:'minecraft:block/block',textures:{particle:'#'+Object.keys(textures)[0],...textures},
    display:display(bounds(parts.map(extent))),elements:parts};
}
