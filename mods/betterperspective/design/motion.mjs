export const clamp=(n,lo=0,hi=1)=>Math.min(hi,Math.max(lo,n));
export function ease(t,a,b){
  const u=clamp((t-a)/(b-a));
  return u*u*(3-2*u);
}
// Hold the item before use and give the hand time to return after use.
export const useStart=.36;
export const duration=item=>item.seconds+.8;
export function pose(item,t,enhanced){
  const {kind,seconds:useSeconds,style}=item;
  const time=t*duration(item), elapsed=time-useStart;
  const charge=clamp(elapsed/useSeconds);
  const release=ease(elapsed,useSeconds,useSeconds+.23);
  const speed=style==='bottle'?.1:style==='toss'?.25:.16*(1.6/useSeconds);
  const work=clamp(elapsed*20*speed)*(1-release);
  const lift=ease(work,0,1);
  // Horizon first_person::item_pose, right hand. The drink and food
  // transforms share a rapid lift and a four-tick bob.
  const remaining=useSeconds*20*(1-charge);
  const use=(1-(1-charge)**27)*(1-release);
  const bob=charge>.2?Math.abs(Math.cos(remaining*Math.PI/4))*(1-release):0;
  const sip=kind==='drink' ? use*(.38+.52*charge+.1*bob) : 0;
  const bite=kind==='eat' ? Math.sin(Math.PI*clamp(charge/.9)*3)**2 : 0;
  const nod=enhanced?(kind==='drink'?-.064*sip:.036*lift+.029*bite):0;
  return {time,charge,work,lift,use,bob,bite,sip,nod};
}

// Orbit never feeds back into the player's yaw.
export function orbit(yaw,pitch,distance){
  const h=clamp(pitch,-.24,.91), r=clamp(distance,29,53);
  return [r*Math.sin(yaw)*Math.cos(h),17+r*Math.sin(h),r*Math.cos(yaw)*Math.cos(h)];
}
