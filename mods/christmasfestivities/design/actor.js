import * as T from 'three';
import {skin,box,group,bake,maps} from './geometry.js';
import {clamp} from '../../betterperspective/design/motion.mjs';

export function sprite(item){
  const {id,kind}=item;
  const g=new T.Group();
  const img=maps[id].image;
  const c=document.createElement('canvas'),ctx=c.getContext('2d');
  ctx.drawImage(img,0,0);
  const rgba=ctx.getImageData(0,0,16,16).data;
  for(let y=0;y<16;y++)for(let x=0;x<16;x++){
    if(rgba[(y*16+x)*4+3]<128)continue;
    const px=[x+.45,y+.45,x+.55,y+.55];
    box(g,[x-7.5,7.5-y,0],[1,1,kind==='guard'?2:1],id,Array(6).fill(px));
  }
  bake(g);
  return g;
}

function cup(red){
  const g=new T.Group();
  const body=red?0xb42535:0xbacada, rim=red?0xe85454:0xe9f3fa;
  box(g,[0,-.7,0],[9,8,9],body);
  box(g,[0,-5,0],[7,1,7],body);
  box(g,[0,3.8,0],[9.2,1,9.2],rim);
  box(g,[0,4.32,0],[7.7,.1,7.7],red?0x663121:0x9c2026);
  for(const z of [-4.54,4.54]){
    box(g,[0,-.5,z],[1.5,4,.1],rim);
    box(g,[0,-.5,z],[4,1.5,.1],rim);
  }
  for(const y of [-2.5,2])box(g,[6,y,0],[3,1.5,2],body);
  box(g,[7,0,0],[1.5,5,2],body);
  bake(g);
  return g;
}
function arm(parent,side){
  const upper=group(parent),lower=group(upper,0,-5,0);
  skin(upper,side+'Arm',[0,-2,0],0,6);
  skin(lower,side+'Arm',[0,-3,0],6,6);
  return {upper,lower};
}
export function actor(scene,front){
  const body=group(scene,0,1,0),torso=group(body,0,12,0);
  skin(torso,'body',[0,6,0]);
  const head=group(torso,0,12,0);
  skin(head,'head',[0,4,0]);
  const right=arm(torso,'right'),left=arm(torso,'left');
  right.upper.position.set(-6,10,0);
  left.upper.position.set(6,10,0);
  for(const s of [-1,1])skin(body,s<0?'rightLeg':'leftLeg',[s*2,6,0]);
  const hand=group(front);
  skin(hand,'rightArm',[0,0,0]);
  const crumbs=Array.from({length:12},(_,i)=>box(scene,[0,0,0],[.44,.44,.44],
    [0xfee3a7,0xbd662e,0xffbb60][i%3]));
  let flat,mug;
  function equip(item){
    flat?.removeFromParent();
    mug?.removeFromParent();
    flat=item.mesh;
    mug=item.cup;
  }
  function draw(item,p,t,enhanced,third){
    const {bite,sip,lift,swing,wind,nod}=p;
    const drink=item.kind==='drink',sword=item.kind==='slash',guard=item.kind==='guard';
    const food=!guard&&!sword, sign=guard?-1:1;
    body.visible=third;
    hand.visible=!third&&enhanced;
    const useCup=drink&&enhanced;
    const prop=useCup?mug:flat;
    if(mug)mug.visible=useCup;
    flat.visible=!useCup;
    const scale=sword?1.06:guard?1.18:.45;
    if(third){
      scene.add(prop);
      torso.rotation.set(nod*.46,-swing*.52,0);
      head.rotation.set(nod*2.7+.05*lift,enhanced?-.15*lift+.37*swing:0,0);
      const active=guard?left:right,other=guard?right:left;
      const armLift=guard?(enhanced?.6:1.05):(enhanced?.69:1.55);
      active.upper.rotation.set(-.2-armLift*lift-.055*bite-1.6*swing-1.2*wind,
        (guard?-.3:.33)*lift+1.1*swing-.64*wind,-sign*(.09+.1*wind),'YXZ');
      active.lower.rotation.x=enhanced?-(guard?1.13:1.98)*lift-.24*bite-.48*wind-.29*swing:0;
      other.upper.rotation.set(enhanced?.13*swing-.11*lift:0,0,sign*.08);
      other.lower.rotation.x=enhanced?-.14*lift:0;
      active.lower.updateWorldMatrix(true,false);
      prop.position.set(0,-4,1.65).applyMatrix4(active.lower.matrixWorld);
      const reach=enhanced?lift:0;
      prop.position.y+=food?1.65*reach+1.55*lift:0;
      prop.position.z+=food?2*reach:0;
      prop.position.x+=sign*(food?.7*reach:0);
      if(guard){
        prop.position.z+=2.6+lift;
        prop.position.x-=1.1*lift;
      }
      if(sword){
        prop.rotation.set(.16+swing*.81,.25-.79*swing,.42-.94*wind-1.6*swing,'YXZ');
        prop.translateX(4.5);
        prop.translateY(4.5);
      }else prop.rotation.set(-sip*.99-.14*bite,guard?.2-.2*lift:.36-.26*lift,food?-.08+.16*bite:0);
      prop.scale.setScalar(scale);
    }else{
      front.add(prop);
      const arc=enhanced?Math.sin(lift*Math.PI):0;
      const x=sign*(6.55-(enhanced?4.3:5.7)*lift+1.1*wind+.65*arc)-11.3*swing;
      const y=-3.25+1.75*lift+.5*bite+1.6*swing+3.1*wind+.4*arc;
      const z=-14+2.25*lift+(enhanced?1.7:.8)*bite;
      prop.position.set(x,y,z);
      prop.rotation.set(-.08+(enhanced?.76:-.72)*sip+.11*bite,
        guard?.45-.61*lift:-.48+.46*lift+(enhanced?.39*lift:0),
        .08*sign+.11*bite+(enhanced?.29:-.18)*lift*(drink?0:1)+1.55*swing-.69*wind);
      prop.scale.setScalar(sword?.77:guard?.66:enhanced?(drink?.49:.405):.46);
      if(sword)prop.position.y+=2;
      if(guard)prop.position.y+=1.2;
      // The visible forearm runs from just below the frame to the grip.
      const grip=prop.position.clone();
      if(sword)grip.add(new T.Vector3(-4,-4,0).applyEuler(prop.rotation));
      else grip.add(new T.Vector3(sign*(useCup?3.2:1.6),guard?-1:useCup?-1.7:-2.45,guard?1.4:.38));
      const shoulder=new T.Vector3(sign*9,-7.4,-5.7);
      const axis=grip.clone().sub(shoulder);
      hand.position.copy(shoulder).lerp(grip,.51);
      hand.scale.set(.6,axis.length()/10.5,.6);
      hand.quaternion.setFromUnitVectors(new T.Vector3(0,-1,0),axis.normalize());
    }
    const source=prop.position;
    for(const [i,c] of crumbs.entries()){
      const age=(t-.36-(i%3)*.153)/.21;
      c.visible=item.kind==='eat'&&age>=0&&age<1;
      if(!c.visible)continue;
      (third?scene:front).add(c);
      c.position.copy(source);
      const spread=i%2?1:-1;
      c.position.x+=spread*(1.1+age*(i%4+1)*1.5);
      c.position.y+=(third?1:1.6)+age*(i%5)-8*age**2;
      c.position.z+=1.3+age*(i%4);
      c.rotation.set(i+age*7,i+age*4,i);
      c.scale.setScalar(clamp(2-age*2));
    }
  }
  return {equip,draw};
}
export function prepare(item){
  item.mesh=sprite(item);
  if(item.kind==='drink')item.cup=cup(item.id==='hot_cocoa');
}
