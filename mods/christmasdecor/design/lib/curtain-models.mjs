// One half of the drape, mirrored at the centre seam. Rows 14–15 are the rod.
const weave = `
23215421145321 aa
34326532256432 bc
33215421145321 a9
34325421145321 89
33315421145322 aa
34325521145321 cb
33315421145321 a9
33315421145321 89
34325421145321 aa
33315521145321 bc
33325421145322 a9
34315421145321 89
baa9cb988bbaa9 aa
22104310034210 cb
deefedeeffeede 98
deddedeeddedef 88
`;
const colours=[
  ['cranberry','Żurawinowe','570f1d 78151f 96212b b72a2c d93a32 ef5340 f56750'],
  ['spruce','Świerkowe','0b2a25 153d30 1b503b 246949 328157 49a065 63ad73'],
  ['midnight','Granatowe','111a36 19294b 223b66 2c5082 396497 4b7fb6 5a8bb5'],
  ['cream','Kremowe','796147 987e5b b29972 cdb48c e7d1a5 f9e8c2 fff2dc']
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
  // Both faces of each window tile use the game's own glass at runtime.
  const window=[];
  for(const x of [-8,8])for(const y of [-4,12]){
    const face={uv:[0,0,16,16],texture:'#glass'};
    window.push({from:[x,y,6],to:[x+16,y+16,6.5],faces:{north:face,south:face}});
  }
  const closed=panels(box,false), opened=panels(box,true);
  for(const [key,colour,tones] of colours){
    const ramp=tones+' 55331e 73411c a26224 d99637 f5bf56 ffe8a6 412716 634025 895b33';
    const palette=Object.fromEntries(ramp.split(' ').map((hex,i)=>[i.toString(16),'#'+hex]));
    emit(key,'Zasłony',weave,closed,.12,palette,'curtain_',{colour,swatch:palette[4],size:'curtain',opened,window});
  }
}
