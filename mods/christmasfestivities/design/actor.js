import {foodModel} from './food/models.js';
import {mealPose,rad} from './meals.mjs';
import {mouth,crumb,bites} from './snacks.mjs';
import * as T from 'three';
import {skin,box,group,bake,maps} from './geometry.js';


function sprite(item){
  const {id}=item;
  const g=new T.Group();
  const img=maps[id].image;
  const c=document.createElement('canvas'),ctx=c.getContext('2d');
  ctx.drawImage(img,0,0);
  const rgba=ctx.getImageData(0,0,16,16).data;
  for(let y=0;y<16;y++)for(let x=0;x<16;x++){
    if(rgba[(y*16+x)*4+3]<128)continue;
    const px=[x+.45,y+.45,x+.55,y+.55];
    box(g,[x-7.5,7.5-y,0],[1,1,1],id,Array(6).fill(px));
  }
  bake(g);
  return g;
}


const vec=(...a)=>new T.Vector3(...a),down=vec(0,-1,0);
function arm(parent,side){
  const upper=group(parent),lower=group(parent);
  skin(upper,side,[0,-2.25,0],0,6);
  skin(lower,side,[0,-2.62,0],6,6);
  const sign=side==='rightArm'?-1:1;
  upper.position.set(sign*6,23,0);
  return target=>{
    const goal=target??vec(sign*6.6,14,.2);
    const line=goal.clone().sub(upper.position);
    const length=line.length();
    const axis=line.normalize();
    const bend=vec(sign*.55,-1,-.38);
    bend.addScaledVector(axis,-bend.dot(axis)).normalize();
    const elbow=upper.position.clone().lerp(goal,.55).addScaledVector(bend,
      Math.sqrt(Math.max(0,20.25-length*length/4)));
    lower.position.copy(elbow);
    for(const [bone,end,len] of [[upper,elbow,5],[lower,goal,4]]){
      const d=end.clone().sub(bone.position);
      bone.scale.y=d.length()/len;
      bone.quaternion.setFromUnitVectors(down,d.normalize());
    }
  };
}
function forearm(front,side){
  const hand=group(front);
  skin(hand,side,[0,0,0]);
  const elbow=side==='rightArm'?vec(.62,-.78,-.05):vec(-.62,-.78,-.05);
  elbow.multiplyScalar(16);
  hand.scale.setScalar(.62);
  return target=>{
    hand.visible=!!target;
    if(!target)return;
    const axis=target.clone().sub(elbow).normalize();
    hand.position.copy(target).addScaledVector(axis,-2.36);
    hand.quaternion.setFromUnitVectors(down,axis);
    hand.rotateY(side==='rightArm'?-.35:.35);
  };
}
function basic(prop,p,third,drink){
  const lift=p.use;
  if(third){
    prop.position.set(-6+4*lift,15+lift*(10+.7*p.bob),2+lift*6);
    prop.rotation.set(-p.sip,.22,-.14+.26*p.bite);
    prop.scale.setScalar(.44);
    return prop.position.clone().add(vec(-.8,-1.7,-1));
  }
  const rotation=new T.Euler(10*rad*lift,90*rad*lift,30*rad*lift,'YXZ');
  prop.position.set(.56,-.52,-.72).applyEuler(rotation)
    .add(vec(.6*lift,-.5*lift+.1*p.bob,0)).multiplyScalar(16);
  prop.rotation.copy(rotation);
  prop.rotateY(-rad*(40+36*lift));
  prop.rotateX(-rad*(8+29*lift));
  if(drink)prop.rotateZ(.49*lift);
  prop.scale.setScalar(.56);
}
function held(model,p,m,third,style,enhanced){
  const {root,g}=model;
  const [a,b,c]=m.turn.map(v=>v*rad);
  g.position.set(...m.grip).negate();
  root.scale.setScalar(m.size*.5);
  root.rotation.set(a,b,c,'YXZ');
  root.position.set(...m.at).multiplyScalar(16);
  if(third){
    const l=p.lift;
    root.rotation.y+=Math.PI;
    if(style==='snack'){
      root.rotation.set(-a,b,-c,'YXZ');
      const focus=m.near*l;
      root.position.set(-6+l*(2.5+2*m.near),15+l*5,4+l*3);
      if(focus){
        const index=Math.min(2,Math.floor(p.charge/.3));
        const point=vec(...bites[model.key][3][index]).sub(vec(...m.grip));
        point.multiplyScalar(.5*m.size).applyQuaternion(root.quaternion);
        root.position.lerp(vec(-.4,26.4,5.5).sub(point),focus);
      }
      root.position.y+=Math.min(0,m.at[1]+.5)*12;
    }else if(style==='cake'){
      root.position.set(0,16,12);
      root.rotation.set(0,Math.PI,0);
      root.scale.setScalar(1);
    }else if(style==='bowl'||style==='bucket'){
      root.position.set(-5.4*(1-l),18+8.45*l+.18*p.bob,5.6-.95*l);
    }else if(style==='bottle'||style==='mug'){
      root.position.set(-6+3*l,15+10.5*l+.4*p.bob,4+4*l);
    }else if(style==='plate'){
      root.position.set(-5+2.5*l,15+4.5*l,4+5*l);
    }else root.position.set(-5+2.5*l,15+6*l,4+6*l);
  }
  root.updateMatrixWorld(true);
  const toWorld=at=>vec(...at).applyMatrix4(g.matrixWorld);
  const lips=third?vec(0,26.5,4.7):vec(...mouth).multiplyScalar(16);
  model.move(p,m,g.worldToLocal(lips),enhanced);
  if(style==='cake')return [m.hand?toWorld(m.hand):null,null];
  const grip=toWorld(m.hand??m.grip);
  if(third&&style==='snack')grip.add(vec(0,-.8,-1.25));
  return [grip,m.other?toWorld(m.other):null];
}
export function actor(scene,front){
  const body=group(scene);
  skin(body,'body',[0,19,0]);
  const head=group(body,0,25,0);
  skin(head,'head',[0,4,0]);
  const right=arm(body,'rightArm'),left=arm(body,'leftArm');
  const main=forearm(front,'rightArm'),off=forearm(front,'leftArm');
  for(const s of [-1,1])skin(body,s<0?'rightLeg':'leftLeg',[s*2,7,0]);
  const crumbs=Array.from({length:8},(_,i)=>box(scene,[0,0,0],[.5,.5,.5],
    [0xdba25d,0xa65829,0xfdecd2][i%3]));
  let flat,model;
  function equip(item){
    flat?.removeFromParent();
    model?.root.removeFromParent();
    flat=item.mesh??=sprite(item);
    model=item.model??=foodModel(item);
  }
  function draw(item,p,enhanced,third){
    const target=third?scene:front;
    body.visible=third;
    const m=enhanced||item.style==='cake'?mealPose(item,p):null;
    const prop=m?model.root:flat;
    model.root.visible=!!m;
    flat.visible=!m;
    if(prop.parent!==target)target.add(prop);
    const [grip,other]=m?held(model,p,m,third,item.style,enhanced):[basic(flat,p,third,item.kind==='drink'),null];
    if(third){
      head.rotation.set(p.nod*2.7+.05*p.lift,enhanced?-.15*p.lift:0,0);
      right(grip);
      left(other);
    }else{
      main(enhanced?grip:null);
      off(other);
    }
    const n=Math.floor(p.charge*3+.5);
    const since=m?.since??(n?(p.charge-(n-.5)/3)*item.seconds:Infinity);
    for(const [i,c] of crumbs.entries()){
      const bit=item.kind==='eat'&&(!m||item.style==='snack')&&crumb(i,m?.bitten??n,since);
      c.visible=!!bit;
      if(!bit)continue;
      if(c.parent!==target)target.add(c);
      c.position.set(...bit.at).multiplyScalar(16);
      if(third){c.position.z*=-1;c.position.add(vec(0,26.4,5));}
      else c.position.add(vec(...mouth).multiplyScalar(16));
      c.rotation.set(since*400*rad,i*50*rad,0);
      c.scale.setScalar(bit.size);
    }
  }
  return {equip,draw};
}
