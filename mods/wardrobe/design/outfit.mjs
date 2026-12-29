// Builds an outfit with an atlas of its own. Skin-pixel coordinates, front toward positive Z.
import {writeFileSync} from 'node:fs';
import {encodePng} from '../../furnitureanddecor/design/lib/png.mjs';
const out=(name,data)=>writeFileSync(new URL('../mod/assets/wardrobe/textures/'+name+'.png',import.meta.url),data);
/** A cuboid from `lo` to `hi`, covered with one tile of the atlas and larger by `grow` on every side. */
export function box(tile,lo,hi,grow=0){
  const [w,h,d]=hi.map((v,i)=>Math.max(1,Math.round(v-lo[i])));
  const uv=(a,b)=>[16*tile,0,a,b];
  return [lo,hi,grow,uv(w,h),uv(w,h),uv(d,h),uv(w,d),uv(w,d)];
}
export const part=(bone,...boxes)=>({bone,boxes});
/** Both arms or legs: the boxes of the left one and their mirror image. */
export function pair(bone,...boxes){
  return [part('Left'+bone,...boxes),part('Right'+bone,...boxes.map(([l,h,...rest])=>
    [[-h[0],l[1],l[2]],[-l[0],h[1],h[2]],...rest]))];
}
/**
 * Writes the icons, the atlas and the pattern. A tile is either three colours, for a worn fabric in the shadow, the
 * plain and the light tone, or a drawing of 16 rows.
 */
export function outfit(name,{ink,icons,tiles,kit}){
  const pixel=(array,width,x,y,key)=>array.set(Buffer.from(ink[key]+'ff','hex'),(y*width+x)*4);
  for(const [slot,rows] of Object.entries(icons)){
    const icon=new Uint8Array(16*16*4);
    const x0=Math.floor((16-Math.max(...rows.map(r=>r.length)))/2),y0=Math.floor((16-rows.length)/2);
    rows.forEach((row,y)=>[...row].forEach((key,x)=>{if(key!=='.')pixel(icon,16,x0+x,y0+y,key)}));
    out('item/'+name+'_'+slot,encodePng(16,16,icon));
  }
  const atlas=new Uint8Array(256*256*4);
  for(const [i,tile] of tiles.entries()){
    for(let y=0;y<16;y++)for(let x=0;x<16;x++){
      const seed=(x*13+y*23+x*y*3+i*5)%17;
      const worn=()=>tile[y===15||seed<2?0:y===0||seed===8?2:1];
      pixel(atlas,256,i*16+x,y,Array.isArray(tile)?tile[y][x]:worn());
    }
  }
  out('entity/'+name,encodePng(256,256,atlas));
  const pattern=Object.fromEntries(Object.entries(kit).map(([slot,parts])=>[name+'_'+slot,parts]));
  writeFileSync(new URL(name+'.json',import.meta.url),JSON.stringify(pattern)+'\n');
}
