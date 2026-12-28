// Alternate geometry for containers while somebody is using the inventory.
export function openStorage(id,model){
  const copy=structuredClone(model);
  const parts=copy.elements;
  function timber(from,to){
    const faces=Object.fromEntries(['north','south','east','west','up','down'].map(side=>[side,{texture:'#skin',uv:[7,0,14,7]}]));
    parts.push({from,to,faces});
  }
  if(id==='spruce_wardrobe'){
    for(const i of [2,3]){
      const left=i===2;
      const door=parts[i],handle=parts[i+2];
      door.from=[left?1:14,2,12];
      door.to=[left?2:15,18,19];
      door.faces[left?'west':'east']=door.faces.south;
      door.faces.south=door.faces.north;
      handle.from=[left?0:15,8,17];
      handle.to=[left?1:16,11,18];
    }
    timber([1,2,5],[15,18,6]);
    for(const x of [1,14])timber([x,2,6],[x+1,18,12]);
    for(const y of [6,12])timber([2,y,6],[14,y+1,11]);
  }else if(id==='spruce_cabinet'){
    for(const i of [4,5]){
      parts[i].from[2]+=5;
      parts[i].to[2]+=5;
    }
    timber([2,7.5,12],[14,8,17]);
    for(const x of [2,13])timber([x,8,12],[x+1,11,17]);
  }else if(id==='spruce_trunk'){
    for(const i of [1,2,4,5,6]){
      const e=parts[i],[x,y,z]=e.from,[X,Y,Z]=e.to;
      e.from=[x,7+z,12-Y];
      e.to=[X,7+Z,12-y];
      const {north,south,up,down}=e.faces;
      Object.assign(e.faces,{north:up,up:south,south:down,down:north});
    }
  }
  return copy;
}
