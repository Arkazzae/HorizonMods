// The two arrangements use the same fir, ribbon and brass palette.
// Keep each atlas self-contained for the gallery's single-model downloads.
const palette={
  0:'#0b2a25',1:'#103e2d',2:'#195238',3:'#266e42',4:'#38884b',5:'#61a653',
  a:'#621425',b:'#8e1925',c:'#b4252e',d:'#d53732',e:'#ef5038',f:'#ff8055',
  g:'#82431f',h:'#bc7423',i:'#eda331',j:'#ffda66',k:'#fff0a4',
  w:'#fffbd1',o:'#ff8224',t:'#3c2427'
};
const fir=[
  '23423432','35223453','24234232','32345213',
  '13233124','23412332','32123341','21312231',
];
const ribbon=[
  'eddcceec','decceedb','cdebddcb','bddccdba',
  'bcddbcba','acdeccba','bbdeccbd','acdccbcd',
];
const wax=[
  'feeffefe','dfeebede','ddedccde','ccfdcdcd',
  'cdedcccd','ccddbbcc','bcdbbccb','abbbabbb',
];
function atlas(red){
  return [...fir.map((row,i)=>row+red[i]),
    'ijkiedcbefeetooo','jhihcbacfdefokjo','iihgbdcbefdfojwo','hgggacbaefeeojko',
    '3423243412323421','2314322341232313','1223213133221221','0101121212110101',
  ].join('\n');
}

// Coordinates are in sixteenths of a block. Keep texture regions separate
// when a branch changes length or a candle changes height.
function block(x,y,z,w,h,d,side,top=side,end=side){
  const faces={};
  for(const name of ['north','south','west','east','up','down']){
    const uv=name==='up'||name==='down'?top:name==='west'||name==='east'?end:side;
    faces[name]={texture:'#skin',uv};
  }
  return {from:[x,y,z],to:[x+w,y+h,z+d],faces};
}
const brass=[0,8,4,12],berry=[4,8,6,10],wick=[12,8,13,9];
function branch(x,y,z,w,h,d){
  const u=(x+y)%3,v=(z+y)%3;
  const needles=[u,v,Math.min(8,u+w),Math.min(8,v+h)];
  const tips=[0,12,Math.min(w,16),16];
  return block(x,y,z,w,h,d,needles,tips,[u,12,u+d,16]);
}

function wreath(){
  const ring=[
    branch(5,12,0,6,3,3),branch(5,1,0,6,3,3),
    ...[1,11].flatMap(x=>[
      branch(x,5,0,4,6,3),
      branch(x===1?2:11,3,0,3,2,3),branch(x===1?2:11,11,0,3,2,3),
    ]),
  ];
  for(const x of [5,10]){
    ring.push(branch(x,10,0,1,2,3),branch(x,4,0,1,2,3));
  }
  ring.push(branch(6,11,0,4,1,3),branch(6,4,0,4,1,3));
  // Stagger the outer tips and the raised tufts, leaving the center open.
  for(const [x,y,w,h] of [
    [4,13,1,1],[11,13,1,1],[0,7,1,2],[15,7,1,2],[4,2,1,1],[11,2,1,1],
  ])ring.push(branch(x,y,0,w,h,2));
  for(const [x,y,w,h] of [
    [4,11,3,3],[8,12,3,3],[10,10,4,2],[12,6,3,3],
    [10,4,3,2],[3,4,3,2],[1,6,3,3],[2,9,3,2],
  ])ring.push(branch(x,y,3,w,h,1));
  for(const [x,y,z] of [[5,12,4],[6,11,4],[12,10,4],[13,11,4],[2,7,4],[3,6,4]]){
    ring.push(block(x,y,z,1,1,1,berry));
  }
  for(const [x,y,z] of [[8,13,4],[3,10,4],[13,7,4]])ring.push(block(x,y,z,1,1,1,brass));
  const bow=[
    block(5,1,3,2,2,1,[10,4,12,6]),block(9,1,3,2,2,1,[12,4,14,6]),
    block(4,0,3,2,1,1,[9,6,11,7]),block(10,0,3,2,1,1,[13,6,15,7]),
    block(3,2,4,3,4,2,[8,0,11,4]),block(6,3,4,1,2,2,[10,1,11,3]),
    block(10,2,4,3,4,2,[11,0,8,4]),block(9,3,4,1,2,2,[11,1,10,3]),
    block(7,3,4,2,2,3,brass),
  ];
  return {base:ring,details:bow};
}

function candles(){
  const base=[
    branch(4,0,1,8,3,4),branch(4,0,11,8,3,4),
    branch(1,0,5,4,3,6),branch(11,0,5,4,3,6),
    branch(0,1,7,1,2,3),branch(15,1,7,1,2,3),
  ];
  for(const x of [2,12])for(const z of [3,11])base.push(branch(x,0,z,2,3,2));
  for(const x of [5,9]){
    base.push(branch(x,1,0,2,2,1),branch(x,1,15,2,2,1));
  }
  for(const [x,z] of [[0,7],[14,7],[7,1],[7,12]])base.push(branch(x,3,z,2,1,3));
  for(const [x,z] of [[1,5],[13,10],[5,14],[9,0]])base.push(branch(x,3,z,2,1,2));
  for(const [x,z] of [[7,14],[8,13],[1,7],[14,8],[7,2],[8,1]]){
    base.push(block(x,4,z,1,1,1,berry));
  }
  for(const [x,z] of [[4,14],[11,14],[2,4],[13,4]])base.push(block(x,3,z,1,1,1,brass));
  const details=[],flames=[];
  // Two-pixel tapers with a pale rim, a dark wick and a tiny glowing
  // ember. The moving part of the flame is a particle, not a solid block.
  for(const [x,z,height,u] of [[5,5,8,8],[11,5,6,12],[5,11,4,10],[11,11,5,8]]){
    const y=4+height;
    base.push(
      block(x-1.5,3,z-1.5,3,1,3,[0,9,3,10],[0,8,3,11]),
      block(x-1,4,z-1,2,height,2,[u,0,u+2,height],[8,8,10,10],[14,0,16,height]),
      block(x-.375,y,z-.375,.75,.75,.75,wick),
    );
    flames.push({x,y:y+.75,z});
    const ember=block(x-.375,y+.75,z-.375,.75,.5,.75,[13,9,14,10],[14,9,15,10]);
    details.push({...ember,light_emission:15,shade:false});
  }
  return {base,details,flames};
}

export function adventModels(emit){
  for(const [prefix,key,name,parts,red,pitch] of [
    ['advent_','candles','Świecznik adwentowy',candles(),wax,.42],
    ['simple_','wreath','Wieniec świąteczny',wreath(),ribbon,.12],
  ]){
    const {base,details,flames}=parts;
    emit(key,name,atlas(red),[...base,...details],pitch,palette,prefix,{base,flames});
  }
}
