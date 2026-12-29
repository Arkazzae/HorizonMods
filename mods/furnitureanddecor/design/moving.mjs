// The kitchen pieces that open, and where the things inside them stand.
import {doors,leaf,spots} from './lib/moving.mjs';

export const pieces={
  kitchen_counter:{hides:true,leaves:doors(14),spots:spots(.5,[[3.6,3,9.5],[8,3,9.5],[12.4,3,9.5],[5.6,3,4.5],[10.4,3,4.5]])},
  // The things lie in the upper drawer and come out with it.
  kitchen_drawers:{hides:true,leaves:[leaf('drawer',{slide:[0,0,8]})],
    spots:spots(.36,[[4.8,11,10.8],[8,11,10.8],[11.2,11,10.8],[4.8,11,7.2],[8,11,7.2],[11.2,11,7.2]],{lies:true,leaf:0})},
  kitchen_shelves:{spots:[...spots(.42,[[3.6,3,8],[8,3,8],[12.4,3,8]]),...spots(.36,[[3.6,9,8],[8,9,8],[12.4,9,8]])]},
  wall_cupboard:{hides:true,leaves:doors(8),spots:[...spots(.42,[[3.6,9,4.5],[8,9,4.5],[12.4,9,4.5]]),...spots(.5,[[3.6,2,4.5],[8,2,4.5],[12.4,2,4.5]])]},
};
/** Parts with code of their own: the water of the sink. */
export const others=['hanging/kitchen_sink_water','hanging/kitchen_sink_stream'].map(name=>'furnitureanddecor:'+name);
/** What the world shows without the parts that move. */
export const bodies=Object.fromEntries(['kitchen_counter','kitchen_drawers','wall_cupboard','kitchen_sink'].map(id=>[id,id+'_body']));
