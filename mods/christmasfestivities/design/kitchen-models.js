import * as T from 'three';
import {box,bake,group,maps} from './geometry.js';
import {part} from './food/models.js';
import {blocks} from './blocks.mjs';

import {heat,flour} from './kitchen-fx.js';
function block(g,x,y,z,w,h,d,m){
  const uv=typeof m==='string'&&m.startsWith('block_')?
    [[d,h],[d,h],[w,d],[w,d],[w,h],[w,h]].map(([u,v])=>[0,0,u,v]):null;
  return box(g,[x,y,z],[w,h,d],m,uv);
}
const phase=(t,a,b)=>T.MathUtils.smoothstep(t,a,b);
const wave=(t,a,b)=>Math.sin(Math.PI*phase(t,a,b));

function serving(g,names,x,y,z,scale,flat=false){
  const dish=new T.Group();
  const model=group(dish);
  for(const name of names)part(model,name);
  if(flat)model.rotation.x=-Math.PI/2;
  const bounds=new T.Box3().setFromObject(model,true);
  // Center the item on its own base, including cookies laid on the tray.
  const center=bounds.getCenter(new T.Vector3());
  model.position.set(-center.x,-bounds.min.y,-center.z);
  g.add(dish);
  dish.position.set(x,y,z);
  dish.scale.setScalar(scale);
  return dish;
}

// Read the actual Minecraft cuboids, including face-specific material keys.
function place(g,id,x=0,y=0,z=0){
  const node=group(g,x,y,z);
  for(const {from,to,faces} of blocks[id].elements){
    const size=from.map((a,i)=>to[i]-a);
    const pos=from.map((a,i)=>a+size[i]/2-(i===1?0:8));
    const ordered=['east','west','up','down','south','north'].map(dir=>faces[dir]);
    const mesh=box(node,pos,size,'block_'+ordered[0].texture.slice(1),ordered.map(f=>f.uv));
    mesh.material=ordered.every(f=>f.texture===ordered[0].texture)?
      materials.get(ordered[0].texture):ordered.map(({texture})=>materials.get(texture));
  }
  return node;
}
const materials=new Map();
function prepareMaterials(){
  for(const [id,map] of Object.entries(maps)){
    if(!id.startsWith('block_'))continue;
    const Kind=id==='block_coals'?T.MeshBasicMaterial:T.MeshLambertMaterial;
    materials.set('#'+id.slice(6),new Kind({map,alphaTest:.5}));
  }
}
function table(g){
  place(g,'table');
  const knife=group(g);
  block(knife,0,1.3,0,.7,2.4,6,'gear_tin');
  block(knife,0,.4,0,.8,.7,6,0xe6e5d6);
  block(knife,0,1.9,-4.5,1.2,1.2,4,'block_spruce');
  block(knife,0,1.9,-3,1.3,1.3,.8,'block_copper');
  const dust=flour(g);
  const portions=[[-4,2],[0,-2],[4,2]].map(([x,z],i)=>{
    const filling=group(g);
    block(filling,0,0,0,2,1.8,i===1?3.5:2.6,'gear_dough');
    block(filling,0,1,0,1.9,.6,2,'gear_butter');
    const dough=block(g,x,16.3,z,3.8,.55,4,'gear_dough');
    const piece=serving(g,['pierog'],x,16,z,.53);
    return {filling,dough,piece,x,z};
  });
  return t=>{
    const lift=phase(t,0,.1)-phase(t,.52,.65);
    const rest=1-lift;
    const chops=wave(t,.1,.16)+wave(t,.2,.3)+wave(t,.34,.44);
    knife.position.set(3.5*rest+lift*(-2+4*phase(t,.16,.44)),16.7+lift*(.5+3.7*chops),-3.5*rest);
    knife.rotation.set(-.2*lift,-.72*rest,Math.PI/2*rest);
    dust(t);
    portions.forEach(({filling,dough,piece,x,z},i)=>{
      const slice=.16+i*.14;
      const slide=phase(t,slice,slice+.16),fold=phase(t,.59+i*.09,.79+i*.09);
      filling.position.set((i*2-2)*(1-slide)+x*slide,17.6+wave(t,slice,slice+.16)*3,z*slide);
      filling.scale.setScalar(1-.38*slide);
      filling.visible=dough.visible=fold<.68;
      dough.scale.z=1-.5*fold;
      dough.scale.y=1+2*fold;
      piece.visible=fold>=.68;
      piece.position.y=16+wave(fold,.68,1);
    });
  };
}

function oven(g){
  place(g,'oven');
  const tray=group(g,0,7.3,11);
  block(tray,0,0,0,9,.6,9,'block_iron');
  block(tray,0,.4,4.5,9,1,1,'block_iron');
  block(tray,0,.45,5.25,4,1,.5,'block_copper');
  const foods={
    gingerbread_cookie:serving(tray,['cookie_0','cookie_smile'],0,.3,0,.68,true),
    bread:serving(tray,['loaf_0'],0,.3,0,.49),
    honeyberry_bun:serving(tray,['bun_0'],0,.3,0,.49),
  };
  const raw=new T.Color(0xffe1a0),gold=new T.Color(0xe29239);
  for(const dish of Object.values(foods)){
    dish.userData.scale=dish.scale.x;
    dish.traverse(mesh=>{
      if(!mesh.isMesh)return;
      mesh.userData.baked=mesh.material;
      mesh.userData.dough=new T.MeshLambertMaterial({map:maps.gear_dough});
    });
  }
  return (t,id)=>{
    const inside=phase(t,0,.19)-phase(t,.74,.98);
    const rise=phase(t,.19,.59);
    tray.position.z=11-8*inside;
    for(const [key,dish] of Object.entries(foods)){
      dish.visible=id===key;
      if(!dish.visible)continue;
      dish.scale.y=dish.userData.scale*(.34+.66*rise+.08*wave(t,.5,.75));
      dish.traverse(mesh=>{
        if(!mesh.isMesh)return;
        const {baked,dough}=mesh.userData;
        dough.color.copy(raw).lerp(gold,phase(t,.39,.69));
        mesh.material=t<.69?dough:baked;
      });
    }
  };
}

function stove(g){
  place(g,'stove');
  const liquid=block(g,0,16.5,0,10,1,10,'gear_beetroot');
  liquid.material=liquid.material.clone();
  const liquids={borscht:'gear_beetroot',hot_cocoa:'gear_cocoa',dried_fruit_compote:'gear_compote'};
  const spoon=group(g,0,17,0);
  block(spoon,0,3,0,1,10,1,'block_spruce');
  block(spoon,0,7,0,1.1,1,1.1,'block_board');
  const dishes={
    borscht:serving(g,['bowl_borscht','bowl_borscht_top'],-11,0,10,.67),
    hot_cocoa:serving(g,['mug_body','mug_cocoa'],-11,0,10,.8),
    dried_fruit_compote:serving(g,['mug_compote','mug_compote_top'],-11,0,10,.8),
  };
  return (t,id)=>{
    liquid.material.map=maps[liquids[id]];
    for(const [key,dish] of Object.entries(dishes)){
      dish.visible=t>.78&&id===key;
      dish.position.y=4*(1-phase(t,.78,1));
    }
    const angle=t*Math.PI*4;
    spoon.position.set(3*Math.cos(angle),17+wave(t,.8,1)*2,3*Math.sin(angle));
    spoon.rotation.z=-.42*Math.cos(angle);
    spoon.rotation.x=.42*Math.sin(angle);
  };
}

function palm(g){
  const beach=group(g);
  for(let i=-12;i<=12;i++)for(let j=-12;j<=12;j++){
    const edge=-2-Math.round(Math.cos(i*.8));
    if(j<edge)continue;
    const level=Math.max(0,Math.min(3,Math.floor((Math.abs(i)+Math.sin(j*.7)*1.5-3)/2)));
    block(beach,i*16,level*16-8,j*16,16,16,16,'block_sand');
    if(level>1)block(beach,i*16,(level-1)*16-8,j*16,16,16,16,'block_sand');
  }
  block(beach,0,-12,0,1200,20,1200,0x327abe);
  for(let i=0;i<32;i++){
    block(beach,Math.sin(i*3)*172,-1.95,-80-i*5,12+i%5*5,.08,2,0x5099d6);
  }
  for(const [x,y,z] of [[-176,87,-103],[40,91,-165],[12,105,-184]]){
    box(beach,[x,y,z],[78,6,32],0xf5f9ff,null,true);
  }
  for(const x of [-43,-40,-37,38,44,47]){
    const h=7+(x*x%5)*3;
    block(beach,x,h/2,-13,2,h,2,0x709b37);
    block(beach,x,h*.45,-13,2.4,1,2.4,0xaac55a);
  }
  bake(beach);
  // Bend at block boundaries. The root and crown overlap the end grain.
  for(const [i,x] of [-7,-7,-5,-2,2,6].entries())place(g,'trunk',x,16*i,0);
  const crown=group(g,6,96,0);
  block(crown,0,-1,0,15,9,15,'block_frond');
  for(let i=0;i<8;i++){
    const arm=group(crown,0,i%2?.15:0,0);
    arm.rotation.y=i*Math.PI/4;
    const high=i%2;
    if(high){
      const sprout=group(crown,0,1,0);
      sprout.rotation.y=arm.rotation.y+.37;
      place(sprout,'leaf_base',0,-2,7);
      place(sprout,'leaf_base',0,6,23);
    }
    place(arm,'leaf_base',0,-6,11);
    if(high)place(arm,'leaf_base',0,2,27);
    place(arm,'leaf_middle',0,high?6:-2,high?43:27);
    place(arm,'leaf_end',0,high?1:-7,high?59:43);
    if(!high)place(arm,'leaf_end',0,-17,59);
  }
  const fruit=[];
  for(let i=0;i<4;i++){
    const branch=group(crown);
    branch.rotation.y=i*Math.PI/2+.15;
    block(branch,0,-4,9,2,2,8,'block_rib');
    fruit.push(place(branch,'cluster',0,-21,12));
  }
  const picked=serving(g,['dates_0'],8,0,16,1.3);
  return t=>{
    const f=fruit[0];
    f.visible=t<.18;
    f.rotation.z=.18*wave(t,0,.18);
    picked.visible=t>=.18;
    picked.position.y=76-76*phase(t,.18,.72)+4*wave(t,.72,.96);
    picked.position.z=12+8*phase(t,.18,.72);
    picked.rotation.y=phase(t,.18,.72)*Math.PI*2;
  };
}

export function workstation(scene,id){
  const root=group(scene);
  if(!materials.size)prepareMaterials();
  if(id!=='palm'){
    const shadow=new T.Mesh(new T.PlaneGeometry(18,18),new T.MeshBasicMaterial({color:0x160d10,transparent:true,opacity:.43}));
    shadow.rotation.x=-Math.PI/2;
    shadow.position.set(.5,.04,.5);
    root.add(shadow);
  }
  const move={table,oven,stove,palm}[id](root);
  const [height,distance,yaw,pitch]={
    table:[9,51,.55,.44],oven:[7,51,.49,.35],
    stove:[10,54,.56,.45],palm:[56,242,.41,.17],
  }[id];
  const fx=id==='oven'||id==='stove'?heat(root,id==='oven'):null;
  return {root,move,fx,height,distance,yaw,pitch};
}
