// What the kitchens of this mod and of Food & Festivities are drawn with: spruce, oak, stone and
// iron in the tones of the game, and boxes of whole pixels painted a side at a time.
import {block,sunken,timber,wood} from './paint.mjs';

export const pair=(a,b,f)=>[a,b].flatMap(f);
export const upright=timber('w',{down:true}),post=timber('d',{down:true});
export const shades=text=>text.split(' ').map(c=>'#'+c);
export const spruce=['w0','w1','w2','w3','w4','w5','w6','w7'];
export const oak=shades('5f4a28 7e6237 967441 a5854d af8f55 b8945f c29d62 cfae74');
export const stone=shades('626263 7b7b7c 8d8d8e 9b9b9b a8a8a8 b7b7b7 c9c9c8');
export const cast=shades('232327 34343a 4a4a51 686870 8f8f98');
export const glaze=shades('9c917f c3b8a3 ddd4c1 eee7d8 faf6ec');
export const ink={
  // Iron, copper, hollows, and dark oak for grips.
  m:'#3f3f3f',n:'#686868',M:'#8f8f8f',a:'#8a452d',y:'#b0603f',Y:'#d07c55',s:'#1f150a',S:'#2e2010',d:'#3a2411',D:'#53381a',
  // Glass, ice and frost.
  g:'#a9cbd4',G:'#e4f3f5',h:'#86aeba',c:'#7ca5f4',C:'#92b9fe',e:'#c8dcff',f:'#c3d9ea',F:'#eef6fb',
  // Leaves, flowers and fruit, blue glaze.
  t:'#a68443',T:'#7d5f2e',k:'#266325',l:'#4a8f28',L:'#74c441',r:'#902120',R:'#ed302c',o:'#ac3900',O:'#ff8e09',b:'#3f62a8',B:'#2b4683',
};
/** A drawing by hand. Digits are tones of `ramp`, letters come from the list, dots stay empty. */
export const art=(ramp,...rows)=>{
  const picture=rows.map(row=>[...row].map(c=>{
    if(c==='.')return null;
    const pixel=/\d/.test(c)?ramp[c]:ink[c];
    if(!pixel)throw Error('No colour for '+c);
    return pixel;
  }));
  if(picture.some(row=>row.length!==picture[0].length))throw Error('Uneven rows: '+rows.join('/'));
  return (side,w=picture[0].length,h=picture.length)=>{
    if(w!==picture[0].length||h!==picture.length)throw Error(`A ${w} × ${h} face got a drawing of ${picture[0].length} × ${picture.length}: ${rows[0]}`);
    return picture.map(row=>[...row]);
  };
};
export const flipped=picture=>(...at)=>picture(...at).map(row=>[...row].reverse());
/** Repeats a drawing from a point on, so that pieces side by side continue each other. */
export const cut=(picture,x0=0,y0=0)=>(side,w,h)=>{
  const tile=picture();
  return Array.from({length:h},(_,y)=>Array.from({length:w},(_,x)=>tile[(y0+y)%tile.length][(x0+x)%tile[0].length]));
};
export const plain=(ramp,tones)=>(side,w,h)=>Array.from({length:h},(_,y)=>Array.from({length:w},(_,x)=>{
  const [top,left,middle,right,under]=[...tones];
  return ramp[side==='up'?top:side==='down'?under:y===0&&h>1?top:x===w-1&&w>1?right:x===0?left:middle];
}));
/** A front with plain edges, for doors and drawers one pixel thick. */
export const panel=(x,y,z,picture,edge=plain(spruce,'76532'))=>{
  const face=picture();
  return block(x,y,z,face[0].length,face.length,1,edge,{south:picture,north:null});
};
export const iron=plain(cast,'43210'),copper=plain([ink.a,ink.y,ink.Y],'21100');
export const knob=(x,y,z,w=1)=>block(x,y,z,w,1,1,copper,{north:null});
export const linen=shades('f6f1e7 d8cdbd dc8d80 bd685d b3332a 861f1b');
