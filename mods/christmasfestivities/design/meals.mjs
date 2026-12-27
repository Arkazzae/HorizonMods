import {ease,clamp} from '../../betterperspective/design/motion.mjs';
import {mix,jolt,snackPose} from './snacks.mjs';
export const rad=Math.PI/180;
const picks={
  pierog:[[8,7.2,8.6],[5,4.5,10],[11,4.5,10]],
  pancake:[[5.4,6.8,11.2],[9.6,6.8,11],[9.4,6.8,6.4]],
  carp:[[5.4,5.8,9.4],[8.4,5.8,9.4],[11.6,5.4,9.2]],
};

// The supporting hand keeps the plate level. The other hand takes a
// piece, lifts it over the rim, then follows the bite up to the mouth.
export function pickup(part,charge,lift,lips){
  const progress=clamp((charge-.15)/.79)*3;
  const n=Math.min(2,Math.floor(progress)),t=progress-n;
  const start=[-1,8,11],take=picks[part][n];
  const up=ease(t,.22,.62);
  const at=mix(take,lips,up);
  at[1]+=2.3*Math.sin(up*Math.PI);
  const resting=mix([-11,-9,16],start,lift);
  const grip=[at[0]-3.6,at[1]-.5,at[2]+.4];
  const hand=mix(mix(resting,grip,ease(t,0,.2)),resting,ease(t,.69,1));
  return {at,hand,n,t,stuck:n+Number(t>=.2),full:t>=.2&&t<.67};
}
export function mealPose({style,part,seconds},p){
  const {lift,charge,work,time,bob}=p;
  if(style==='snack')return snackPose(part,p,seconds);
  if(style==='mug'){
    const at=mix([.42,-.33,-.72],[.172,-.205,-.43],lift);
    at[1]+=.004*lift*Math.sin(time*11)+.026*bob;
    return {grip:[12.8,5.2,8],size:.9+.1*lift,at,turn:mix([2,12,0],[16+40*charge,3,0],lift),
      hand:mix([12.8,5.2,8],[14.4,4.4,8.6],lift)};
  }
  if(style==='bottle'){
    const up=ease(work,.36,.54),aside=ease(work,.48,1);
    const cork=[-15*aside,2.6*up-13*aside,5*aside];
    const other=mix([-10,-6,16],[8+cork[0],12.6+cork[1],8.4+cork[2]],ease(work,0,.34));
    const near=ease(work,.42,1),begin=ease(work,0,.42);
    const at=mix(mix([.46,-.34,-.72],[.32,-.34,-.66],begin),[.19,-.19,-.54],near);
    at[1]+=.012*jolt(work-.42,.03,.12)+.018*bob;
    const turn=mix(mix([0,16,-3],[4,10,-2],begin),[22+74*ease(charge,.02,.6),3,0],near);
    return {grip:[12.4,3.4,8.6],size:1,at,turn,cork,other:work>.02?other:null};
  }
  if(style==='candy'){
    const pull=ease(charge,.08,.36);
    const at=mix([.36,-.4,-.74],[.12,-.36,-.63],lift);
    at[1]+=.04*Math.sin(charge*Math.PI);
    return {grip:[11,4,9],size:.85,at,turn:[12,10,-10+pull*16],
      other:charge<.52&&charge>.01?mix([-6,-5,13],[1-6*pull,7-3*pull,8],ease(charge,0,.1)):null};
  }
  if(style==='toss'){
    const dip=ease(charge,.02,.15)*(1-ease(charge,.15,.23));
    const up=ease(charge,.15,.23)*(1-ease(charge,.3,.62));
    const at=mix([.36,-.47,-.74],[.17,-.40,-.64],lift);
    const turn=mix([6,12,0],[8,6,0],lift);
    at[1]+=lift*(.055*up-.04*dip);
    turn[0]+=lift*(7*up-4*dip);
    return {grip:[8,-2.4,8.6],size:1,at,turn,toss:clamp((charge-.2)/.64)};
  }
  if(style==='cake'){
    // A placed block remains on the counter throughout the seven servings.
    return {grip:[8,0,8],size:1.55,at:[0,-.52,-1.23],turn:[9,-12,0]};
  }
  if(style==='bucket'){
    const at=mix([.32,-.28,-.6],[0,-.17,-.37],lift);
    at[1]+=.012*bob;
    return {grip:[8,11,13.8],size:.8,at,turn:mix([6,12,0],[12+53*charge+3*bob,0,0],lift),
      hand:[16,6.3,9],other:lift>.02?mix([-9,-6,16],[0,6.3,9],lift):null};
  }
  if(style==='bowl'){
    // Rotate around the near rim. Both hands stay attached to the sides.
    const sip=ease(charge,.12,.95);
    const at=mix([.32,-.29,-.58],[0,-.17,-.37],lift);
    at[1]+=.012*bob;
    return {grip:[8,7,13.8],size:.89,at,turn:mix([6,12,0],[10+38*sip+3*bob,0,0],lift),
      hand:[15.7,3.8,9.5],other:lift>.02?mix([-9,-6,16],[.3,3.8,9.5],lift):null};
  }
  return {grip:[8.8,-1.7,9.4],size:1,at:mix([.38,-.51,-.76],[.13,-.47,-.71],lift),
    turn:mix([6,14,0],[14,6,0],lift)};
}

// Find the liquid level that conserves the remaining volume at this tilt.
export function syrup(amount,angle){
  const slope=Math.tan(clamp(angle,-82,82)*rad);
  const heights=y=>Array.from({length:6},(_,i)=>clamp(y+(i-2.5)*slope,0,5));
  let lo=-40,hi=45;
  for(let i=0;i<22;i++){
    const mid=(lo+hi)/2;
    if(heights(mid).reduce((a,b)=>a+b)<30*amount)lo=mid;
    else hi=mid;
  }
  return heights((lo+hi)/2);
}
