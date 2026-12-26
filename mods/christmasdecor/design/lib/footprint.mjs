import {bounds,turn,round} from './model.mjs';

// Offsets in the south-facing model. The same list drives placement and hit tests.
const row={center:[0,0,0],left:[-1,0,0],right:[1,0,0]};
const wall={...row,upper:[0,1,0],upper_left:[-1,1,0],upper_right:[1,1,0]};
const feast={...row,front:[0,0,1],front_left:[-1,0,1],front_right:[1,0,1],
  back:[0,0,-1],back_left:[-1,0,-1],back_right:[1,0,-1]};

const hearth={...row,lower:[0,-1,0],lower_left:[-1,-1,0],lower_right:[1,-1,0],upper:[0,1,0]};
export const layouts={ROW:row,FEAST:feast,WALL:wall,HEARTH:hearth};

export function footprint(id){
  if(id.startsWith('curtain_')||id==='brick_fireplace')return wall;
  if(id==='brick_hearth')return hearth;
  if(id==='table_dining'||id==='spruce_sofa')return row;
  if(id==='table_feast')return feast;
}

// A ray only visits the cells it traverses. Each cell needs a local shape,
// including the corners of a wide table and the upper rail of the curtains.
export function segmentShapes(id,parts,model){
  const cloth=id.startsWith('curtain_');
  const boxes=model.elements.filter(e=>!e.light_emission).map(e=>[...e.from,...e.to]);
  const shapes={properties:['facing','segment'],values:{}};
  const collision_shapes={properties:shapes.properties,values:{}};
  for(const [name,offset] of Object.entries(parts)){
    const local=boxes.map(box=>box.map((v,i)=>Math.max(0,Math.min(16,v-16*offset[i%3]))))
      .filter(b=>[0,1,2].every(i=>b[i]<b[i+3]));
    if(!local.length)throw Error(id+' has empty segment '+name);
    const outline=bounds(local);
    // Keep the open window clickable even when the cloth has moved to the sides.
    if(cloth){outline[2]=6;outline[5]=11;}
    for(const [n,dir] of ['south','west','north','east'].entries()){
      const key=dir+','+name;
      const rotate=boxes=>turn(boxes,n).map(b=>b.map(v=>round(v/16)));
      shapes.values[key]=rotate([outline]);
      collision_shapes.values[key]=cloth?[]:rotate(local);
    }
  }
  return {shapes,collision_shapes};
}
