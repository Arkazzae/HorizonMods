// A brick surround with a flat spruce mantel and a separate brick stack.
// Units are sixteenths of a block. All three builds share their UV layout.
const colours={
  0:'#46261f',1:'#643128',2:'#78392c',3:'#904734',4:'#a65137',5:'#bc6944',
  a:'#282325',b:'#373136',c:'#45404a',d:'#5a5860',
  f:'#362419',g:'#4c301e',h:'#684327',i:'#815634',j:'#99693c',k:'#ae7a47',
  m:'#704539',n:'#914938',p:'#a9553c',q:'#b96144',
  x:'#975421',y:'#db9030',z:'#ffce68',
  A:'#261c1c',B:'#392422',C:'#523127',D:'#70402a',E:'#955334',
  F:'#982f16',G:'#db4517',H:'#ff8127',
  '.':null,R:'#c83512',O:'#fe6815',Y:'#ffb72a',L:'#ffe478',W:'#fff6ba',
};
const sheet=`
54443340 qqmqqqpp
43334230 ppmppppn
32221220 npmnnnnn
10000000 mmmmmmmm
44405444 jkkjjjji
33304333 iiiijhii
22203222 hgghhhhh
00001000 gffggggf
`;
// The offline renderer paints each flame onto a temporary copy of the atlas.
// The wood keeps its own UVs in the original, including when the fire is out.
const flames=[
  ['....O.....','....YO....','.O..YY....','.YO.OYO.O.','.YYOYL.OY.','OYLYLLYYY.','OYLWWLLYYO','ROYLLYYYOR'],
  ['.....O....','..O.OY....','.O..YYO...','.YO.OLO.O.','.YYOYLY.YO','.OYYYLYOY.','.YLLYLLYY.','ROLWWLYYOR'],
  ['..O.......','.OY.......','.YY..O..O.','OYO..Y..YO','.YO.YYO.YY','.YLOYYOYYO','OYLWLLYLY.','ROYLWLLYOR'],
  ['..........','...O...O..','..YO.O.YO.','O.Y.OY..Y.','YOYYOYY.YO','OYLYLLYOY.','.YLLWLLYY.','ROLWLLYYOR'],
];
const fittings=['cdcczy','bccbyx','abaabx','ababaa','DEDCab','ECECab','CDDCba','BBCAaa'];
const firewood=[
  'CDDCCBCCDD',
  'BBCCCDDCCB',
  'ABBAABBBBA',
  'BCFFGHGFCB',
  'CDECCFDCCE',
  'CBBDDDCCCB',
  'FGABGHGABF',
  'ABFFBBAGGA',
];
const atlas=sheet+firewood.map((row,i)=>row+fittings[i]).join('\n');
const bark=[0,8,10,11],cut=[10,12,13,15],embers=[0,14,10,16],hotTop=[0,11,10,14];
const frames=flames.map(rows=>[...rows.join('')].map(k=>colours[k]));

const burnt=[0,0,7,4],cap=[0,0,7,3],wood=[8,4,16,8],endGrain=[8,5,12,8];
const brick=[8,0,16,4], brickEnd=[11,0,16,4];
const iron=[10,8,14,12], soot=[14,11,16,16], brass=[14,8,16,10];


function block(x,y,z,w,h,d,wall,top=wall,end=wall){
  const faces={};
  for(const side of ['up','down','north','south','east','west']){
    const uv=['up','down'].includes(side)?top:['east','west'].includes(side)?end:wall;
    faces[side]={texture:'#skin',uv};
  }
  return {from:[x,y,z],to:[x+w,y+h,z+d],faces};
}

// Four sides, with the same clear passage all the way through.
function flue(y,w,h,wall,top=wall,end=wall){
  const edge=8-w/2, d=(w-6)/2, pieces=[];
  for(const z of [edge,11]){
    const part=block(edge,y,z,w,h,d,wall,top,end);
    part.faces[z===edge?'south':'north'].uv=soot;
    pieces.push(part);
  }
  for(const x of [edge,11]){
    const part=block(x,y,5,d,h,6,wall,top);
    part.faces[x===edge?'east':'west'].uv=soot;
    pieces.push(part);
  }
  return pieces;
}

function fireplace(){
  // The outer courses wrap around the jambs. The inner bricks turn
  // end-on and step in towards a recessed, soot-blackened opening.
  const parts=[block(-5,3,.1,26,20,1.9,soot),block(-5,3,2,26,1,11,soot)];
  const trim=[8,6,16,8];
  for(const x of [-16,0,16]){
    parts.push(block(x,.02,0,16,2.98,16,iron),
      block(x,28,0,16,4,16,wood,[8,4,16,7],endGrain));
  }
  for(const left of [true,false]){
    const x=left?-15:21;
    for(let i=0;i<6;i++){
      const side=block(x,3+i*4,0,10,4,13,i%2?brick:[16,0,8,4],brick,i%2?[16,0,8,4]:brick);
      side.faces[left?'east':'west'].uv=soot;
      parts.push(side);
      if(i<4)parts.push(block(left?-9:21,3+i*4,13,4,4,1,burnt,cap));
    }
    parts.push(
      block(left?-5:19,17,2,2,6,11,soot),
      block(left?-9:19,19,13,6,4,1,burnt,cap),
      block(left?-3:15,20,2,4,3,12,burnt,cap),
      block(left?-14:26,21,13,4,5,1,wood),
      block(left?-14:26,24,14,4,2,1,endGrain),
      block(left?-13:27,25,15,2,1,1,brass),
    );
  }
  for(const x of [-5,8])parts.push(block(x,23,0,13,4,13,brick));
  for(const x of [1,5,8,11])parts.push(block(x,21,2,x===1||x===11?4:3,2,12,burnt,cap));
  parts.push(
    block(6,20,14,4,5,1,iron),
    block(7,22,15,2,1,1,brass),
    block(-15,27,0,46,1,15,trim),
    block(-15,26,13,46,1,2,endGrain),
    // A black iron basket with coals and split logs.
    block(-3,4,4,22,1,8,iron),
    block(4,5,4,8,1,7,embers),
    ...[1,12].map(x=>block(x,5,3,3,2,10,cut,bark,bark)),
    block(0,7,3,16,3,3,bark,hotTop,cut),
    block(0,7,10,16,3,3,bark,hotTop,cut),
    block(-4,6,13,24,1,1,iron),
  );
  for(const x of [-3,17])parts.push(block(x,4,13,2,5,2,iron),block(x,9,13,2,1,2,brass));
  for(const [x,z,w,h,flip] of [[-3,6,14,11,true],[2,8,14,15,false],[8,10,11,9,true]]){
    const flame={texture:'#skin',uv:flip?[10,8,0,16]:[0,8,10,16]};
    parts.push({from:[x,7,z-.1],to:[x+w,7+h,z-.1],shade:false,light_emission:15,faces:{north:flame,south:flame}});
  }
  return parts;
}

function chimney(y){
  return [
    ...flue(y,14,2,iron),
    ...flue(y+2,12,4,brick,brick,brickEnd),
    ...flue(y+6,12,4,[16,0,8,4],brick,brickEnd),
    ...flue(y+10,14,3,brick,brick,brickEnd),
    ...flue(y+13,16,2,iron),
    ...flue(y+15,12,1,iron,soot),
  ];
}

export function hearthModels(emit){
  for(const [key,name,fire,stack] of [
    ['fireplace','Kominek',true,false],
    ['chimney','Komin',false,true],
    ['hearth','Kominek z kominem',true,true],
  ]){
    const mantel=fire?32:0, height=mantel+(stack?16:0);
    const base=height>32?-16:0;
    const parts=fire?fireplace():[];
    if(stack){
      parts.push(...chimney(mantel));
      if(fire)parts.push(block(5,mantel,5,6,1,6,soot));
    }
    for(const {from,to} of parts){
      from[1]+=base;
      to[1]+=base;
    }
    emit(key,name,atlas,parts,fire ? .19 : .36,colours,'brick_', {fire,stack,base,height,frames:fire?frames:[]});
  }
}

// Use the game's animated campfire sprite above the custom logs.
export function campfireModel(model,base,lit){
  const textures={...model.textures};
  const elements=structuredClone(model.elements.filter(e=>!e.light_emission));
  if(!lit){
    for(const e of elements){
      for(const face of Object.values(e.faces)){
        if([hotTop,embers].some(uv=>uv.every((v,i)=>face.uv[i]===v)))face.uv=bark;
      }
    }
  }
  if(lit){
    textures.fire='minecraft:block/campfire_fire';
    const face={texture:'#fire',uv:[0,0,16,16]};
    for(const angle of [-45,45]){
      elements.push({from:[0,base+5,8],to:[16,base+21,8],
        rotation:{axis:'y',angle,origin:[8,base+5,8]},shade:false,light_emission:15,
        faces:{north:face,south:face}});
    }
  }
  return {...model,elements,textures};
}
