// A quarter of the weave, mirrored around the snowflake in the middle.
import {block,dyed,flat,grid,publish,wool} from './paint.mjs';

// The snowflake from its centre outwards, and a small star for the wider rugs.
const flake=['##..######','#..##.....','..###..##.','.###..##..','##.##.#...','#...##....','#.##.#....','#.#.......','#..........','#.........'];
const star=['..#..','.###.','##.##','.###.','..#..'];

function quarter(w,d){
  const size=Math.min(w,d);
  const motif=size<10?['#.##','.##.','###.','#..#']:flake;
  const stars=[[w-9,d-9]].filter(([x,z])=>size>16&&x>8&&z>8);
  if(w-size>=8)stars.push([w-9,0]);
  return grid(w,d,(x,z)=>{
    const rim=Math.min(w-1-x,d-1-z);
    if(rim<4)return ['c1','b1','k2','c1'][rim];
    if(motif[z]?.[x]==='#')return 'k3';
    for(const [a,b] of stars)if(star[z-b+2]?.[x-a+2]==='#')return 'b1';
    // Two close reds in a twill.
    return 'c'+((x+z)%4===0?3:4);
  });
}

export function rugs(emit,skin){
  const models={};
  for(const [suffix,wide,deep] of [['_small',2,1],['',3,2],['_square',3,3]]){
    const w=wide*8,d=deep*8,picture=quarter(w,d),parts=[];
    const cuts=size=>size>16?[[0,16],[16,size]]:[[0,size]];
    for(const right of [true,false])for(const front of [true,false])for(const [x,X] of cuts(w))for(const [z,Z] of cuts(d)){
      const up=()=>grid(X-x,Z-z,(i,j)=>picture[front?z+j:Z-1-j][right?x+i:X-1-i]);
      const hem=flat('c1'),sides={up:dyed(wool.red,up)};
      for(const [side,outer] of [['east',right&&X===w],['west',!right&&X===w],['south',front&&Z===d],['north',!front&&Z===d]])
        if(!outer)sides[side]=null;
      const part=block(right?8+x:8-X,0,front?8+z:8-Z,X-x,1,Z-z,dyed(wool.red,hem),sides);
      part.from[1]=.02;
      parts.push(part);
    }
    models['winter_rug'+suffix]=parts;
  }
  publish('rug',models,emit,skin);
}
