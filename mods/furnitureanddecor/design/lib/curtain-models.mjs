// One half of the drape, mirrored at the centre seam. Rows 14–15 are the rod.
// The folds run straight down, since the cloth is longer than its drawing.
const weave = `
12104310034210 aa
23215421145321 bc
23215421145321 a9
23215421145321 89
23215421145321 aa
23215421145321 cb
23215421145321 a9
23214421144321 89
23214421144321 aa
23214421144321 bc
23215421145321 a9
23215421145321 89
a99ababaaba99a aa
12104310034210 cb
deefedeeffeede 98
deddedeeddedef 88
`;
const colours=[
  ['cranberry','5a0f10 6b1213 851a1a 9a2421 ac2922 bb3932 c8463c'],
  ['spruce','16281a 1c3020 294a2c 315737 38623a 45744a 558a52'],
  ['midnight','141c42 1a2454 202b61 27357a 2c3b85 3a4da5 455abe'],
  ['cream','9d8456 b39a6c c4ad80 d3bf94 e2d0a6 efe1c0 f7edd3']
];

// Keep the same topology in both poses so every fold can slide along the rod.
function panels(box,open){
  const parts=[];
  function fitting(...dimensions){
    const part=box(...dimensions,[0,0]);
    for(const face of Object.values(part.faces))face.uv=[14,0,16,4];
    return part;
  }
  for(const x of [-8,8]){
    const rod=box(x,29,7,16,2,2,[0,14]);
    for(const face of Object.values(rod.faces))face.uv=[0,14,14,16];
    parts.push(rod);
  }
  for(const x of [-10,24])parts.push(fitting(x,28.5,6.5,2,3,3));
  for(const sign of [-1,1]){
    let edge=sign<0 ? -8 : 24;
    for(let i=0;i<7;i++){
      const width=open ? .75 : (i===0||i===6 ? 3 : 2);
      const x=sign<0 ? edge : edge-width;
      edge-=sign*width;
      const ridge=i%2===0;
      const front=9+(ridge?(open?2:1):0);
      const back=8-(!ridge&&open?1:0);
      const cloth=box(x,-4,back,width,14,front-back,[2*i,0],[Math.min(11,2*i),3],[0,0]);
      cloth.to[1]=28;
      for(const side of ['north','south']){
        const u=2*i;
        cloth.faces[side].uv=sign<0?[u,0,u+2,14]:[u+2,0,u,14];
      }
      for(const side of ['east','west'])cloth.faces[side].uv=[i*2,0,i*2+1,14];
      parts.push(cloth);
      if(ridge){
        const w=open ? .65 : 1;
        parts.push(fitting(x+(width-w)/2,28,6.5,w,4,3.5));
      }
    }
  }
  return parts;
}
export function curtains(box,emit){
  const closed=panels(box,false), opened=panels(box,true);
  for(const [key,tones] of colours){
    const ramp=tones+' 5a3a10 8a5a16 cc8e27 f5cc27 ffe048 fffd90 3a2411 492f17 5e4124';
    const palette=Object.fromEntries(ramp.split(' ').map((hex,i)=>[i.toString(16),'#'+hex]));
    emit('curtain_'+key,weave,closed,palette,{opened});
  }
}
