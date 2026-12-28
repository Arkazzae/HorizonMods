// The inventory keeps its hand-painted silhouettes. Held gear uses small
// models with open handles, runners and stirrups on the same pixel grid.
import {readFileSync,writeFileSync} from 'node:fs';
import {texturePng} from '../../furnitureanddecor/design/lib/png.mjs';

const assets=new URL('../mod/assets/snowbound/',import.meta.url);
const palettes={
  wood:['8d4823','a95c2a','c6793a'], leather:['753c22','8f4c27','ac632e'],
  dark:['402221','562d1d','66351e'], cream:['cdac7d','edd6a3','fff0c8'],
  fur:['835637','996b49','b28460'], fleck:['c49871','dab78d','e9c79c'],
  red:['951329','b71e36','d52d41'], blue:['345287','4468a4','6289c2'],
  navy:['23233c','353866','4f538b'], brass:['c68c38','e8b74c','ffdb79'],
  steel:['74778b','989db2','bfc4d0'], kibble:['904927','aa632e','cc8a49'],
};
for(const [id,palette] of Object.entries(palettes)){
  const pixels=Array.from({length:256},(_,i)=>{
    const x=i%16,y=Math.floor(i/16);
    const n=(x*19+y*3+x*y*7+Math.floor(x/3)*31)%29;
    return '#'+palette[n<4?0:n>24?2:1];
  });
  writeFileSync(new URL('textures/block/held_'+id+'.png',assets),texturePng([pixels]));
}

function sled(dogs){
  const boxes=[];
  for(const x of [3,11]){
    boxes.push([x,3,1,x+2,4,15,'steel'],[x,4,1,x+2,5,3,'steel'],[x,5,1,x+2,6,2,'wood']);
    for(const z of [4,10])boxes.push([x,4,z,x+2,6,z+2,'dark']);
    boxes.push([x,7,3,x+2,8,13,'wood']);
    if(dogs)boxes.push([x,8,12,x+1,12,13,'dark'],[x,12,12,x+1,13,14,'wood']);
  }
  for(const z of [3,5.5,8,10.5])boxes.push([2,6,z,14,7,z+2,'wood']);
  boxes.push([5,7,6,11,8,12,dogs?'blue':'red']);
  if(dogs)boxes.push([4,12,13,11,13,14,'leather'],[5,8,10,11,10,12,'blue']);
  return boxes;
}

function saddle(pad,strap,metal,pack=false){
  const boxes=[[3,7,3,13,8,13,strap],[4,8,3,12,10,13,pad],
    [4,10,3,12,11,5,pad],[4,10,11,12,12,13,pad]];
  for(const x of [2,13]){
    boxes.push([x,6,4,x+1,9,12,pad],[x,4,6,x+1,6,8,'dark'],
      [x,3,5,x+1,4,9,metal],[x,1,5,x+1,2,9,metal]);
    for(const z of [5,8])boxes.push([x,2,z,x+1,3,z+1,metal]);
    if(pack){
      const bag=x===2?0:14;
      boxes.push([bag,4,9,bag+2,9,13,'leather'],[bag,9,9,bag+2,10,13,'wood'],
        [bag,6,13,bag+2,8,13.5,'brass']);
    }
  }
  return boxes;
}

const harness=[
  [3,8,3,13,10,4,'red'],[3,8,12,13,10,13,'red'],[7,10,3,9,11,13,'red'],
  [6,8,2,10,10,3,'brass'], [6,11,7,10,12,9,'brass'],
];
for(const x of [3,11])harness.push([x,5,4,x+2,10,5,'red'],[x,5,11,x+2,10,12,'red'],
  [x,5,5,x+2,7,11,'red'],[x,7,7,x+2,8,9,'brass']);

const bowl=[[4,4,4,12,5,12,'navy'],[3,5,3,13,8,13,'blue'],[2,8,2,14,9,14,'blue'],
  [5,9,5,11,11,11,'kibble'],[6,11,6,9,12,9,'wood'],
  [5,5.5,2.7,7,7.5,3,'cream'],[9,5.5,2.7,11,7.5,3,'cream'],[7,6,2.7,9,7,3,'cream']];
for(const [x,z] of [[3,4],[4,7],[7,3],[10,4],[3,10],[9,9],[7,10],[10,7]])
  bowl.push([x,9,z,x+2,10,z+2,'kibble']);

const hide=[[3,7,4,13,9,12,'fur'],[5,7,3,11,9,4,'fur'],[5,7,12,11,9,13,'fur']];
for(const x of [2,11]){
  hide.push([x,7,2,x+3,9,4,'fur'],[x,7,12,x+3,9,14,'fur']);
  for(const z of [5,9])hide.push([x+1,9,z,x+2,9.25,z+1,'fleck']);
}
hide.push([6,9,7,7,9.25,8,'fleck'],[9,9,6,10,9.25,7,'fleck'],[8,9,10,9,9.25,11,'fleck']);

const designs={
  dog_harness:harness,dog_food:bowl,reindeer_fur:hide,sled:sled(false),dog_sled:sled(true),
  trapper_saddle:saddle('wood','leather','steel'),bone_saddle:saddle('cream','leather','cream'),
  festive_saddle:saddle('red','cream','brass'),night_saddle:saddle('navy','dark','brass'),
  pack_saddle:saddle('wood','leather','brass',true),
};

for(const [id,boxes] of Object.entries(designs)){
  const textures={particle:'#'+boxes[0][6]};
  const elements=boxes.map(([x,y,z,X,Y,Z,mat])=>{
    if(!palettes[mat]||x>=X||y>=Y||z>=Z)throw Error('Invalid box for '+id);
    textures[mat]='snowbound:block/held_'+mat;
    const face=uv=>({texture:'#'+mat,uv});
    const sides=face([z,16-Y,Z,16-y]),caps=face([x,z,X,Z]),ends=face([x,16-Y,X,16-y]);
    return {from:[x,y,z],to:[X,Y,Z],faces:{east:sides,west:sides,up:caps,down:caps,north:ends,south:ends}};
  });
  const held=(rotation,translation,k)=>({rotation,translation,scale:[k,k,k]});
  const first=held([12,-28,-7],[0,2,-1],.46);
  const third=held([63,18,0],[0,2,0],.46);
  const display={firstperson_righthand:first,firstperson_lefthand:first,
    thirdperson_righthand:third,thirdperson_lefthand:third,
    ground:held([0,0,0],[0,2,0],.4),fixed:held([90,0,0],[0,0,0],.78)};
  const selector=JSON.parse(readFileSync(new URL('items/'+id+'.json',assets))).model;
  if(selector.cases[0].when!=='gui'||selector.cases[0].model.model!=='snowbound:item/'+id||
    selector.fallback.model!=='snowbound:item/'+id+'_held')throw Error('Broken gear selector for '+id);
  writeFileSync(new URL('models/item/'+id+'_held.json',assets),JSON.stringify({textures,elements,display}));
}
