// A spruce plank, a six-pixel woven runner and a strip for the place settings.
const sheet=`
7788887877888787
6556655565566555
5665546655655565
4333333433333333
8877888878777887
6565655655666555
5655566556555655
3433333334333333
bccccccccccccccb
cooodccxxccdoooc
cbdcccxddxcccdbc
cbdcccxddxcccdbc
cooodccxxccdoooc
abbbbbbbbbbbbbba
qqqqqpptfffhhfyy
ppppptttfhffhfow
`;
const tones=[
  '271912','382216','4a301e','593921','6d4527','80532e','936239','a97442','bd8953',
  '6a1e22','8d2425','b82b2b','da4035','e5aa54','ffe6b7','fff3d6','ded0b5','b29c81',
  'c88137','6e361e','ffbc3d','fff8a0',
];
const palette=Object.fromEntries([...'012345678abcdoxqptfhyw'].map((k,i)=>[k,'#'+tones[i]]));

function table(width,depth){
  const parts=[], dishes=[];
  const left=8-width/2, back=8-depth/2;
  function beam(list,x,y,z,w,h,d,face,top=face,end=face,bottom=top){
    const faces={};
    for(const dir of ['north','south','west','east','up','down']){
      const uv=dir==='up'?top:dir==='down'?bottom:['west','east'].includes(dir)?end:face;
      faces[dir]={texture:'#skin',uv};
    }
    list.push({from:[x,y,z],to:[x+w,y+h,z+d],faces});
  }
  const wood=[0,0,16,3], grain=[0,0,16,8], edge=[1,1,7,4], leg=[0,0,4,8];
  const timber=(...args)=>beam(parts,...args);
  const post=(x,z,w,h,d,y=0)=>timber(x,y,z,w,h,d,leg,edge,leg);
  // One runner passes over the planks and folds down at both ends.
  for(let x=left;x<left+width;x+=16){
    if(depth===32)for(const z of [-8,16])timber(x,13,z,16,2.5,8,wood,grain,[0,4,8,7]);
    for(const z of [0,11])timber(x,13,z,16,2.5,5,wood,[0,0,16,5],[0,4,5,7]);
    const inset=x===left ? .5 : 0, end=x===left+width-16 ? .5 : 0;
    timber(x+inset,13,5,16-inset-end,2.5,6,wood,grain);
    timber(x,15.5,5,16,.5,6,[0,13,16,14],[0,8,16,14],[0,8,1,14]);
  }
  for(const x of [left,left+width-.5]){
    timber(x,13,5,.5,2.5,6,[0,9,1,14],[0,8,1,14],[0,8,6,10]);
    timber(x,9,5,.5,4,6,[0,9,1,14],[0,8,1,14],[4,9,10,13]);
    timber(x,8,5,.5,1,6,[0,13,1,14],[0,8,1,14],[1,9,4,10]);
  }
  if(width===16){
    // A compact pedestal with a stepped foot.
    timber(2,0,2,12,2,12,wood,grain);
    timber(4,2,4,8,2,8,edge,grain);
    post(5.5,5.5,5,7,5,4);
    timber(4,11,4,8,2,8,edge,grain);
  }else if(depth===16){
    for(const x of [left+2,left+width-5])for(const z of [2,11])post(x,z,3,13,3);
    for(const z of [2,12])timber(left+5,10,z,width-10,3,2,edge,wood);
    for(const x of [left+2,left+width-4])timber(x,10,5,2,3,6,edge,wood);
  }else{
    // Two trestles joined by a low stretcher leave both long sides open.
    for(const x of [left+5,left+width-10]){
      timber(x,0,back+3,5,2,depth-6,edge,grain,wood);
      timber(x,2,back+6,5,2,depth-12,edge,grain,wood);
      for(const z of [back+8,back+depth-13])post(x,z,5,7,5,4);
      timber(x,11,back+4,5,2,depth-8,edge,grain,wood);
    }
    timber(left+10,2,6,width-20,3,4,wood,grain);
    for(const z of [back+2,back+depth-4])timber(left+2,10,z,width-4,3,2,wood,grain);
  }
  const cream=[0,14,5,15], china=[4,15,8,16], biscuit=[8,14,14,16];
  function setting(x,z,dir){
    const y=depth===16?16:15.5;
    const plate=(...args)=>beam(dishes,...args);
    plate(x-2,y,z-3,4,.5,6,china,cream);
    for(const dx of [-3,2])plate(x+dx,y,z-2,1,.5,4,china,cream);
    plate(x-2,y+.5,z-2,4,1,4,[8,14,10,15],biscuit);
    const cup=x+(dir>0?4:-7);
    plate(cup,y,z-1.5,3,3,3,[1,9,3,14],cream);
    plate(cup+.5,y+3,z-1,2,.1,2,[9,15,10,16]);
    plate(cup+(dir>0?3:-1),y+1,z-.5,1,1.5,1,[1,9,3,14]);
  }
  for(let x=left+8;x<left+width;x+=16){
    if(depth===16)setting(x-1,8,1);
    else{
      setting(x-1,back+6,1);
      setting(x+1,back+depth-6,-1);
    }
  }
  return {parts,dishes};
}

export function diningTables(emit){
  for(const [key,name,w,d] of [
    ['pedestal','Kawiarniany',1,1],
    ['dining','Jadalny',2,1],
    ['feast','Wigilijny',3,2],
  ]){
    const {parts,dishes}=table(w*16,d*16);
    const frame={center:[8,9,8],span:Math.hypot(w*16,d*16,16)};
    emit(key,name,sheet,parts,.47,palette,'table_',{dishes,size:w+' × '+d,frame,top:d===1?16:15.5});
  }
}
