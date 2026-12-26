import { readFileSync } from 'node:fs';
import { SHAPES, strandDesigns } from './lib/hung.mjs';
import { decodePng, rgb } from './lib/png.mjs';
import { cornersOf } from './lib/preview.mjs';

const file = path => new URL(path, import.meta.url);
const shapes = Object.fromEntries(['hook','bulb','globe','star','drop_short','drop','drop_long'].map(id => [id, SHAPES[id]]));
const textures = {};
for (const name of new Set([...Object.values(shapes).flat().map(b => b.texture), 'strung_iron','strung_paper'])) {
  const img = decodePng(readFileSync(file('materials/'+name+'.png')),name);
  textures[name] = Array.from({length:256},(_,i) => rgb(img.at(i%16,i>>4)));
}
const cube = ['up','down','south','north','west','east'].map(side => {
  const [a,b,,d] = cornersOf({from:[0,0,0],to:[1,1,1]},side);
  return [...a,...b,...d];
});
export const lightScript = strandDesigns.toString()+'\n'+readFileSync(file('string-lights.js'),'utf8')
  .replace('/*DATA*/',()=>JSON.stringify({cube,shapes,textures}));

// A full model for the inventory. In the world, each pendant follows its own joint.
export const strands=[];
export function lightModels(emit) {
  const {ideas,village,part}=strandDesigns(shapes);
  const names=['lantern','house','stocking','bulbs','globe','star','icicles'];
  for(const [index,[name,,count,pick]] of [...ideas,...village].entries()){
    const points=[part(0,15,7.5,16,1,1,'strung_cable')];
    const starts=[];
    const copies=Math.max(1,Math.round(count/6));
    for(let i=0;i<copies;i++){
      starts.push(points.length);
      const [style,hue,size=1]=pick(i);
      for(const b of shapes[style]){
        const place=p=>[8*(2*i+1)/copies+p[0]*size,15+p[1]*size,8+p[2]*size];
        points.push({...b,from:place(b.from),to:place(b.to),colour:b.colour??(b.tint?hue:0xffffff)});
      }
    }
    const colours={}, rows=Array.from({length:16},()=>Array(16).fill('0'));
    const tiles=new Map();
    const parts=points.map(({from,to,texture,colour=0xffffff,glow})=>{
      const key=texture+colour;
      if(!tiles.has(key)){
        const n=tiles.size;
        if(n>=16)throw Error('Strand atlas overflow');
        const u=(n%4)*4,v=(n>>2)*4;
        tiles.set(key,[u,v,u+4,v+4]);
        for(let y=0;y<4;y++)for(let x=0;x<4;x++){
          const sample=texture==='strung_satin'?[255,255,255]:textures[texture][(6+y)*16+6+x];
          const code=String.fromCharCode(0x100+n*16+y*4+x);
          rows[v+y][u+x]=code;
          colours[code]='#'+sample.map((c,i)=>Math.round(c*((colour>>(16-8*i))&255)/255).toString(16).padStart(2,'0')).join('');
        }
      }
      const faces=Object.fromEntries(['north','south','east','west','up','down'].map(dir=>[dir,{texture:'#skin',uv:tiles.get(key)}]));
      return {from,to,faces,...(glow?{light_emission:14,shade:false}:{})};
    });
    strands.push({id:'strand_'+names[index],parts,starts});
    colours[0]=colours[String.fromCharCode(0x100)];
    emit(names[index],name,rows.map(row=>row.join('')).join('\n'),parts,.2,colours,'strand_');
  }
}
