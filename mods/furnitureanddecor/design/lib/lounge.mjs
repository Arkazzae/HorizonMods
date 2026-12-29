// The winter collection's three-seat frame, armchair, rocker and cushions.
// The frames wear the planks of the game. Timber longer than a block is split to keep its grain.
import {block,drawing,dyed,flat,fringed,grid,hash,over,publish,soft,tufted,white,wool} from './paint.mjs';
const dark='dark_oak_planks', wood='spruce_planks', post='stripped_spruce_log';
const pair=(a,b,f)=>[a,b].flatMap(f);
function box(x,y,z,w,h,d,material){
  const out=[];
  for(let i=0;i<w;i+=16)for(let j=0;j<h;j+=16){
    const from=[x+i,y+j,z],to=[x+Math.min(i+16,w),y+Math.min(j+16,h),z+d];
    const faces={};
    for(const side of ['up','down','north','south','east','west']){
      if((side==='west'&&i)||(side==='east'&&i+16<w)||(side==='down'&&j)||(side==='up'&&j+16<h))continue;
      const span=(axis,flip)=>{
        const size=to[axis]-from[axis], start=flip?16-to[axis]:from[axis];
        const offset=Math.min(16-size,(start%16+16)%16);
        return [offset,offset+size];
      };
      const [u,U]=span(side==='east'||side==='west'?2:0,side==='north'||side==='east');
      const [v,V]=span(side==='up'||side==='down'?2:1,side!=='up');
      faces[side]={texture:'minecraft:block/'+material,uv:[u,v,U,V]};
    }
    out.push({from,to,faces});
  }
  return out;
}

const red=paint=>dyed(wool.red,paint);
const seat=seed=>red(soft({seed,back:2}));
/** A brass stud or foot: bright on top, dull underneath. */
const brass=(side,w,h)=>grid(w,h,(x,y)=>'b'+(side==='down'?0:side==='up'?(x+y?2:3):x===0&&y===0?2:x===w-1&&y===h-1?0:1));
const stud=(x,y,z)=>block(x,y,z,1,1,1,flat('b1'),{up:flat('b2'),down:flat('b0')});

// Patterns are one tone on the cloth: 7 on white wool, 8 on wool of another colour.
const flake=n=>drawing('c',...[['7.77.7','.7777.','77..77','77..77','.7777.','7.77.7'],['8.8.8','.888.','88.88','.888.','8.8.8']][n]);
const pillow=(x,y,z,w,h,d,colour,paint,picture)=>block(x,y,z,w,h,d,dyed(wool[colour],paint),
  {south:dyed(wool[colour],over(paint,picture))});
const ticking=drawing('c','8..8..8','8..8..8','8..8..8','8..8..8','8..8..8','8..8..8','8..8..8');
// A white blanket with red stripes and a fringe.
const blanket=red((side,w,h)=>grid(w,h,(x,y)=>{
  const row=side==='up'?y:y+11;
  return [2,4].includes(row%8)?'c3':row%8===3?'c5':x===0||x===w-1?'k1':'k'+(hash(x>>1,y,3)<.25?2:3);
}));

function upholstered(sofa){
  const l=sofa?-15:-1,w=sofa?46:18;
  return [
    ...box(l+.04,4,1.02,w-.08,3,14.96,dark),...box(l+1,5,15.98,w-2,1,1.02,wood),
    ...box(l+1.02,7,.04,w-2.04,12.94,2.96,post),...box(l,19,.02,w,2,3.94,wood),
    ...pair(l,l+w-3,x=>[
      ...box(x+.02,0,1,2.96,20,2.98,post),...box(x,0,13,3,13,3,post),
      ...box(x,7,5,3,3,8,wood),...box(x,13,3,3,2,14,wood),
      ...box(x,15,3,3,1,12,dark),stud(x+1,11,16),
    ]),
    ...(sofa?[[-12,13],[1,13],[14,14]]:[[2,12]]).flatMap(([x,width],i)=>[
      block(x,7,4,width,4,12,seat(i+2),{north:null}),block(x,11,3,width,8,3,red(tufted),{down:null}),
    ]),
    ...(sofa?[
      pillow(-11,11,6,7,7,3,'fir',soft({seed:3}),flake(1)),
      pillow(19,11,6,7,7,3,'cream',soft({seed:5}),ticking),
      block(4,11,6,8,1,11,blanket,{north:null}),block(4,4,17,8,8,1,fringed(blanket),{up:blanket}),
    ]:[
      ...box(3,21,0,10,2,3,dark),pillow(4,11,6,8,7,2,'red',white,flake(0)),
      ...pair(0,15,x=>block(x,19,0,1,3,4,brass)),
    ]),
  ];
}

function rocker(){
  // Two rows of a zigzag between plain hems.
  const zigzag=drawing('c','88888888','........','8...8...','.8.8.8.8','..8...8.','........','88888888','........');
  return [
    ...pair(1,12,x=>[
      ...box(x,0,3,3,2,10,dark),...box(x,1,-1,3,2,4,wood),...box(x+.02,1,13,2.96,2,4,wood),
      ...box(x+.02,2,3.02,2.96,22,2.98,post),...box(x,2,12,3,11,2.98,post),
      ...box(x,13,4,3,2,12,wood),stud(x+1,11,15),
    ]),
    ...box(2,6,3,12,2,12,dark),block(3,8,5,10,2,10,seat(6)),
    ...[4,7,10].flatMap(x=>box(x,8,3,2,15,2,wood)),...box(1,23,2.02,14,3,3.96,dark),
    ...box(4,25,2,8,2,4,wood),pillow(4,14,5,8,8,1,'fir',soft({seed:9}),zigzag),
  ];
}

function cushion(colour){
  const wear=paint=>dyed(wool[colour],paint);
  const star=drawing('c','88888888888.','............','............','...8.88.8...','....8888....','...88..88...',
    '...88..88...','....8888....','...8.88.8...','............','............','.88888888888');
  return [
    block(2,0,2,12,1,12,wear(flat('c1')),{up:null}),
    block(1,1,1,14,2,14,wear(soft({seed:7})),{up:wear(flat('c3')),down:wear(flat('c0'))}),
    block(2,3,2,12,2,12,wear(soft({seed:8})),{down:null,up:wear(over(soft({seed:8}),star))}),
    ...pair(0,14,x=>pair(0,14,z=>block(x,0,z,2,2,2,brass))),
  ];
}

export function lounge(emit,skin){
  publish('lounge',{
    spruce_armchair:upholstered(false),spruce_sofa:upholstered(true),rocking_chair:rocker(),
    ...Object.fromEntries(['red','green','navy','cream'].map(colour=>
      [colour+'_floor_cushion',cushion(colour==='green'?'fir':colour)])),
  },emit,skin);
}
