import * as T from 'three';

// Eight pixels per frame. Masks break into smaller drifting flecks as
// the puff expands. Sprites always face the camera, even during a drag.
const masks=[
  [0,0,24,60,60,24,0,0],
  [0,24,60,126,126,124,56,0],
  [24,60,126,247,255,126,60,24],
  [12,30,123,238,119,63,54,4],
  [4,24,98,198,33,78,20,0],
  [0,16,2,64,8,2,0,0],
];
function frame(rows){
  const pixels=new Uint8Array(8*8*4);
  rows.forEach((row,y)=>{
    for(let x=0;x<8;x++){
      const light=225+((x*7+y*5)%4)*10;
      pixels.set([light,light,light,row&(1<<x)?255:0],(8*y+x)*4);
    }
  });
  const map=new T.DataTexture(pixels,8,8);
  map.needsUpdate=true;
  return map;
}
const frames=masks.map(frame);
function sprite(g,color){
  const p=new T.Sprite(new T.SpriteMaterial({map:frames[0],color,transparent:true,depthWrite:false}));
  g.add(p);
  return p;
}
export function heat(g,oven){
  const plumes=Array.from({length:oven?5:7},(_,i)=>sprite(g,oven?(i%2?0xa9a3a2:0x858183):0xfff9ef));
  const sparks=Array.from({length:5},(_,i)=>sprite(g,i%2?0xff8a15:0xffe26e));
  const glow=new T.PointLight(0xff741a,0,13,1);
  glow.position.set(0,oven?9:4,9);
  g.add(glow);
  return (time,progress)=>{
    const hot=progress>0&&progress<1;
    const pulse=.5+.3*Math.sin(time*8)+.2*Math.sin(time*13);
    glow.intensity=(oven&&hot?9:3)+pulse*2;
    plumes.forEach((p,i)=>{
      const a=(time/(oven?1.9:1.55)+i/plumes.length)%1;
      const x=2.6*Math.sin(i*17)+a*(1.9*Math.sin(time*1.6+i)+1);
      const h=oven?12:9;
      p.position.set(x,(oven?10:15.2)+h*a,oven?9+a*1.7:Math.cos(i*6.6)*2);
      p.scale.setScalar((1.5+3.1*a)*(hot?1.16:1));
      p.material.map=frames[Math.floor(a*frames.length)];
      p.material.opacity=Math.min(a*8,1)*(1-a*.7)*(hot?.91:.72);
    });
    sparks.forEach((p,i)=>{
      const a=(time*1.22+i*.2)%1;
      p.position.set(Math.sin(8*i)*3+Math.sin(a*4+i),3.7+a*4.3,8.4+a);
      p.scale.setScalar(.85-a*.45);
      p.material.opacity=(hot?1:.72)*(1-a);
    });
  };
}

export function flour(g){
  const flecks=Array.from({length:15},()=>sprite(g,0xffefbf));
  return t=>flecks.forEach((p,i)=>{
    const beat=i%3,age=(t-.16-.14*beat-.006*(i%5))/.16;
    p.visible=age>0&&age<1;
    if(!p.visible)return;
    p.scale.setScalar(.83*(1-age*.6));
    p.position.set(beat*2-2+Math.cos(i*9)*age*4,17+Math.sin(Math.PI*age)*(1.7+i%4),Math.sin(i*8)*age*3);
    p.material.opacity=1-age*.8;
  });
}
