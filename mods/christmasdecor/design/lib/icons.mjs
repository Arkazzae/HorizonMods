import {rotationMatrix,round} from './model.mjs';

// Center the projected vertices, not the placement cell. A wide model can
// extend into adjacent cells and a bed's origin is at its foot.
function framing(elements,rotation,size){
  const axes=rotationMatrix(rotation).slice(0,2);
  const lo=[Infinity,Infinity],hi=[-Infinity,-Infinity];
  for(const {from,to} of elements){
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
  const ref='christmasdecor:block/'+id;
  if(id.endsWith('_pane'))return {parent:'minecraft:item/generated',textures:{layer0:ref}};
  if(id.startsWith('strand_')||id.startsWith('curtain_')){
    return {parent:'minecraft:item/generated',textures:{layer0:'christmasdecor:item/'+id}};
  }
  const {elements}=model(id);
  let rotation=[30,45,0],size=15.4;
  if(id.startsWith('gift_')||id.startsWith('glass_')){
    const gui={rotation:[30,225,0],translation:[0,0,0],scale:[.625,.625,.625]};
    return {parent:ref,display:{gui}};
  }
  if(id.startsWith('stocking_')||id==='simple_wreath'){
    return {parent:ref,gui_light:'front',display:{gui:framing(elements,[0,0,0],id==='simple_wreath'?14:16)}};
  }
  if(id==='advent_candles')rotation=[18,24,0];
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
