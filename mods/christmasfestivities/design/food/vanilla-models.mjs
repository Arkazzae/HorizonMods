import {sculpt,everyday} from './everyday.mjs';
import {vanilla} from './vanilla.mjs';
import {drawings} from './vanilla-art.mjs';

export const vanillaBites={};
export const vanillaShapes={};
const pigment=code=>'pixel_'+code;
const horizontal=new Set(['cod','cooked_cod','salmon','cooked_salmon','tropical_fish','melon_slice','pumpkin_pie']);

// Receding layers on the front and back follow the outline of the food.
// Markings are restricted to the skin so a cut reveals a different center.
function solid({id,part}){
  const {rows,radius,inside}=drawings[id];
  const wide=horizontal.has(id),w=rows[0].length,h=rows.length,x0=Math.floor((16-w)/2);
  const front=(x,y)=>rows[h-1-y]?.[x-x0];
  const has=(x,y)=>!!front(x,y)&&front(x,y)!=='.';
  const columns=[];
  for(let y=0;y<h;y++)for(let x=x0;x<x0+w;x++){
    if(!has(x,y))continue;
    let r=1;
    while(r<radius&&has(x-r,y)&&has(x+r,y)&&has(x,y-r)&&has(x,y+r))r++;
    const depth=Math.min(radius,1+Math.round(Math.sqrt((r-1)*radius)));
    columns.push({x,y,depth,code:front(x,y)});
  }
  const marks=[];
  for(let n=0;n<3;n++){
    const cells=new Map();
    const extent=wide?w:h;
    for(const {x,y,depth,code} of columns){
      const along=wide?x-x0:h-y-1;
      for(let z=8-depth;z<8+depth;z++){
        const scallop=((wide?y:x)+Math.floor(z/2))%4<2?1:0;
        const cut=n?Math.floor(extent*n/3)+scallop:0;
        if(along<cut)continue;
        const skin=z===8-depth||z===7+depth||depth===1;
        const color=n&&along===cut?inside:skin||!n&&along===0?code:
          (['k','W','w','g'].includes(code)?inside:code);
        cells.set(x+y*16+z*256,pigment(color));
      }
    }
    // A cut may sever a leaf or fin. Keep only the connected piece
    // still held by the player, with no floating fragments.
    const left=new Set(cells.keys());
    let body=[];
    while(left.size){
      const start=left.values().next().value;
      left.delete(start);
      const connected=[start];
      for(const i of connected){
        const neighbors=[i-256,i+256];
        if(i%16>0)neighbors.push(i-1);
        if(i%16<15)neighbors.push(i+1);
        if((i>>4&15)>0)neighbors.push(i-16);
        if((i>>4&15)<15)neighbors.push(i+16);
        for(const j of neighbors)if(left.delete(j))connected.push(j);
      }
      if(connected.length>body.length)body=connected;
    }
    const kept=new Set(body);
    const shape=sculpt((x,y,z)=>{
      const i=x+y*16+z*256;
      if(kept.has(i))return cells.get(i);
    });
    vanillaShapes[part+'_'+n]=shape;
    // Aim the leading face of the remaining food at the mouth.
    const score=([x,y,z])=>(wide?x:-y)*4+Math.abs((wide?y-h/2:x-8))*.5-Math.min(z,10)*.24;
    const points=body.map(i=>[(i%16)+.5,(i>>4&15)+.5,(i>>8)+.5]);
    marks.push(points.reduce((best,p)=>score(p)<score(best)?p:best));
  }
  const size=Math.min(.93,11.8/Math.max(w,h));
  vanillaBites[part]=wide?
    [[11,Math.max(1,h/2-2),8],size,[12,-10,-20],marks,[[.37,-.43,-.73],[8,14,-8]]]:
    [[8,1,8],size,[[24,9,-14],[24,-12,9],[18,8,-9]],marks,[[.37,-.44,-.74],[7,14,-9]]];
}

function gilded({id,part}){
  const enchanted=id.startsWith('enchanted');
  const colors={apple_skin:'y',ribbon:'o',apple_shine:'z',leaf:enchanted?'Q':'L'};
  for(let n=0;n<3;n++){
    vanillaShapes[part+'_'+n]=everyday['apple_'+n].map(([x,y,z,X,Y,Z,m])=>{
      let c=colors[m];
      if(c==='y'&&enchanted&&(x+y+2*z)%7<2)c='Q';
      return [x,y,z,X,Y,Z,c?pigment(c):m];
    });
  }
}
for(const item of vanilla){
  if(item.style!=='snack'||['apple','bread'].includes(item.id))continue;
  if(item.id.endsWith('golden_apple'))gilded(item);
  else solid(item);
}

// Seven portions and a separate layer of cream, built on a 14px square.
for(let i=0;i<7;i++){
  const x=1+i*2;
  const slice=[
    [x,0,1,x+2,2,15,'roll_crust'],[x,2,1,x+2,3,15,'cream'],
    [x,3,1,x+2,5,15,'bun'],[x,6,1,x+2,8,15,'snow'],
    [x,5,i%2?2:1,x+2,6,i%2?15:14,'bun'],
    [x,5,i%2?1:14,x+2,6,i%2?2:15,'snow'],
  ];
  for(const z of i%2?[3,11]:[6])slice.push([x,8,z,x+1.7,8.35,z+1.7,'pixel_R']);
  vanillaShapes['cake_slice_'+i]=slice;
}

function vessel(){
  const sides=[];
  for(const [y,h,r] of [[0,2,4],[2,4,5],[6,4,6],[10,1,6]]){
    const m=y===10?'pixel_I':y===6?'pixel_U':'pixel_u';
    const a=8-r,b=8+r;
    for(const edge of [a,b-1]){
      sides.push([a,y,edge,b,y+h,edge+1,m],[edge,y,a+1,edge+1,y+h,b-1,m]);
    }
  }
  sides.push([5,0,5,11,1,11,'pixel_u']);
  for(const x of [1,14])sides.push([x,7,7,x+1,9,9,'pixel_u'],[x,8,5,x+1,9,7,'pixel_i']);
  sides.push([1,8,1,2,9,5,'pixel_i'],[14,8,1,15,9,5,'pixel_i'],[2,8,1,14,9,2,'pixel_i']);
  return sides;
}
vanillaShapes.mc_milk_bucket=vessel();
vanillaShapes.mc_milk_bucket_top=[[3,9,3,13,10,13,'snow']];

export const broths={
  mushroom_stew:['d',[0xeac498,0x844432,0xffddb5,0xb55638,0x68763f,0x60422e]],
  beetroot_soup:['r',[0xd84d50,0x9a1f2c,0xffead5,0xffddbe,0x69a639,0x568432]],
  rabbit_stew:['e',[0xc15e24,0xfb7927,0xf6d171,0x954c2a,0x754133,0x75a735]],
  suspicious_stew:['G',[0xebacd6,0xb56fc8,0xffce36,0xa6c956,0x803b9a,0x4a8532]],
};
