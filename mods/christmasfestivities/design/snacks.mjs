import {vanillaBites} from './food/vanilla-models.mjs';
// Port of the right-hand snack poses in MerryChristmasCraft's arms/snacks.rs.
// Coordinates are in blocks, rotations in degrees, model points in pixels.
import {clamp,ease} from '../../betterperspective/design/motion.mjs';
export const mouth=[0,-.165,-.38];
const held=[[.36,-.42,-.72],[-4,20,-6]];
export const bites={
  ...vanillaBites,
  pineapple:[[11,0,8],.85,[26,-6,-19],[[3,7,9],[7,7,9],[11,7,9]],[[.35,-.43,-.75],[8,19,-9]]],
  apple:[[9,-1,8.5],.77,[[26,8,-9],[28,-27,12],[20,5,1]],[[4.8,7.8,10],[10.5,7.6,10],[7.5,3.3,9]],[[.36,-.45,-.75],[10,18,-6]]],
  loaf:[[11,-1,8],.86,[25,-8,-32],[[2.6,4.6,8.5],[6.8,5,8],[11.3,5,8]],[[.36,-.42,-.75],[7,-9,-18]]],
  dates:[[8.4,-1.7,9],.91,[22,8,2],[[5,7.6,8],[6,4,10],[10,4,9]]],
  caveFish:[[11,2,8],.76,[23,-10,-20],[[3,8,8],[7,7,8],[11.2,7,8]],[[.39,-.45,-.75],[5,18,-16]]],
  cookie:[[8.4,-.2,9],.8,[40,4,0],[[8,11.5,8],[4.6,7.4,8],[10.6,6.6,8]]],
  leg:[[8.4,.2,9.4],.85,[44,4,0],[[7,12.4,8],[8,7.6,8],[8,4.4,8]]],
  roll:[[11.4,.6,8.6],.8,[40,4,0],[[7.6,11,7.6],[11.6,7.8,7.6],[5,5.2,7.6]]],
  bun:[[8.6,-2.2,9],.8,[22,4,0],[[8,5,13],[4.6,5,10.4],[11.4,5,9.4]],[[.36,-.48,-.74],[6,16,0]]],
  bread:[[11.6,.4,9],.85,[36,4,0],[[6,10.4,8.4],[10.6,8.8,8.4],[5.6,5.4,8.4]],[[.36,-.43,-.72],[-14,18,-8]]],
  fish:[[8,-3.6,8.3],.8,[18,-4,62],[[8,11.4,9.4],[8,8.6,9.6],[8,6,9.6]],[[.4,-.46,-.76],[-6,16,6]]],
};
bites.mc_golden_apple=bites.apple;
bites.mc_enchanted_golden_apple=bites.apple;
export const mix=(from,to,t)=>from.map((v,i)=>v+(to[i]-v)*t);
export function offset(mark,turn,grip,size){
  const [a,b,c]=turn.map(d=>d*Math.PI/180);
  const [x,y,z]=mark.map((v,i)=>(v-grip[i])*size/32);
  const X=x*Math.cos(c)-y*Math.sin(c), Y=x*Math.sin(c)+y*Math.cos(c);
  const Z=Y*Math.sin(a)+z*Math.cos(a);
  return [X*Math.cos(b)+Z*Math.sin(b),Y*Math.cos(a)-z*Math.sin(a),Z*Math.cos(b)-X*Math.sin(b)];
}
export function jolt(t,rise,fall){
  if(t<0)return 0;
  const shape=s=>(1-Math.exp(-s/rise))*Math.exp(-s/fall);
  return shape(t)/shape(rise*Math.log(1+fall/rise));
}
export function snackPose(part,{time,charge,work,lift},seconds=1.6){
  const [grip,size,angle,marks,rest=held]=bites[part];
  const all=clamp(charge/.9)*3, n=Math.min(2,Math.floor(all)), t=all-n;
  const angles=Array.isArray(angle[0])?angle[n]:angle;
  const bitten=n+Number(t>=.5);
  const since=bitten?(charge-(bitten-.5)*.3)*seconds:Infinity;
  const near=ease(t,.04,.48)*(n===2?1:1-ease(t,.6,.94));
  const by=offset(marks[n],angles,grip,size);
  const at=mix([.17,-.33,-.62],mouth.map((v,i)=>v-by[i]),near);
  const turn=mix([6,10,-4],angles,near);
  const pulls=jolt(since,.025,.07);
  at[1]+=.014*pulls;
  at[2]+=.02*pulls;
  turn[2]+=[8,-8,6][n]*jolt(since-.05,.05,.09);
  if(part==='cookie'&&!bitten)at[0]+=.004*near*Math.sin(time*71);
  const hand=mix(rest[0],at,lift);
  hand[1]-=.55*ease(charge,.84,1);
  return {grip,size,at:hand,turn:mix(rest[1],turn,lift),bitten,since,near,fright:work>.3};
}

export function crumb(i,n,since){
  if(since<0||since>=.5)return null;
  const any=k=>(Math.sin((i*7+n*31)*1.618+k)*917.3)%1;
  return {
    at:[.035*any(5.3)+.55*any(.3)*since,
      .012*any(6.1)+(.62+.3*any(1.7))*since-2.6*since*since,
      (-.32+.22*any(2.9))*since],
    size:(.66+.34*any(4.1))*(1-4*since*since),
  };
}
