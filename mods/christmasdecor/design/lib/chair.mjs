import {bounds,facingShapes} from './model.mjs';

// A table centered between cells leaves an extra half block to the chair.
export const slides={out:0,near:6,deep:12};

export function pushChair(model,distance){
  const copy=structuredClone(model);
  for(const part of copy.elements){
    part.from[2]+=distance;
    part.to[2]+=distance;
  }
  return copy;
}

export function chairShapes(block,model){
  block.state_properties={slide:{type:'enum',values:Object.keys(slides)}};
  block.default_state={slide:'out'};
  for(const field of ['shapes','collision_shapes']){
    const values={};
    for(const [name,distance] of Object.entries(slides)){
      const boxes=pushChair(model,distance).elements.map(({from,to})=>[...from,...to]);
      const shape=facingShapes(field==='shapes'?[bounds(boxes)]:boxes);
      for(const [dir,local] of Object.entries(shape.values))values[dir+','+name]=local;
    }
    block[field]={properties:['facing','slide'],values};
  }
}
