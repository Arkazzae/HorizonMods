import {cropStages} from './crops.mjs';
import {sweets} from './food/harvest.mjs';
import * as T from 'three';
import {box,bake,group,maps} from './geometry.js';
import {part} from './food/models.js';
import {blocks,palmLayout,liquids} from './blocks.mjs';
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

// Cutout elements have a distinct front and back and rotate around
// their model pivot. Only the visible side contributes to depth.
function cutout(parent,{from,to,faces,rotation}){
  const [x,y,z]=rotation.origin;
  const pivot=group(parent,x-8,y,z-8);
  pivot.rotation[rotation.axis]=rotation.angle*Math.PI/180;
  const geometry=new T.PlaneGeometry(to[0]-from[0],to[1]-from[1]);
  for(const side of ['south','north']){
    const key=faces[side].texture;
    const mesh=new T.Mesh(geometry,materials.get(key));
    mesh.position.set((from[0]+to[0])/2-x,(from[1]+to[1])/2-y,from[2]-z);
    if(side==='north')mesh.rotation.y=Math.PI;
    pivot.add(mesh);
  }
}

function place(g,id,x=0,y=0,z=0){
  const node=group(g,x,y,z);
  for(const element of blocks[id].elements){
    const {from,to,faces}=element;
    if(from[2]===to[2]){cutout(node,element);continue;}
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
  const unshaded=new Set(Object.values(blocks).flatMap(model=>model.elements
    .filter(e=>e.shade===false).flatMap(e=>Object.values(e.faces).map(f=>f.texture))));
  for(const [id,map] of Object.entries(maps)){
    if(!id.startsWith('block_'))continue;
    const Kind=id==='block_coals'||unshaded.has('#'+id.slice(6))?T.MeshBasicMaterial:T.MeshLambertMaterial;
    materials.set('#'+id.slice(6),new Kind({map,alphaTest:.5}));
  }
}
function table(g){
  place(g,'table');
  const scenes={};
  const add=id=>scenes[id]=group(g);
  const batches={};
  for(const [id,,,,flavor] of sweets){
    if(!flavor)continue;
    const board=add(id);
    batches[id]=[[-3,-3],[3,-3],[-3,3],[3,3]].map(([x,z])=>{
      const sweet=group(board,x,17.35,z);
      part(sweet,id,[8,8,8]).position.set(0,0,0);
      const ends=[0,1].map(n=>{
        const wrap=part(sweet,id+'_wrap',[8,8,8]);
        wrap.position.set(0,0,0);
        wrap.rotation.y=n*Math.PI;
        return wrap;
      });
      sweet.scale.setScalar(.36);
      sweet.rotation.y=.27;
      return {sweet,ends};
    });
  }
  const pierogi=dumplings(add('pierogi'));
  const bread=add('bread_with_dripping');
  const slice=serving(bread,['bread_0'],0,16,0,.92,true);
  const spreader=group(bread);
  block(spreader,0,0,0,1,.6,6,'gear_tin');
  block(spreader,0,0,-5,1.3,1,4,'block_spruce');
  const spread=[];
  slice.traverse(mesh=>{
    if(mesh.isMesh&&[maps.gear_dripping,maps.gear_crackling].includes(mesh.material.map))spread.push(mesh);
  });
  const leg=add('gingerbread_piece');
  const cookie=serving(leg,['cookie_0','cookie_smile'],0,16,0,.86,true);
  const piece=serving(leg,['leg_0','leg_foot'],0,16,0,.8,true);
  const berries=add('honeyberry');
  serving(berries,['plate'],0,16,0,.84);
  for(const [x,z] of [[-2,2],[2,2],[0,-2]])serving(berries,['berry'],x,17.7,z,.95);
  const syrup=block(berries,0,23,0,.7,1,.7,'gear_syrup');
  const drops=[-2,0,2].map(x=>block(berries,x,20.8,x===0?-2:2,2.4,.65,2.4,'gear_syrup'));
  return (t,id)=>{
    for(const [key,scene] of Object.entries(scenes))scene.visible=id===key;
    if(batches[id]){
      batches[id].forEach(({sweet,ends},i)=>{
        const u=phase(t,.06+i*.15,.49+i*.15);
        sweet.position.y=17.35+wave(u,0,1)*2;
        ends.forEach((end,n)=>{
          end.rotation.x=(n?1:-1)*u*Math.PI;
          end.scale.setScalar(.01+.99*u);
        });
      });
      return;
    }
    if(id==='pierogi')return pierogi(t);
    if(id==='bread_with_dripping'){
      const pass=phase(t,.08,.8);
      spreader.position.set(-5+10*pass,19+wave(t,.8,1)*2,-4*phase(t,.8,1));
      spreader.rotation.y=-.25;
      spread.forEach(mesh=>mesh.visible=t>.43);
    }else if(id==='gingerbread_piece'){
      cookie.visible=t<.44;
      cookie.rotation.y=wave(t,.15,.44)*.14;
      piece.visible=!cookie.visible;
      piece.position.y=16+wave(t,.44,.91)*3;
      piece.rotation.y=-.35*phase(t,.44,.91);
    }else{
      const pour=phase(t,.08,.82);
      syrup.visible=t>.08&&t<.82;
      syrup.position.set(-2+4*pour,23,2-4*Math.sin(Math.PI*pour));
      syrup.scale.y=4;
      drops.forEach((p,i)=>p.visible=t>.13+.29*i);
    }
  };
}

function dumplings(g){
  const knife=group(g);
  block(knife,0,1.3,0,.7,2.4,6,'gear_tin');
  block(knife,0,.4,0,.8,.7,6,0xe6e5d6);
  block(knife,0,1.9,-4.5,1.2,1.2,4,'block_spruce');
  block(knife,0,1.9,-3,1.3,1.3,.8,'block_copper');
  const dust=flour(g);
  const portions=[[-4,2],[-2,-4],[5,2]].map(([x,z],i)=>{
    const filling=group(g);
    const depth=i===1?4:2;
    const sides=[[depth,2],[depth,2],[2,depth],[2,depth],[2,2],[2,2]];
    box(filling,[0,0,0],[2,2,depth],'block_pastry',
      sides.map(([w,h])=>[2*i,8,2*i+w,8+h]));
    const dough=block(g,x,16.5,z,4,1,4,'block_pastry');
    const piece=place(g,'table_dumpling',x,16,z);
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
      filling.position.set((i*2-2)*(1-slide)+x*slide,17+slide+wave(t,slice,slice+.16)*3,z*slide);
      filling.scale.setScalar(1-.38*slide);
      filling.visible=dough.visible=fold<.68;
      dough.scale.z=1-.5*fold;
      dough.scale.y=1+fold;
      dough.position.y=16+dough.scale.y/2;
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
    poppy_seed_roll:serving(tray,['roll_0'],0,.3,0,.68,true),
    carp_feast:serving(tray,['carp_0'],0,.3,0,.49),
    baked_fish:serving(tray,['fish_0'],0,.3,0,.38,true),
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
    const fish=id==='baked_fish'||id==='carp_feast';
    for(const [key,dish] of Object.entries(foods)){
      dish.visible=id===key;
      if(!dish.visible)continue;
      dish.scale.y=dish.userData.scale*(fish?1:.34+.66*rise);
      dish.traverse(mesh=>{
        if(!mesh.isMesh)return;
        const {baked,dough}=mesh.userData;
        dough.map=fish?maps.gear_fish_flesh:maps.gear_dough;
        dough.color.copy(raw).lerp(gold,phase(t,.39,.69));
        mesh.material=t<.69?dough:baked;
      });
    }
  };
}

function stove(g){
  const pot=place(g,'stove');
  const hotplate=place(g,'hotplate');
  const pancakes=serving(hotplate,['pancake_0','butter'],0,12,0,.86);
  const liquid=block(pot,0,14.5,0,10,1,10,'gear_beetroot');
  liquid.material=liquid.material.clone();
  const spoon=group(pot,0,15,0);
  block(spoon,0,3,0,1,10,1,'block_spruce');
  block(spoon,0,7,0,1.1,1,1.1,'block_board');
  const sweets=group(g,-11,0,10);
  serving(sweets,['plate'],0,0,0,.65);
  for(const x of [-2.4,0,2.4])serving(sweets,['gummy'],x,1.3,0,.56,true);
  const syrup=serving(g,['syrup_glass','syrup_cork'],-11,0,10,.75);
  block(syrup,0,4,0,6,6,6,'gear_syrup');
  const dishes={
    burbot_soup:serving(g,['bowl_soup','bowl_soup_top'],-11,0,10,.67),
    borscht:serving(g,['bowl_borscht','bowl_borscht_top'],-11,0,10,.67),
    hot_cocoa:serving(g,['mug_body','mug_cocoa'],-11,0,10,.8),
    dried_fruit_compote:serving(g,['mug_compote','mug_compote_top'],-11,0,10,.8),
    sulfur_tea:serving(g,['mug_tea','mug_tea_top'],-11,0,10,.8),
    gummies:sweets,syrup_bottle:syrup,
    syrup_pancakes:serving(g,['plate','pancake_0','butter'],-11,0,10,.66),
  };
  return (t,id)=>{
    pot.visible=id!=='syrup_pancakes';
    hotplate.visible=!pot.visible;
    pancakes.visible=t<=.78;
    pancakes.position.y=12+7*wave(t,.19,.68);
    pancakes.rotation.x=2*Math.PI*phase(t,.19,.68);
    if(pot.visible)liquid.material.map=maps['gear_'+liquids[id]];
    for(const [key,dish] of Object.entries(dishes)){
      dish.visible=t>.78&&id===key;
      dish.position.y=4*(1-phase(t,.78,1));
    }
    const angle=t*Math.PI*4;
    spoon.position.set(3*Math.cos(angle),15+wave(t,.8,1)*2,3*Math.sin(angle));
    spoon.rotation.z=-.42*Math.cos(angle);
    spoon.rotation.x=.42*Math.sin(angle);
  };
}

function garden(g){
  const scenes={};
  for(const id of ['pineapple','sunflower_seeds','cactus_juice']){
    const desert=id==='cactus_juice',flower=id==='sunflower_seeds';
    const node=group(g);
    const field=group(node);
    const scale=flower?1:1.75;
    node.scale.setScalar(scale);
    const floor=desert?'block_sand':'block_turf';
    const stages=cropStages[id];
    function plant(x,z,index){
      const root=group(node,x,-1,z);
      stages[index].forEach((name,level)=>place(root,name,0,level*16,0));
      return root;
    }
    for(let i=-6;i<=6;i++)for(let j=-6;j<=6;j++){
      const high=j<-4||Math.abs(i)>4?Math.floor(Math.abs(Math.cos(i*.5+j*.7))*2):0;
      const farm=!desert&&Math.abs(i)<=2&&j>=-2&&j<=1;
      if(farm){
        block(field,16*i,-8.5,16*j,16,15,16,'block_farmland');
        if(j<=0&&(i||j)){
          const age=j===0?0:j===-1?Math.abs(i)%2:(Math.abs(i)+1)%3;
          plant(i*16,j*16,age);
        }
      }else block(field,16*i,-8,16*j,16,16,16,floor);
      if(high){
        block(field,16*i,6,16*j,16,12,16,desert?floor:'block_soil');
        block(field,16*i,14,16*j,16,4,16,floor);
      }
    }
    for(const [x,z] of [[-30,-26],[33,-16],[48,20],[-43,7],[-34,-3],[17,-34]]){
      if(!desert&&Math.abs(x)<40&&z>-40)continue;
      if(desert){
        for(let i=-1;i<=1;i++)block(field,x+i*2,2,z,1,4-Math.abs(i),1,'block_disk');
      }else{
        for(let i=-2;i<=2;i++)block(field,x+i,2,z+i%2,1,4+i%3,1,'block_lime');
      }
    }
    for(const x of [-77,-15,54]){
      box(field,[x,29+Math.sin(x)*4,-98],[40,4,24],0xf5f9ff,null,true);
    }
    bake(field);
    const crop=desert?[place(node,'barrel_cactus')]:stages.map((_,n)=>plant(0,0,n));
    const drops=Array.from({length:flower?4:desert?1:2},(_,i)=>{
      if(desert)return place(node,'barrel_cactus');
      if(flower)return serving(node,['seed'],0,0,0,1);
      return place(node,'pineapple_pick');
    });
    scenes[id]={node,crop,drops,h:flower?23:desert?9:10};
  }
  return (t,id)=>{
    for(const [key,scene] of Object.entries(scenes))scene.node.visible=id===key;
    const {crop,drops,h}=scenes[id];
    const age=t===0?crop.length-1:Math.min(crop.length-1,Math.floor(t/.16));
    crop.forEach((stage,n)=>{
      stage.visible=t<.69&&n===age;
      stage.rotation.z=.055*wave(t,.48,.68);
    });
    if(id==='cactus_juice'){
      crop[0].scale.setScalar(1-.8*(phase(t,0,.15)-phase(t,.16,.48)));
    }
    drops.forEach((drop,i)=>{
      const u=phase(t,.69,.97);
      drop.visible=t>=.69;
      drop.scale.setScalar(id==='cactus_juice'?.48:id==='pineapple'?.55:.87);
      const turn=i*Math.PI*2/drops.length;
      drop.position.set(Math.cos(turn)*4.5*u,h*(1-u)+3*Math.sin(u*Math.PI)+.65*u,
        (5+3*Math.sin(turn))*u);
      drop.rotation.y=turn+Math.PI*2*u;
    });
  };
}

function palm(g){
  const beach=group(g);
  const shaded=new T.MeshLambertMaterial({map:maps.block_sand,vertexColors:true});
  for(let i=-12;i<=12;i++)for(let j=-12;j<=12;j++){
    const edge=-2-Math.round(Math.cos(i*.8));
    if(j<edge)continue;
    const level=Math.max(0,Math.min(3,Math.floor((Math.abs(i)+Math.sin(j*.7)*1.5-3)/2)));
    const sand=block(beach,i*16,level*16-8,j*16,16,16,16,'block_sand');
    const shade=Math.abs(i)+Math.abs(j);
    if(shade<4){
      const attribute=sand.geometry.getAttribute('position');
      const colors=[];
      for(let v=0;v<attribute.count;v++){
        const distance=Math.hypot(i+attribute.getX(v)/16,j+attribute.getZ(v)/16);
        const tone=.59+.41*phase(distance,0,2.4);
        colors.push(tone,tone,tone);
      }
      sand.geometry.setAttribute('color',new T.Float32BufferAttribute(colors,3));
      sand.material=shaded;
    }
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
  const fruit=[];
  for(const [id,x,y,z] of palmLayout){
    const node=place(g,id,x*16,y*16,z*16);
    if(id==='cluster')fruit.push(node);
  }
  const [f]=fruit;
  const picked=serving(g,['dates_0'],f.position.x,0,f.position.z,1);
  return t=>{
    f.visible=t<.18;
    f.rotation.z=.12*wave(t,0,.18);
    picked.visible=t>=.18;
    picked.position.y=(f.position.y+1)*(1-phase(t,.18,.72))+4*wave(t,.72,.96);
    picked.position.z=f.position.z+5*phase(t,.18,.72);
    picked.rotation.y=phase(t,.18,.72)*Math.PI*2;
  };
}

export function workstation(scene,id){
  const root=group(scene);
  if(!materials.size)prepareMaterials();
  if(!['palm','garden'].includes(id)){
    const shadow=new T.Mesh(new T.PlaneGeometry(18,18),new T.MeshBasicMaterial({color:0x160d10,transparent:true,opacity:.43}));
    shadow.rotation.x=-Math.PI/2;
    shadow.position.set(.5,.04,.5);
    root.add(shadow);
  }
  const move={table,oven,stove,palm,garden}[id](root);
  const [height,distance,yaw,pitch]={
    table:[9,51,.55,.44],oven:[7,51,.49,.35],
    stove:[10,54,.56,.45],palm:[65,263,.37,.11],garden:[15,65,.36,.19],
  }[id];
  const fx=id==='oven'||id==='stove'?heat(root,id==='oven'):null;
  return {root,move,fx,height,distance,yaw,pitch};
}
