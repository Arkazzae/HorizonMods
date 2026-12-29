// A brick fireplace with a stone arch under a spruce mantel. The bricks, the dark lining and
// the campfire are those of the game, pixel for pixel, so they line up with brick walls around.
// Units are sixteenths of a block, the floor of the room is at zero.
import {block,clamp,dark,grid,hash,publish,timber,wood} from './paint.mjs';

const game=name=>'minecraft:block/'+name;
const bricks=game('bricks'),lining=game('deepslate_bricks'),clay=game('terracotta');
const FACES={
  south:(x,y,z,X,Y)=>[x,16-Y,X,16-y],north:(x,y,z,X,Y)=>[16-X,16-Y,16-x,16-y],
  east:(x,y,z,X,Y,Z)=>[16-Z,16-Y,16-z,16-y],west:(x,y,z,X,Y,Z)=>[z,16-Y,Z,16-y],
  up:(x,y,z,X,Y,Z)=>[x,z,X,Z],down:(x,y,z,X,Y,Z)=>[x,16-Z,X,16-z],
};
/** Cuts a span where one block of the world meets the next. */
const cells=(from,size)=>{
  const out=[];
  for(let at=from;at<from+size;){
    const next=Math.min(from+size,16*Math.floor(at/16)+16);
    out.push([at,next]);
    at=next;
  }
  return out;
};
/** A box of a full block of the game with its pixels where the block would have them. */
function masonry(x,y,z,w,h,d,texture,sides={}){
  const out=[];
  for(const [a,A] of cells(x,w))for(const [b,B] of cells(y,h)){
    const faces={},inner={west:a>x,east:A<x+w,down:b>y,up:B<y+h},local=(v,cell)=>v-16*Math.floor(cell/16);
    for(const [side,uv] of Object.entries(FACES)){
      const own=side in sides?sides[side]:texture;
      if(own&&!inner[side])faces[side]={texture:own,uv:uv(local(a,a),local(b,b),z,local(A,a),local(B,b),z+d)};
    }
    out.push({from:[a,b,z],to:[A,B,z+d],faces});
  }
  return out;
}

/** Cut stone: a light upper edge, a dark joint below and to the right of every piece. */
const hewn=(across=99,down=99)=>(side,w,h)=>grid(w,h,(x,y)=>{
  const [i,j]=[x%across,y%down],right=i===across-1||x===w-1,low=j===down-1||y===h-1;
  if(side==='down')return 'g1';
  if(low)return right?'g0':'g1';
  if(j===0)return right?'g3':'g5';
  if(right)return 'g1';
  return 'g'+clamp(2+Math.round(hash(x>>1,y,w*7+h)*1.7)+(i===0?1:0),2,4);
});
/** The same stone blackened by the fire. */
const sooty=paint=>(side,w,h)=>paint(side,w,h).map(row=>row.map(p=>'g'+Math.max(0,p[1]-2)));
const stone=(x,y,z,w,h,d,paint=hewn(),sides={},extra={})=>block(x,y,z,w,h,d,paint,sides,extra);
/** A long piece, cut wherever it meets the next block. */
const along=(x,y,z,w,h,d,paint,sides={})=>cells(x,w).map(([a,A])=>block(a,y,z,A-a,h,d,paint,{...sides,...a>x?{west:null}:{},...A<x+w?{east:null}:{}}));

function surround(){
  const beam=timber('w',{down:false}),parts=[];
  const add=(...list)=>parts.push(...list.flat());
  add(along(-16,0,0,48,2,16,hewn(8)));
  // The opening is 18 pixels wide and closes in steps: [bottom, top, half of its width].
  const steps=[[2,15,9],[15,18,7],[18,20,4]];
  for(const side of [-1,1]){
    const at=(from,to)=>side<0?[8-to,to-from]:[8+from,to-from];
    const inside=side<0?'east':'west';
    // The pier stands on a stone foot.
    const [px,pw]=at(12,22),[fx,fw]=at(12,23);
    add(stone(fx,2,0,fw,3,14,hewn(6),{[inside]:null,down:null}));
    add(masonry(px,5,0,pw,21,13,bricks,{[inside]:null,up:null,down:null}));
    for(const [i,[low,high,half]] of steps.entries()){
      const ring=steps[i+1]?3:4,[sx,sw]=at(half,half+ring);
      const paint=i?hewn():hewn(99,5);
      add(stone(sx,low,2,sw,high-low,12,paint,{[inside]:sooty(paint),north:null,down:i?sooty(paint):null}));
      if(half+ring<12){
        const [bx,bw]=at(half+ring,12);
        add(masonry(bx,low,2,bw,high-low,11,bricks,{north:null,east:null,west:null,down:null}));
      }
    }
    // A corbel of the beam under each end of the mantel.
    const [cx,cw]=at(15,19);
    add(block(cx,21,13,cw,5,1,dark),block(cx,23,14,cw,3,1,wood));
  }
  const under={down:sooty(hewn())};
  add(stone(3,20,2,3,3,12,hewn(),under),stone(10,20,2,3,3,12,hewn(),under),stone(6,19,2,4,5,13,hewn(),under));
  add(masonry(-4,20,2,7,3,11,bricks,{north:null,west:null,east:null,down:null}),masonry(13,20,2,7,3,11,bricks,{north:null,west:null,east:null,down:null}));
  add(masonry(-4,23,2,24,3,11,bricks,{north:null,west:null,east:null,down:null,up:null}));
  // The back is brick towards the room behind and dark towards the fire.
  add(masonry(-4,2,0,24,24,2,bricks,{south:lining,west:null,east:null,up:null,down:null}));
  add(along(-15,26,0,46,2,15,dark),along(-16,28,0,48,4,16,beam));
  return parts;
}

/** Three logs of a campfire piled up on their coals. */
function logs(y,lit){
  const cold=game('campfire_log'),hot=lit?game('campfire_log_lit'):cold;
  const face=(texture,uv,rotation)=>({texture,uv,...rotation?{rotation}:{}}),end=face(cold,[0,4,4,8]);
  // The bed of coals shows in front of the logs.
  const out=[{from:[0,y,6],to:[16,y+1,14],faces:{up:face(hot,[0,16,16,8]),south:face(hot,[0,9,16,10]),
    east:face(cold,[0,15,8,16]),west:face(cold,[0,15,8,16])}}];
  const log=(from,to,ends,rotation)=>out.push({from,to,...rotation?{rotation}:{},faces:{
    east:end,west:end,north:face(cold,ends),south:face(hot,ends),up:face(cold,ends,180),down:face(hot,ends)}});
  log([0,y+1,3],[16,y+5,7],[0,0,16,4]);
  log([1,y+1,8],[15,y+5,12],[1,0,15,4]);
  log([2,y+5,5],[14,y+9,9],[2,0,14,4],{axis:'y',angle:-22.5,origin:[8,y+5,7]});
  if(lit){
    const fire=face(game('campfire_fire'),[0,0,16,16]);
    for(const angle of [-45,45])out.push({from:[0,y+1,8],to:[16,y+17,8],
      rotation:{axis:'y',angle,origin:[8,y+1,8]},shade:false,light_emission:15,faces:{north:fire,south:fire}});
  }
  return out;
}

/** Four walls around a shaft of six pixels. */
function shaft(y,h,width,make){
  const edge=8-width/2,wall=(width-6)/2;
  return [
    make(edge,y,edge,width,h,wall,'south'),make(edge,y,11,width,h,wall,'north'),
    make(edge,y,5,wall,h,6,'east',{north:null,south:null}),make(11,y,5,wall,h,6,'west',{north:null,south:null}),
  ].flat();
}
const stack=(y,h)=>shaft(y,h,12,(x,y,z,w,h,d,inner,sides)=>masonry(x,y,z,w,h,d,bricks,{...sides,[inner]:lining}));
/** The clay pot is narrower than the bricks, so another chimney on top hides it. */
const pot=y=>shaft(y,3,10,(x,y,z,w,h,d,inner,sides)=>masonry(x,y,z,w,h,d,clay,{...sides,[inner]:lining,down:null}));

export function hearths(emit,skin){
  const down=parts=>parts.map(e=>({...e,from:[e.from[0],e.from[1]-16,e.from[2]],to:[e.to[0],e.to[1]-16,e.to[2]],
    ...e.rotation?{rotation:{...e.rotation,origin:[e.rotation.origin[0],e.rotation.origin[1]-16,e.rotation.origin[2]]}}:{}}));
  const models={};
  for(const lit of [true,false]){
    const state=lit?'':'_unlit',fireplace=[...surround(),...logs(2,lit)];
    models['brick_fireplace'+state]=fireplace;
    models['brick_hearth'+state]=down([...fireplace,
      ...shaft(32,2,14,(x,y,z,w,h,d,inner,sides)=>[stone(x,y,z,w,h,d,hewn(7),{...sides,[inner]:null,down:null})]),
      // The bricks go on into the chimney above.
      ...stack(34,11),...pot(45)]);
  }
  models.brick_chimney=[...stack(-3,16),...pot(13)];
  publish('hearth',models,emit,skin,bricks);
}
