// A stone surround with a flat spruce mantel and a separate brick stack.
// Units are sixteenths of a block. All three builds share their UV layout.
const colours={
  0:'#474447',1:'#5a5554',2:'#706963',3:'#827a70',4:'#928a7d',5:'#a59d90',
  a:'#282325',b:'#373136',c:'#45404a',d:'#5a5860',e:'#73737a',
  f:'#362419',g:'#4c301e',h:'#684327',i:'#815634',j:'#99693c',k:'#ae7a47',
  m:'#55332d',n:'#874338',p:'#a9553c',q:'#be684b',t:'#e7d9bb',u:'#fff1d2',
  r:'#902024',v:'#c4322a',w:'#e04a33',x:'#975421',y:'#db9030',z:'#ffce68',
  '.':null,R:'#c83512',O:'#fe6815',Y:'#ffb72a',L:'#ffe478',W:'#fff6ba',
};
const sheet=`
54444440 qqmqqqpp
43333330 ppmppppn
32222220 npmnnnnn
10000000 mmmmmmmm
44405444 jkkjjjji
33304333 iiiijhii
22203222 hgghhhhh
00001000 gffggggf
`;
// Lower left: the static cutout in the exported model and four preview frames.
const flames=[
  ['....O.....','....YO....','.O..YY.O..','.YO.OY.YO.','.YOYYYOY..','.YYLLOYLY.','OYLWLLYYY.','ROYLLYYYOR'],
  ['.....O....','..O.OY....','.O..YYO...','.YO.OLO.O.','.YYOYLY.YO','.OYYYLYOY.','.YLLYLLYY.','ROLWWLYYOR'],
  ['..O.......','.OY.......','.YY..O..O.','OYO..Y..YO','.YO.YYO.YY','.YLOYYOYYO','OYLWLLYLY.','ROYLWLLYOR'],
  ['..........','...O...O..','..YO.O.YO.','O.Y.OY..Y.','YOYYOYY.YO','OYLYLLYOY.','.YLLWLLYY.','ROLWLLYYOR'],
];
const fittings=['ededzy','cdccyx','bccbxx','ababaa','uuttaa','wwvvab','vvvrba','rrrraa'];
const atlas=sheet+flames[0].map((row,i)=>row+fittings[i]).join('\n');
const frames=flames.map(rows=>[...rows.join('')].map(k=>colours[k]));

const stone=[0,0,7,4],slab=[0,0,7,3],wood=[8,4,16,8],endGrain=[8,5,12,8];
const brick=[8,0,16,4], brickEnd=[11,0,16,4];
const iron=[10,8,14,12], soot=[14,11,16,16], brass=[14,8,16,10];
const red=[10,13,14,16], wool=[10,12,14,13];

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
  const parts=[
    block(-16,0,0,48,1,16,iron),
    block(-7,4,0,30,18,2,soot),
    block(-7,4,2,30,1,11,soot),
  ];
  // Three block-wide slabs and a continuous shelf over the arch.
  for(const x of [-16,0,16]){
    parts.push(
      block(x,1,0,16,3,16,stone,slab),
      block(x,28,0,16,4,15,wood,[8,4,16,7],endGrain),
    );
  }
  for(const x of [-15,23]){
    const left=x<0;
    for(const y of [4,12]){
      const pillar=block(x,y,0,8,8,13,[0,0,8,8],slab,[0,0,8,8]);
      pillar.faces[left?'east':'west'].uv=soot;
      parts.push(pillar);
    }
    parts.push(
      block(left?-16:22,4,13,10,4,1,stone),
      block(x,20,0,8,2,13,slab),
      block(left?-7:20,16,2,3,6,11,stone),
      block(left?-4:17,19,2,3,3,11,slab),
    );
  }
  for(const x of [-15,-6,3,13,22])parts.push(block(x,22,0,x===3?10:9,4,13,stone,slab));
  parts.push(
    block(5,19,13,6,7,1,stone),
    block(-15,26,0,46,2,14,[8,6,16,8],endGrain),
  );
  for(const x of [-12,24]){
    const left=x<0;
    parts.push(
      block(x+1,29,15,2,2,1,brass),
      block(x-1,26,15,6,3,1,wool),
      block(x,19,15,4,7,1,red),
      block(left?x+4:x-2,19,15,2,3,1,red),
      block(left?x+6:x-4,19,15,2,3,1,wool),
    );
  }
  // Two overlapping tongues of fire keep the flame pixels close to square.
  for(const z of [4,9])parts.push(block(-5,5,z,26,3,3,wood,wood,endGrain));
  parts.push(block(-5,7,12,26,1,1,iron));
  for(const x of [-5,0,5,10,15,20])parts.push(block(x,5,13,1,5,1,iron));
  const flame={texture:'#skin',uv:[0,8,10,16]};
  for(const [x,z,tip] of [[-5,6.75,21],[5,9.25,19]]){
    parts.push({from:[x,7,z],to:[x+16,tip,z],shade:false,light_emission:15,faces:{north:flame,south:flame}});
  }
  return parts;
}

function chimney(y){
  return [
    ...flue(y,14,2,stone,slab),
    ...flue(y+2,12,4,brick,brick,brickEnd),
    ...flue(y+6,12,4,[16,0,8,4],brick,brickEnd),
    ...flue(y+10,14,3,brick,brick,brickEnd),
    ...flue(y+13,16,2,stone,slab),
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
