import * as T from 'three';
import {group,box,bake} from '../geometry.js';
import {shapes} from './shapes.mjs';
import {clamp,ease} from '../../../betterperspective/design/motion.mjs';
import {mix} from '../snacks.mjs';
import {rad,syrup} from '../meals.mjs';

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
  const faces=key==='cookie'&&['smile','fright'].map(id=>part(g,'cookie_'+id));
  const foot=key==='leg'&&part(g,'leg_foot',[8,10,8]);
  const jam=key==='bun'&&[[8.2,3,12.4],[5.4,2.6,11]].map(pos=>{
    const drip=group(g,...pos);
    return [drip,box(drip,[0,0,0],[.9,1,.9],0xae2648),box(drip,[0,0,0],[1.35,1.2,1.35],0xbd2656)];
  });
  return ({time,lift,charge},{bitten,fright,turn})=>{
    stages.forEach((s,i)=>s.visible=i===bitten);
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
  const bits=bowl?
    [[-2.4,1.2,0xffecc8],[1,2.6,0xffecc8],[-1.2,-2.2,0xffecc8],[2.4,-.4,0xffefd7],[.2,.3,0x679136],[-3.2,-.7,0x679136]]:
    [[-1.5,-1.1,0x6a3044],[1.3,.9,0xffb43c],[-.7,1.7,0xf6dfae]];
  const pieces=bits.map(([x,z,col],i)=>{
    const colour=key==='mug_body'?0xfff8ec:key==='mug_tea'?0xfdee70:key==='bowl_soup'?[0xf5c299,0xf77a23,0xffca90,0x8cbe45,0x638d3c,0x657934][i]:col;
    return box(surface,[x,.16,z],i>=4||key==='mug_tea'?[.45,.4,.45]:[1.2,.8,1],colour);
  });
  return ({charge,time},{turn,tool})=>{
    const used=bowl?(tool.n+ease(tool.t,.12,.34))/3:.92*charge;
    surface.position.y=bowl?5.8-2.7*used:9-5*used;
    surface.visible=used<.96;
    surface.rotation.x=-rad*Math.min(turn[0],bowl?9:21);
    pieces.forEach((b,i)=>{
      b.visible=!bowl||i>=tool.stuck;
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
function bottle(g){
  part(g,'syrup_glass');
  const panes=part(g,'syrup_panes');
  for(const m of panes.children){
    m.material=m.material.clone();
    Object.assign(m.material,{transparent:true,opacity:.22,depthWrite:false,alphaTest:0});
  }
  const cap=part(g,'syrup_cork');
  const liquid=Array.from({length:6},(_,i)=>box(g,[8,1,5.5+i],[6,1,1],0xda902c));
  const neck=box(g,[8,7,8],[2,1,2],0xe8a02c);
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

function dish(g,key,bowl){
  const liquid=bowl&&brew(g,key,true);
  const cutlery=part(g,bowl?'spoon':'fork',bowl?[7.5,8,8]:middle);
  cutlery.scale.setScalar(.8);
  if(!bowl)part(g,key==='carp'?'platter':'plate');
  const serving=bowl?box(g,[0,0,0],[2.3,.7,1.6],key==='bowl_soup'?0xff8a18:0xc42038):
    key==='pancake'?part(g,'forkful',middle):key==='carp'?box(g,[0,0,0],[3,2,2.8],0xffcc89):null;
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
  return (p,m)=>{
    const {at,yaw,tilt,n,t,full,stuck}=m.tool;
    cutlery.visible=!!m.other;
    cutlery.position.set(...at);
    cutlery.rotation.set(0,yaw*rad,tilt*rad,'YXZ');
    if(liquid)liquid(p,m);
    if(serving){
      serving.visible=full&&!!m.other;
      serving.position.set(...at);
      if(bowl)serving.position.y+=.4;
    }
    course.forEach((mesh,i)=>mesh.visible=i===stuck);
    const carry=(piece,from,i,by)=>{
      piece.visible=n<i||(n===i&&t<.64);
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
  const berry=key==='berry';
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
export function foodModel({part:key,style}){
  const root=new T.Group(),g=group(root);
  const move=style==='snack'?snack(g,key):style==='mug'?brew(g,key,false):
    style==='bottle'?bottle(g):style==='toss'?handful(g,key):dish(g,key,style==='bowl');
  const hot=style==='mug'||style==='bowl'||style==='plate'||key==='fish';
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
    vapor.visible=style==='plate'?!m.tool.stuck:p.charge<.86;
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
