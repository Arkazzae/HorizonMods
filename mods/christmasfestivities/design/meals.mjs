import {ease,clamp} from '../../betterperspective/design/motion.mjs';
import {mix,jolt,snackPose} from './snacks.mjs';
export const rad=Math.PI/180;
const stabs={
  pierog:[[8,7.6,8.6],[5,5,10],[10.2,5,8]],
  pancake:[[5.4,6.8,11.2],[9.6,6.8,11],[9.4,6.8,6.4]],
  carp:[[5.4,5.8,9.4],[8.4,5.8,9.4],[11.6,5.4,9.2]],
};

// Each utensil pivots at the food. The hand follows the end of its handle.
export function trip(plate,part,charge,lift){
  const total=clamp(plate?(charge-.13)/.77:charge)*3;
  const n=Math.min(2,Math.floor(total)),t=total-n;
  const over=plate?[4,9.6,11.4,-18,-26]:[5.6,8.4,9.4,-14,-24];
  const down=plate?[...stabs[part][n],-26,-42]:[7.4,4.4,8.6,-20,-40];
  const lips=plate?[3.4,10,17.2,-56,-6]:[3.2,9.6,17.4,-54,-8];
  const up=ease(t,.26,.6);
  const [x,y,z,yaw,tilt]=mix(mix(mix(over,down,ease(t,0,.24)),lips,up),over,ease(t,.78,1));
  const dx=-6.4*Math.cos(tilt*rad)-.48*Math.sin(tilt*rad);
  const dy=-6.4*Math.sin(tilt*rad)+.48*Math.cos(tilt*rad);
  const delta=[dx*Math.cos(yaw*rad),dy,-dx*Math.sin(yaw*rad)];
  const tip=[x,y+2.2*Math.sin(up*Math.PI),z];
  const hand=mix([-11,-9,15],tip.map((v,i)=>v+delta[i]),lift);
  const at=hand.map((v,i)=>v-delta[i]);
  return {at,hand,yaw,tilt,n,t,stuck:n+Number(t>=.2),full:t>=.2&&t<(plate?.64:.7)};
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
  if(style==='toss'){
    const dip=ease(charge,.02,.15)*(1-ease(charge,.15,.23));
    const up=ease(charge,.15,.23)*(1-ease(charge,.3,.62));
    const at=mix([.36,-.47,-.74],[.17,-.40,-.64],lift);
    const turn=mix([6,12,0],[8,6,0],lift);
    at[1]+=lift*(.055*up-.04*dip);
    turn[0]+=lift*(7*up-4*dip);
    return {grip:[8,-2.4,8.6],size:1,at,turn,toss:clamp((charge-.2)/.64)};
  }
  const plate=style==='plate',tool=trip(plate,part,charge,lift);
  const at=mix([.38,-.51,-.76],plate?[.12,-.47,-.66]:[.13,-.47,-.65],lift);
  if(plate)at[1]-=.55*ease(charge,.9,1);
  return {grip:[8.8,-2.4,9.4],size:1,at,turn:mix([6,14,0],[plate?17:15,6,0],lift),
    tool,other:lift>.02?tool.hand:null};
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
