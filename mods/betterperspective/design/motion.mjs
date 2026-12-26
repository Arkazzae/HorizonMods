// Normalized poses for the browser preview. Distances are in skin pixels.
export const clamp=(n,lo=0,hi=1)=>Math.min(hi,Math.max(lo,n));
export function ease(t,a,b){
  const u=clamp((t-a)/(b-a));
  return u*u*(3-2*u);
}
export function pose(kind,t,enhanced){
  const eat=kind==='eat', drink=kind==='drink', slash=kind==='slash';
  const raise=ease(t,.06,.29)-ease(t,.76,.96);
  const phase=clamp((t-.29)/.47);
  const pulse=raise*Math.sin(phase*Math.PI*(eat?3:2))**2;
  const wind=ease(t,.04,.32)-ease(t,.32,.5);
  const cut=ease(t,.31,.51)-ease(t,.56,.92);
  const swing=slash?(enhanced?cut-.5*wind:ease(t,.15,.46)-ease(t,.46,.88)):0;
  const lift=slash?0:raise;
  const bite=eat?pulse:0;
  const sip=drink?raise*(.38+.62*phase)+.1*pulse:0;
  const nod=enhanced?(eat?.036*raise+.029*bite:drink?-.064*sip:slash?.045*cut:.018*raise):0;
  return {swing,lift,bite,sip,nod,wind:slash&&enhanced?wind:0};
}

// Orbit never feeds back into the player's yaw.
export function orbit(yaw,pitch,distance){
  const h=clamp(pitch,-.24,.91), r=clamp(distance,29,53);
  return [r*Math.sin(yaw)*Math.cos(h),17+r*Math.sin(h),r*Math.cos(yaw)*Math.cos(h)];
}
