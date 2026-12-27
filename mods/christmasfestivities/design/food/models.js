import * as T from 'three';
import {group,box,bake} from '../geometry.js';
import {broths} from './vanilla-models.mjs';
import {shapes} from './shapes.mjs';
import {clamp,ease} from '../../../betterperspective/design/motion.mjs';
import {mix} from '../snacks.mjs';
import {rad,syrup,pickup} from '../meals.mjs';

export function part(parent,name,pivot=[0,0,0],tint){
  const node=group(parent,...pivot);
  for(const [x,y,z,X,Y,Z,mat] of shapes[name]){
    const size=[X-x,Y-y,Z-z];
    const center=[(x+X)/2,(y+Y)/2,(z+Z)/2].map((v,i)=>v-pivot[i]);
    const uv=[[2,1],[2,1],[0,2],[0,2],[0,1],[0,1]].map(([a,b],i)=>{
      const w=Math.min(size[a],16),h=Math.min(size[b],16);
      const u=clamp(([x,y,z][a]*3+[x,y,z][b])%16,0,16-w);
      const v=Math.min(16-h,i===2?0:i===3?12:4);
      return [u,v,u+w,v+h];
    });
    box(node,center,size,tint??'gear_'+mat,tint?null:uv);
  }
  bake(node);
  return node;
}
const middle=[8,8,8];
function snack(g,key){
  const stages=[0,1,2].map(n=>part(g,key+'_'+n));
  if(key==='fish')stages.push(part(g,'fish_3'));
  const shimmer=[];
  if(key==='mc_enchanted_golden_apple'||key==='mc_glow_berries'){
    for(const stage of stages)for(const mesh of stage.children){
      mesh.material=mesh.material.clone();
      mesh.material.emissive.setHex(key==='mc_glow_berries'?0xff8c10:0x9a36ec);
      shimmer.push(mesh.material);
    }
  }
  const faces=key==='cookie'&&['smile','fright'].map(id=>part(g,'cookie_'+id));
  const foot=key==='leg'&&part(g,'leg_foot',[8,10,8]);
  const jam=key==='bun'&&[[8.2,3,12.4],[5.4,2.6,11]].map(pos=>{
    const drip=group(g,...pos);
    return [drip,box(drip,[0,0,0],[.9,1,.9],0xae2648),box(drip,[0,0,0],[1.35,1.2,1.35],0xbd2656)];
  });
  return ({time,lift,charge},{bitten,fright,turn})=>{
    stages.forEach((s,i)=>s.visible=i===bitten);
    shimmer.forEach((mat,i)=>mat.emissiveIntensity=.1+.09*Math.sin(time*6+i*.8));
    if(faces)faces.forEach((s,i)=>s.visible=!bitten&&i===Number(fright));
    if(foot){
      const f=time*.31%1;
      foot.visible=!bitten;
      foot.rotation.z=rad*Math.max(lift,ease(f,.80,.84)*(1-ease(f,.94,1)))*(18*Math.sin(time*(19+15*lift))-6);
    }
    if(jam)jam.forEach(([drip,thread,end],i)=>{
      const start=i?.45:.18,len=(i?2.2:3.6)*ease(charge,start,start+.5);
      drip.visible=bitten>0&&bitten<3&&len>.1;
      drip.rotation.x=-turn[0]*rad;
      thread.scale.y=len+.8;
      thread.position.y=.4-len/2;
      end.position.y=-len;
    });
  };
}

function brew(g,key,bowl){
  part(g,key);
  const surface=group(g,8,bowl?5.8:9,8);
  const top=part(surface,key==='mug_body'?'mug_cocoa':key+'_top');
  top.position.set(-8,-surface.position.y,-8);
  const bucket=key==='mc_milk_bucket';
  const garnish=broths[key.slice(3)]?.[1];
  const bits=bucket?[]:bowl?
    [[-2.4,1.2,0xffecc8],[1,2.6,0xffecc8],[-1.2,-2.2,0xffecc8],[2.4,-.4,0xffefd7],[.2,.3,0x679136],[-3.2,-.7,0x679136]]:
    [[-1.5,-1.1,0x6a3044],[1.3,.9,0xffb43c],[-.7,1.7,0xf6dfae]];
  const pieces=bits.map(([x,z,col],i)=>{
    const colour=garnish?garnish[i]:key==='mug_body'?0xfff8ec:key==='mug_tea'?0xfdee70:key==='bowl_soup'?[0xf5c299,0xf77a23,0xffca90,0x8cbe45,0x638d3c,0x657934][i]:col;
    return box(surface,[x,.16,z],i>=4||key==='mug_tea'?[.45,.4,.45]:[1.2,.8,1],colour);
  });
  return ({charge,time},{turn})=>{
    const used=bucket||bowl?ease(charge,.12,.96):.92*charge;
    surface.position.y=bucket?10-7*used:bowl?5.8-2.7*used:9-5*used;
    surface.visible=used<.96;
    if(bucket)surface.scale.x=surface.scale.z=surface.position.y<6.2?.78:.99;
    surface.rotation.x=-rad*Math.min(turn[0],bucket?5:bowl?9:21);
    pieces.forEach((b,i)=>{
      b.visible=!bowl||used<(i+1)/pieces.length;
      b.position.y=.16+.12*Math.sin(time*8+i*2);
      const phase=time*1.7+i*2.1;
      b.position.x=bits[i][0]+.25*Math.sin(phase);
      b.position.z=bits[i][1]+.2*Math.cos(phase);
      if(key==='mug_tea'){
        const age=(time*.8+i*1.37)%1;
        b.visible=age<.82;
        b.scale.setScalar(.65+1.5*ease(age,0,.82));
      }
    });
  };
}
function bottle(g,key){
  const [color,glint]=({
    cactus_juice:[0x87ce35,0xd3f66f],mc_honey_bottle:[0xffac12,0xffdb55],mc_potion:[0x397aea,0x78edff],
    mc_ominous_bottle:[0x5d1d86,0xda73e8],
  })[key]??[0xda902c,0xe8a02c];
  const frame=part(g,'syrup_glass');
  if(key==='mc_ominous_bottle'||key==='mc_honey_bottle'){
    const tint=key==='mc_ominous_bottle'?0x58496f:0xffe6a3;
    for(const m of frame.children){
      m.material=m.material.clone();
      m.material.color.setHex(tint);
    }
  }
  const panes=part(g,'syrup_panes');
  for(const m of panes.children){
    m.material=m.material.clone();
    Object.assign(m.material,{transparent:true,opacity:.22,depthWrite:false,alphaTest:0});
  }
  const cap=part(g,'syrup_cork');
  const liquid=Array.from({length:6},(_,i)=>box(g,[8,1,5.5+i],[6,1,1],color));
  const neck=box(g,[8,7,8],[2,1,2],glint);
  return ({charge},{cork,turn})=>{
    cap.position.set(...cork);
    const amount=1-.97*ease(charge,.08,1);
    syrup(amount,turn[0]).forEach((h,i)=>{
      liquid[i].visible=h>.02;
      liquid[i].scale.y=h;
      liquid[i].position.y=1+h/2;
    });
    const h=ease(turn[0],48,84)*Math.min(1,amount*9)*3.4;
    neck.visible=h>.05;neck.position.y=7+h/2;neck.scale.y=h;
  };
}

function dish(g,key){
  part(g,key==='carp'?'platter':'plate');
  const serving=key==='pancake'?part(g,'pancake_piece',middle):
    key==='carp'?box(g,[0,0,0],[3,2,2.8],0xffcc89):null;
  const portions=key==='pierog'?[[8,7.2,8.6,64],[5,4.5,10,24],[11,4.5,10,-32],[8.6,4.5,4.9,172]].map(([x,y,z,a])=>{
    const piece=part(g,key,middle);
    piece.scale.setScalar(.86);piece.rotation.y=a*rad;
    return {piece,from:[x,y,z]};
  }):[];
  const steps=key==='carp'?4:key==='pancake'?3:0;
  const course=Array.from({length:steps},(_,n)=>part(g,key+'_'+n));
  const butter=key==='pancake'&&part(g,'butter',[8,8.7,8]);
  const pool=butter&&part(g,'puddle');
  const drops=butter&&Array.from({length:14},()=>box(g,[0,0,0],[1,1.7,1],0xe69725));
  return (p,m,destination)=>{
    const {at,n,t,full,stuck,hand}=pickup(key,p.charge,p.lift,destination.toArray());
    m.other=p.lift>.02?hand:null;
    if(serving){
      serving.visible=full;
      serving.position.set(...at);
    }
    course.forEach((mesh,i)=>mesh.visible=i===stuck);
    const carry=(piece,from,i,by)=>{
      piece.visible=n<i||(n===i&&t<.67);
      piece.position.set(...mix(from,at.map((v,j)=>v+by[j]),i===n?ease(t,.2,.28):0));
    };
    portions.forEach(({piece,from},i)=>carry(piece,from,Math.min(2,i),i===3?[.4,1.7,-1.4]:[0,0,0]));
    if(butter){
      carry(butter,[8.6,9.7,7.4],2,[0,2.6,0]);
      pool.visible=stuck>0;
      const start=[[7.9,8.5,9.3],[9,8.5,8.9],[9.4,2.6,8.6]][n];
      const end=[at[0],at[1]+(n===2?-2.4:2.2),at[2]-1];
      const len=Math.hypot(...start.map((v,i)=>end[i]-v));
      drops.forEach((b,i)=>{
        const t=(i+.5)/drops.length;
        b.visible=full&&len>.6&&len<8.5;
        b.position.set(...mix(start,end,t));b.position.y-=.36*len*t*(1-t);
        b.scale.setScalar(.85*(1-len/8.5)*(.55+.9*Math.abs(t-.5)));
      });
    }
  };
}
function handful(g,key){
  const berry=key==='berry'||key==='seed';
  const pieces=[[-1.7,1.4],[1.6,1.7],[-1.5,-1.7],[1.8,-1.5],[0,.1]].map(([x,z],i)=>{
    const mesh=part(g,key,middle,berry?null:[0xff5064,0x5cc862,0xffc844,0xff8a3a,0xff5064][i]);
    mesh.position.set(8+x,(i===4?berry?2.64:5.64:berry?1.2:1.8),8+z);
    mesh.scale.setScalar(.6);mesh.rotation.y=rad*(i*70);
    return mesh;
  });
  const last=pieces[4],start=last.position.clone();
  return ({charge},{toss},destination)=>{
    last.position.copy(start).lerp(destination,toss);
    last.position.y+=.92*toss*(1-toss)*32;
    last.visible=charge<.84;
    last.rotation.set(toss*520*rad,40*rad,toss*90*rad);
    const h=berry?1:1+.28*Math.abs(1-2*toss)*Number(toss>0);
    last.scale.set(.6/Math.sqrt(h),.6*h,.6/Math.sqrt(h));
  };
}
function candy(g,key){
  const drop=part(g,key,middle);
  const ends=[-1,1].map(side=>part(g,key+'_wrap',middle));
  const home=new T.Vector3(...middle);
  return ({charge:t,time},m,lips)=>{
    const unwrap=ease(t,.06,.37),lift=ease(t,.32,.78);
    const refill=key==='everlasting_candy'?ease(t,.81,1):0;
    for(const [i,end] of ends.entries()){
      const sign=i?1:-1;
      end.rotation.set(sign*unwrap*3.1,i?0:Math.PI,0,'YXZ');
      end.position.set(8+sign*unwrap*6,8-unwrap*3,8);
      end.scale.setScalar(1-ease(t,.28,.46)+refill);
      end.visible=t<.46||refill>0;
      if(refill){end.position.copy(home);end.rotation.x=0;}
    }
    drop.visible=t<.78||refill>0;
    drop.position.copy(home);
    if(!refill){
      drop.position.lerp(lips,lift);
      drop.position.y+=Math.sin(Math.PI*lift)*3;
    }
    drop.rotation.z=refill?time*3:-lift*4;
    drop.scale.setScalar(refill||1-.62*lift);
  };
}
export function cakeProgress(charge){
  const progress=clamp(charge)*7;
  const n=Math.min(6,Math.floor(progress)),t=progress-n;
  return {n,t,eaten:n+Number(t>=.7)};
}
function cake(g){
  box(g,[8,-1,8],[16,2,16],'block_board');
  box(g,[8,-9,8],[15,14,15],'block_frame');
  const slices=Array.from({length:7},(_,i)=>part(g,'cake_slice_'+i,[2+i*2,4,8]));
  return ({charge},m,lips,enhanced)=>{
    const {n,t,eaten}=cakeProgress(charge);
    const start=[14-2*n,4,8],home=[19,-1,18];
    const up=ease(t,.22,.64);
    const target=mix(start,lips.toArray(),up);
    target[1]+=Math.sin(up*Math.PI)*4;
    const hand=target.map((v,i)=>v+[2.4,.4,4*(1-up)][i]);
    m.hand=enhanced?mix(mix(home,hand,ease(t,0,.2)),home,ease(t,.71,1)):null;
    slices.forEach((slice,i)=>{
      const held=enhanced&&i===6-n;
      slice.visible=i<7-eaten;
      slice.position.set(...(held?target:[2+2*i,4,8]));
      slice.scale.setScalar(held?1-.78*up:1);
      slice.rotation.z=held?-.4*up:0;
    });
  };
}
export function foodModel({part:key,style}){
  const root=new T.Group(),g=group(root);
  const move=style==='candy'?candy(g,key):style==='cake'?cake(g):style==='snack'?snack(g,key):
    ['mug','bucket','bowl'].includes(style)?brew(g,key,style==='bowl'):
    style==='bottle'?bottle(g,key):style==='toss'?handful(g,key):dish(g,key);
  const hot=style==='mug'||style==='bowl'||style==='plate'||key==='fish'||key.startsWith('mc_cooked_')||key==='mc_baked_potato';
  if(!hot)return {root,g,move,key};
  const vapor=group(g,8,style==='bowl'?6.4:key==='pierog'?8:10,8);
  const puffs=Array.from({length:12},()=>{
    const cube=box(vapor,[0,0,0],[1,1,1],0xfff3db,null,true);
    cube.material=cube.material.clone();
    Object.assign(cube.material,{transparent:true,opacity:.6,depthWrite:false});
    return cube;
  });
  return {root,g,key,move(p,m,dest){
    move(p,m,dest);
    vapor.visible=p.charge<(style==='plate'?.2:.86);
    vapor.rotation.x=-m.turn[0]*rad;
    puffs.forEach((b,i)=>{
      const w=i%3,age=(p.time*.42+(5*w+3*Math.floor(i/3))/12*3)%1;
      const curl=.9*Math.sin(age*7+w*2+p.time*.6)*Math.sqrt(age);
      b.position.set(-1.8+w*1.8+curl,7*age,.8*(w-1));
      b.scale.setScalar(.62*Math.min(1,age*9)*(1-age));
      b.material.opacity=.7*(1-age);
    });
  }};
}
