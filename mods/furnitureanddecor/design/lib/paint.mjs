// Painters for wood and cloth, by the rules of the game's own blocks: planks four pixels high
// with long grain and a dark joint, cloth in soft folds of a few close tones like a bed.
// A painter takes a side with its width and height and returns rows of tones such as 'w5'.
// Every pixel of a texture covers one pixel of the model.
import {bounds,display,extent} from './model.mjs';

const ramp=text=>text.split(' ').map(c=>'#'+c);
export const tones={
  w:ramp('553a1f 5a4424 614b2e 70522e 7a5a34 82613a 886539 977247'), // spruce
  d:ramp('291a0c 301e0e 3a2411 3e2912 492f17 4f3218 53381a 65461f'), // dark oak
  b:ramp('8a5a16 cc8e27 f5cc27 ffe048 fffd90'),                      // brass
  h:ramp('5f2a18 8a452d b0603f c9754f e3946f'),                      // copper: knobs, studs and other fittings
  i:ramp('353535 3f3f3f 686868 8a8a8a'),                             // iron
  k:ramp('a8b0b1 c7d3d3 e0e5e5 efefef ffffff'),                      // white wool
  f:ramp('1c3020 294a2c 38623a 4d7d4b 659a5e'),                      // fir
  n:ramp('177c04 4a8f28 55ab2d 74c441'),                             // stems
  r:ramp('6b1213 902120 ac2922 bf3b33 ed302c'),                      // ribbon and berries
  y:ramp('f19d25 f5ba27 fed639 fff6a8'),                             // pollen and lamps
  j:ramp('6f5527 8b6c33 a68443 bf9d58 d2b472'),                      // straw
  q:ramp('5a2a1c 74382a 8f503f a8604a'),                             // flower pots
  s:ramp('2e2010 3b2a17 593d29 79553a'),                             // hollows and soil
  u:ramp('3b2010 9a5f28 c6813c dc9f58'),                             // cocoa and biscuits
  g:ramp('5a595a 636363 6a6d6a 787678 7f7f7f 9c999c'),                 // cut stone
  t:ramp('20386b 2f5aa0 4478c8 1f6b3a 38934f 7a2f86 a34cb0'),        // book spines
};
// Four tones for the sides, then three more for the top, as on the beds of the game.
const seven=(name,text)=>[name,text.split(' ')];
export const dyes={
  red:seven('Czerwony','6b1213 851a1a 902120 a22722 ac2922 b53129 bf3b33'),
  orange:seven('Pomarańczowy','b44800 c55500 d55900 e66500 f67510 ff8118 ff9929'),
  yellow:seven('Żółty','c98a08 de9d08 e6a510 f6b618 ffc218 ffce29 ffda39'),
  lime:seven('Limonkowy','417910 529510 5aa510 62b618 73ba18 7bc618 8bce29'),
  green:seven('Zielony','2f3d11 364612 3f5312 4a6313 577514 608116 658718'),
  cyan:seven('Błękitny','084747 0c5f5e 0f6968 108887 129493 129e9d 16abaa'),
  light_blue:seven('Jasnoniebieski','16689f 187db4 2085c5 208dcd 2995d5 29a1d5 31aede'),
  blue:seven('Niebieski','202b61 2c3b85 35479a 3a4da5 3f53b3 455abe 406fc2'),
  purple:seven('Fioletowy','431171 52188b 621c9c 6a24a4 7b28ac 832cb4 8b30bd'),
  magenta:seven('Karmazynowy','791a72 8b2883 9c2894 a42c9c b438ab bd3cb4 c544b4'),
  pink:seven('Różowy','983157 b04b70 c55983 de6594 ee799c f689ac f699b4'),
  brown:seven('Brązowy','56341b 5b371d 643d21 724728 84532f 8f5b35 9a643d'),
  white:seven('Biały','a8b0b1 c2c2c2 c7d3d3 e0e5e5 efefef f8f8f8 ffffff'),
  light_gray:seven('Jasnoszary','53534c 62655a 6a6d62 7d7f77 888a80 93958c a3a09a'),
  gray:seven('Szary','394441 4a5052 4a595a 526162 596b71 627173 6a757b'),
  black:seven('Czarny','050507 0f0f14 141418 1a1a1f 1f1f24 232328 28282e'),
};
/** The seven tones of a dye, one for a pattern on white wool and one for a pattern on the cloth itself. */
export const cloth=dye=>{
  const t=dyes[dye][1];
  return [...t,dye==='white'?'8fa3ad':dye==='yellow'?t[0]:t[3],dye==='white'?'8fa3ad':'efefef'].map(c=>'#'+c);
};

export const hash=(...n)=>{
  let h=2166136261;
  for(const v of n)h=Math.imul(h^(v+977),16777619);
  h=Math.imul(h^(h>>>15),1274126177);
  return ((h^(h>>>16))>>>0)/4294967296;
};
export const grid=(w,h,at)=>Array.from({length:h},(_,y)=>Array.from({length:w},(_,x)=>at(x,y)));
export const clamp=(v,min,max)=>Math.max(min,Math.min(max,v));
/** A drawing with one character a pixel. Digits are tones of `key`, letters come from the list, dots stay empty. */
export const letters={
  // cloth
  o:'c1',p:'c2',q:'c3',Q:'c4',P:'c5',O:'c6',x:'c7',w:'c8',
  // white wool
  u:'k0',v:'k1',V:'k2',W:'k3',Z:'k4',
  // plants
  a:'n0',g:'n1',G:'n2',H:'n3',e:'f0',E:'f1',f:'f2',F:'f3',
  // ribbon, pollen, brass, iron, hollows
  k:'r1',r:'r2',R:'r3',T:'r4',y:'y1',Y:'y2',b:'b1',B:'b2',D:'b3',A:'b0',m:'i1',M:'i2',s:'s0',S:'s1',
};
export const drawing=(key,...rows)=>()=>rows.map(row=>[...row].map(c=>c==='.'?null:/\d/.test(c)?key+c:letters[c]));

// Wood. Three boards and a half, each with a light upper edge, long grain and a dark joint.
export const boards=[
  '6655666656166656','4554455525554455','3445554423344554','0110001210121101',
  '5662656665566666','5542555454455444','4432445334455344','1000121001100011',
  '6656666556566126','4555443455445525','4445533344554423','0121001100010121',
  '6566656166566655','5445455255444555','3344554233445443','0011001200110010',
].map(row=>[...row].map(Number));
/** Boards along the longer side of a face. Slim pieces are cut from one board. */
export const timber=(key,{down}={})=>(side,w,h)=>{
  const upright=down??h>w,[length,across]=upright?[h,w]:[w,h];
  const shift=Math.floor(hash(w,h,side.length,key.charCodeAt(0))*16),board=4*Math.floor(hash(h,w,side.charCodeAt(1))*4);
  const slim=[[1],[0,2],[0,1,2],[0,1,1,2]][across-1];
  return grid(w,h,(x,y)=>{
    const [run,line]=upright?[y,x]:[x,y];
    const tone=boards[slim?board+slim[line]:line%16][(run+shift+(slim?0:(line>>2)*5))%16];
    const end=slim&&run===length-1?-1:0;
    return key+clamp((slim?Math.max(3+(line===0),tone):tone)+end-(side==='down'?2:0),0,7);
  });
};
export const wood=timber('w'),dark=timber('d');
/** Boards in the shade of a frame. */
export const sunken=(key,down)=>(side,w,h)=>timber(key,{down})(side,w,h).map(row=>row.map(p=>key+Math.max(0,p[1]-2)));
/** Legs end in a shoe of dark oak. */
export const shod=(side,w,h)=>{
  if(side==='up'||side==='down')return dark(side,w,h);
  const leg=timber('w',{down:true})(side,w,h),shoe=timber('d',{down:true})(side,w,h);
  return leg.map((row,y)=>y<h-2?row:y===h-2?shoe[y].map((_,x)=>'d'+(x===0?7:6)):shoe[y]);
};

// Cloth. The weave of wool: short threads side by side, one light row between two dull ones.
export const weft=[
  '2233221122332212','3443322233443223','2332211122332112','1122112211221122',
  '2211233322112233','3322344432233344','2211223321122233','1122112211221121',
  '2332211223322112','4433222344332223','3322111233221112','2211122122111221',
  '1122332211223322','2233443222334432','1122332111223321','2211221122112211',
].map(row=>[...row].map(Number));
export const wave=(x,y,seed)=>{
  const [i,j]=[Math.floor(x),Math.floor(y)],s=v=>v*v*(3-2*v),[u,v]=[s(x-i),s(y-j)],at=(a,b)=>hash(i+a,j+b,seed);
  return (at(0,0)*(1-u)+at(1,0)*u)*(1-v)+(at(0,1)*(1-u)+at(1,1)*u)*v;
};
export const soft=({seed=1,back=0}={})=>(side,w,h)=>grid(w,h,(x,y)=>{
  const thread=weft[(y+seed*4)%16][(x+seed*5)%16]-2;
  if(side==='up'){
    const rim=Math.min(x,w-1-x,h-1-y);
    return 'c'+clamp(Math.round(4+thread-(rim===0?1:0)-(y<back?2-y*.5:0)),2,6);
  }
  if(side==='down')return 'c0';
  if(y===h-1)return 'c'+(h>2?0:1);
  const drop=y/(h-1);
  return 'c'+clamp(Math.round(4+thread*.6-drop*1.6-(x===w-1?1:0)),1,y===0?5:4);
});
/** The back of a seat: woven cloth with a light upper edge and a seam around it. */
export const upholstery=(side,w,h)=>{
  const cloth=soft({seed:4})(side,w,h);
  return side!=='south'?cloth:grid(w,h,(x,y)=>y===0?'c6':x===0||x===w-1||y===h-1?'c2':y===1?'c5':'c'+clamp(1+weft[(y+2)%16][(x+3)%16],2,5));
};
/** A stuffed roll: light on top, dark where it turns under. */
export const rolled=(side,w,h)=>grid(w,h,(x,y)=>{
  const fold=wave((x+y)/4,y/2,w+7);
  if(side==='down')return 'c1';
  if(side==='up')return 'c'+(y===0||y===h-1||w<h&&(x===0||x===w-1)?(fold>.6?6:5):fold>.35?6:5);
  return 'c'+clamp(Math.round(4.9-y*(3.6/(h-1))+fold*1.2-.6),1,5);
});
/** The end of a roll, gathered under a brass nail. */
export const rollEnd=drawing('c','4554','5313','53b2','2321');
/** A row of brass nails along the lower edge. */
export const nailed=paint=>(side,w,h)=>{
  const out=paint(side,w,h);
  if(side!=='up'&&side!=='down')out[h-1]=out[h-1].map((c,x)=>x%2?'b1':c);
  return out;
};
/** Boards painted in the colour of the cloth. */
export const painted=(side,w,h)=>timber('w',{down:false})(side,w,h).map(row=>row.map(p=>'c'+[1,1,2,2,3,4,4,5][p[1]]));
export const drawer=(side,w,h)=>{
  const base=painted(side,w,h);
  return grid(w,h,(x,y)=>y===0?'c6':x===0?'c5':y===h-1||x===w-1?'c1':base[y][x]);
};
export const flat=pixel=>(side,w,h)=>grid(w,h,()=>pixel);
/** White wool, shaded like a pillow. */
export const white=(side,w,h)=>grid(w,h,(x,y)=>{
  if(side==='up')return 'k'+(x===0||x===w-1?2:4);
  if(side==='down')return 'k0';
  if(y===h-1)return 'k0';
  if(x===0||x===w-1)return 'k1';
  return 'k'+(y===0?3:hash(x>>1,y>>1,w)<.25?2:3);
});
/** Lays a drawing over a painter. */
export const over=(under,picture,[ox,oy]=[])=>(side,w,h)=>{
  const top=picture(),base=under(side,w,h),x0=ox??(w-top[0].length>>1),y0=oy??(h-top.length>>1);
  top.forEach((row,y)=>row.forEach((p,x)=>{if(p&&base[y+y0]?.[x+x0]!==undefined)base[y+y0][x+x0]=p;}));
  return base;
};

// Woven strips, in rows from hem to hem: a table runner, and its winter version.
export const weave={
  plain:['qwQPwq','pwPQwq','qwPPwp','qwQPwq','qwPQwq','pwQQwq','qwPQwp','qwQPwq'],
  // Red with white hems and a ring of stitches.
  dinner:['VPQQPV','VPwwPV','VwPQwV','VwQPwV','VPwwPV','VPQQPV','VqQQqV','VQPPQV'],
  winter:['WxxxxW','WxWWxW','VWWWWV','WxWWxW','WxxxxW','WWxxWW','WxxxxW','WWxxWW'],
};
export const strip=(style,down)=>(side,w,h)=>grid(w,h,(x,y)=>{
  const [a,b]=down?[x,y]:[y,x];
  return letters[weave[style][b%8][a]];
});
export const fringed=paint=>(side,w,h)=>{
  const out=paint(side,w,h);
  if(side!=='up'&&side!=='down')out[h-1]=out[h-1].map((_,x)=>x%2?null:'k1');
  return out;
};
export const covered=(under,cloth,[x0,y0,x1,y1])=>(side,w,h)=>{
  const base=under(side,w,h),top=cloth(side,x1-x0,y1-y0);
  return grid(w,h,(x,y)=>x>=x0&&x<x1&&y>=y0&&y<y1?top[y-y0][x-x0]:base[y][x]);
};

/** The wool of the winter collection. The last two are for a pattern on white wool and on the cloth. */
export const wool={
  red:cloth('red'),
  fir:ramp('16281a 1c3020 294a2c 315737 38623a 42703f 4d7d4b 38623a efefef'),
  navy:ramp('141c42 1a2454 202b61 27357a 2c3b85 35479a 3f53b3 2c3b85 efefef'),
  cream:ramp('a98f61 bda376 d0b98c dbc79c e6d5ae efe1c0 f7edd3 902120 a22722'),
};
/** Fixes the colour of the cloth, for pieces that mix several. */
export const dyed=(shades,paint)=>(side,w,h)=>paint(side,w,h).map(row=>row.map(p=>p?.[0]==='c'?shades[p[1]]:p));

/** A box in whole pixels. `sides` replaces a painter on one side, or leaves it out with null. */
export function block(x,y,z,w,h,d,paint,sides={},extra={}){
  const faces={};
  for(const side of ['south','north','east','west','up','down']){
    const own=side in sides?sides[side]:paint;
    if(!own)continue;
    const [fw,fh]=side==='up'||side==='down'?[w,d]:side==='east'||side==='west'?[d,h]:[w,h];
    // A face of half a pixel still shows a whole one.
    faces[side]=own(side,Math.ceil(fw),Math.ceil(fh));
  }
  return {from:[x,y,z],to:[x+w,y+h,z+d],faces,...extra};
}
/** A flat drawing facing south, seen from both sides like a ladder. */
export function sheet(x,y,z,picture,extra={}){
  const face=picture('south'),[w,h]=[face[0].length,face.length];
  return {from:[x,y,z],to:[x+w,y+h,z],faces:{south:face,north:face.map(row=>[...row].reverse())},shade:false,...extra};
}
/** The same drawing lying on the ground, its top towards the north. */
export function mat(x,y,z,picture,extra={}){
  const face=picture('up'),[w,h]=[face[0].length,face.length];
  return {from:[x,y,z],to:[x+w,y,z+h],faces:{up:face,down:[...face].reverse()},shade:false,...extra};
}
/** Two drawings standing crosswise, as flowers do in the game. */
export function cross(x,y,z,picture){
  const w=picture()[0].length;
  return [45,-45].map(angle=>sheet(x-w/2,y,z,picture,{rotation:{angle,axis:'y',origin:[x,y,z]}}));
}

export const plain=pixel=>pixel&&(pixel[0]==='#'?pixel:pixel[0]==='c'?null:tones[pixel[0]][pixel[1]]);

/** Packs the faces into sheets of 16 × 16 and returns models that point at them. A face that is not a drawing stays as it is. */
export function pack(models){
  const sheets=[],seen=new Map();
  const place=face=>{
    // One pixel is enough for a face of one colour.
    const single=face.flat().every(p=>p&&p===face[0][0]),pixels=single?[[face[0][0]]]:face;
    const name=rows=>rows.map(row=>row.join()).join('/'),key=name(pixels);
    // Mirrored faces share their pixels.
    for(const [flipX,flipY] of [[false,false],[true,false],[false,true],[true,true]]){
      const rows=pixels.map(row=>flipX?[...row].reverse():row),at=seen.get(name(flipY?rows.reverse():rows));
      if(at)return {...at,x:flipX?at.x+at.w:at.x,y:flipY?at.y+at.h:at.y,w:flipX?-at.w:at.w,h:flipY?-at.h:at.h};
    }
    const [w,h]=[pixels[0].length,pixels.length],dyed=/c\d/.test(key);
    if(w>16||h>16)throw Error('A face is larger than a texture');
    let spot;
    const free=(s,x,y)=>pixels.every((row,j)=>row.every((_,i)=>s.used[(y+j)*16+x+i]===undefined));
    for(const [index,s] of sheets.entries()){
      if(s.dyed!==dyed||spot)continue;
      for(let y=0;y<=16-h&&!spot;y++)for(let x=0;x<=16-w&&!spot;x++)if(free(s,x,y))spot={index,x,y};
    }
    if(!spot){sheets.push({dyed,used:Array(256)});spot={index:sheets.length-1,x:0,y:0};}
    pixels.forEach((row,j)=>row.forEach((p,i)=>{sheets[spot.index].used[(spot.y+j)*16+spot.x+i]=p??null;}));
    seen.set(key,{...spot,w,h});
    return seen.get(key);
  };
  // Large faces first leave the fewest gaps.
  const faces=models.flatMap(m=>m.flatMap(e=>Object.values(e.faces))).filter(Array.isArray);
  for(const f of [...faces].sort((a,b)=>b.length*b[0].length-a.length*a[0].length))place(f);
  const packed=models.map(m=>m.map(e=>({...e,faces:Object.fromEntries(Object.entries(e.faces)
    .filter(([,f])=>!Array.isArray(f)||f.flat().some(Boolean)).map(([side,f])=>{
      if(!Array.isArray(f))return [side,f];
      const {index,x,y,w,h}=place(f);
      return [side,{texture:index,uv:[x,y,x+w,y+h]}];
    }))})));
  return {sheets,models:packed};
}

/** Writes painted models that share their sheets. A face may also name a texture of the game, and so may the crumbs. `mod` owns the sheets. */
export function publish(name,models,emit,skin,crumbs,mod='furnitureanddecor'){
  const packed=pack(Object.values(models)),ref=i=>name+'_'+String.fromCharCode(97+i);
  for(const [i,{used}] of packed.sheets.entries())skin(ref(i),Array.from(used,p=>plain(p??null)));
  for(const [i,id] of Object.keys(models).entries()){
    const textures={};
    const elements=packed.models[i].map(e=>({...e,faces:Object.fromEntries(Object.entries(e.faces).map(([side,{texture,uv,...rest}])=>{
      const own=typeof texture==='number',key=own?ref(texture):texture.split('/').pop();
      textures[key]=own?mod+':block/'+key:texture;
      return [side,{texture:'#'+key,uv,...rest}];
    }))}));
    // Crumbs of the cloth, not of the frame.
    textures.particle='#'+(crumbs?.split('/').pop()??Object.keys(textures).find(key=>key.startsWith(name))??Object.keys(textures)[0]);
    emit(id,{parent:'minecraft:block/block',textures,display:display(bounds(elements.map(extent))),elements});
  }
}
