const axes={east:[0,1],west:[0,0],up:[1,1],down:[1,0],south:[2,1],north:[2,0]};
/** Pairs of faces that look the same way from the same plane and overlap. The game shows them as flicker. */
export function clashes(elements){
  const planes=new Map(),found=[];
  for(const {from,to,faces,rotation} of elements){
    if(rotation)continue;
    for(const side of Object.keys(faces)){
      const [axis,far]=axes[side],[a,b]=[0,1,2].filter(i=>i!==axis);
      const plane=side+(far?to:from)[axis],others=planes.get(plane)??[];
      for(const [p,q] of others)if([a,b].every(i=>Math.min(to[i],q[i])>Math.max(from[i],p[i])))found.push(side+' of '+from+' and '+p);
      planes.set(plane,[...others,[from,to]]);
    }
  }
  return found;
}
