import {extent,rotationMatrix,round} from './model.mjs';

// Center the projected vertices, not the placement cell. A wide model can
// extend into adjacent cells and a bed's origin is at its foot.
export function framing(elements,rotation,size){
  const axes=rotationMatrix(rotation).slice(0,2);
  const lo=[Infinity,Infinity],hi=[-Infinity,-Infinity];
  for(const e of elements){
    const box=extent(e),from=box.slice(0,3),to=box.slice(3);
    for(const [i,axis] of axes.entries()){
      let a=0,b=0;
      for(let j=0;j<3;j++){
        const l=(from[j]-8)*axis[j],h=(to[j]-8)*axis[j];
        a+=Math.min(l,h);
        b+=Math.max(l,h);
      }
      lo[i]=Math.min(lo[i],a);
      hi[i]=Math.max(hi[i],b);
    }
  }
  const scale=round(size/Math.max(hi[0]-lo[0],hi[1]-lo[1]));
  const [x,y]=lo.map((v,i)=>round(-(v+hi[i])/2*scale));
  return {rotation,translation:[x,y,0],scale:[scale,scale,scale]};
}

export function inventoryModel(id,model){
  const ref='furnitureanddecor:block/'+id;
  if(id.endsWith('_pane'))return {parent:'minecraft:item/generated',textures:{layer0:ref}};
  if(/^(strand_|curtain_|simple_wreath)/.test(id)){
    return {parent:'minecraft:item/generated',textures:{layer0:'furnitureanddecor:item/'+id}};
  }
  const {elements}=model(id);
  let rotation=[30,45,0],size=15.4;
  if(id.startsWith('gift_')||id.startsWith('glass_')){
    const gui={rotation:[30,225,0],translation:[0,0,0],scale:[.625,.625,.625]};
    return {parent:ref,display:{gui}};
  }
  if(/^(stocking_|painting_|wall_clock|mirror)/.test(id)){
    return {parent:ref,gui_light:'front',display:{gui:framing(elements,[0,0,0],16)}};
  }
  if(id==='advent_candles')rotation=[22,24,0];
  if(/^(wall_cupboard|kitchen_sink|kitchen_island)$/.test(id))rotation=[22,28,0];
  if(/_clock$|^(candelabra|wall_sconce|carpentry_table|book_stack|desk_globe)$/.test(id))rotation=[18,28,0];
  if(id.startsWith('brick_')&&id!=='brick_chimney')rotation=[17,27,0];
  if(id.startsWith('bauble_')){
    rotation=[10,18,0];
    size=id.startsWith('bauble_small')?11:15;
  }
  if(id.startsWith('bell_'))rotation=[12,22,0];
  if(id==='tree_small')size=12;
  if(id==='tree_medium')size=14;
  if(id==='spruce_sofa'||id==='spruce_bench')rotation=[24,32,0];
  return {parent:ref,display:{gui:framing(elements,rotation,size)}};
}
