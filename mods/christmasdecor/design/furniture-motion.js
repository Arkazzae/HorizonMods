// The exported JSON stays still. Pose its actual faces and add preview props
// in the same model coordinates as the furniture, so dragging still works.
const reducedMotion=matchMedia('(prefers-reduced-motion: reduce)');
const unitCube=/*CUBE*/;
const mug=/*MUG*/;
const paints=new Map(Object.entries(/*MATERIALS*/));
function material(key,skin) {
  if(!key)return skin;
  if(!paints.has(key)){
    const rgb=key.match(/../g).map(ch=>parseInt(ch,16));
    paints.set(key,Array(256).fill(rgb));
  }
  return paints.get(key);
}
function moveFaces(faces,transform){
  return faces.map(([q,light,uv])=>[
    [...transform(q[0],q[1],q[2]),...transform(q[3],q[4],q[5]),...transform(q[6],q[7],q[8])],
    light,uv,
  ]);
}

const player=/*PLAYER*/;
const skinViews=new Set();
let currentIndex=-1,skinRevision=0;
async function loadSkin(src,name){
  const revision=++skinRevision;
  const image=new Image();
  image.src=src;
  await image.decode();
  if(revision!==skinRevision)return;
  if(image.width!==64 || image.height!==64)throw Error('Użyj skina PNG 64 × 64.');
  const tile=document.createElement('canvas');
  tile.width=tile.height=64;
  const ctx=tile.getContext('2d');
  ctx.drawImage(image,0,0);
  const bytes=ctx.getImageData(0,0,64,64).data;
  for(const [partName,part] of Object.entries(player.parts)){
    const [ox,oy]={head:[32,0],body:[0,16],rightArm:[0,16],rightLeg:[0,16],leftArm:[16,0],leftLeg:[-16,0]}[partName];
    part.overlay=false;
    part.faces.forEach(([u,v,w,h],i)=>{
      const base=[],outer=[];
      for(let y=0;y<h;y++)for(let x=0;x<w;x++){
        const pos=((v+y)*64+u+x)*4, top=pos+(oy*64+ox)*4;
        base[y*16+x]=bytes.subarray(pos,pos+3);
        if(bytes[top+3]>=128){
          outer[y*16+x]=bytes.subarray(top,top+3);
          part.overlay=true;
        }
      }
      paints.set(partName+i,base);
      paints.set(partName+'coat'+i,outer);
    });
  }
  const data=src.startsWith('blob:')?tile.toDataURL():src;
  ctx.clearRect(0,0,64,64);
  ctx.imageSmoothingEnabled=false;
  ctx.drawImage(image,8,8,8,8,0,0,64,64);
  ctx.drawImage(image,40,8,8,8,0,0,64,64);
  const face=document.querySelector('#avatar');
  face.src=tile.toDataURL();
  face.alt=name;
  const link=document.querySelector('#save-skin');
  link.href=data;
  link.download=name+'.png';
  document.querySelector('#skin-name').textContent=name;
  skinViews.forEach(refresh=>refresh());
}
function randomSkin(){
  const n=player.skins.length;
  currentIndex=currentIndex<0 ? Math.floor(Math.random()*n) : (currentIndex+1+Math.floor(Math.random()*(n-1)))%n;
  const {name,png}=player.skins[currentIndex];
  return loadSkin('data:image/png;base64,'+png,name);
}
document.querySelector('#shuffle').onclick=randomSkin;
document.querySelector('#upload').onclick=()=>document.querySelector('#skin-file').click();
document.querySelector('#skin-file').onchange=async e=>{
  const file=e.target.files[0];
  if(!file)return;
  const src=URL.createObjectURL(file);
  try{
    await loadSkin(src,file.name.replace(/\.png$/i,''));
    currentIndex=-1;
  }catch{
    document.querySelector('#skin-name').textContent='Wybierz PNG 64 × 64';
  }finally{
    e.target.value='';
    URL.revokeObjectURL(src);
  }
};

// Six rigid player parts. Local origin is the hip, rotations are at the
// shoulders, hips and base of the neck. Each leg stays one straight piece.
function playerPose(cx,sy,cz,t,sleeping=false){
  const faces=[],scale=(sleeping ? .84 : 1)*(1-(1-t)**3);
  const lift=4*t*(1-t);
  function limb(name,x,y,z,pivotY,pitch=0,yaw=0) {
    const {w,h,d,faces:uv}=player.parts[name];
    const c=Math.cos(pitch),s=Math.sin(pitch),a=Math.cos(yaw),b=Math.sin(yaw);
    for(const overlay of player.parts[name].overlay ? [false,true] : [false]){
      const extra=overlay?(name==='head'?1:.5):0;
      const mesh=unitCube.map((q,i)=>[q,0,[name+(overlay?'coat':'')+i,0,0,uv[i][2],uv[i][3]]]);
      faces.push(...moveFaces(mesh,(u,v,r)=>{
        const dx=(u-.5)*(w+extra), dy=v*h-pivotY+(v-.5)*extra, dz=(r-.5)*(d+extra);
        const forward=dy*s+dz*c;
        const X=x+dx*a+forward*b, Y=y+dy*c-dz*s, Z=z-dx*b+forward*a;
        if(sleeping)return [cx+X*scale,sy+(Z+(name==='head'?1.5:0))*scale+lift,cz-Y*scale];
        return [cx+X*scale,sy+(Y+3.1)*scale+lift,cz+Z*scale];
      }));
    }
  }
  limb('body',0,0,0,0);
  limb('head',0,12,0,0,sleeping?0:.05,sleeping?0:-.18*t);
  for(const [side,sign] of [['right',-1],['left',1]]){
    limb(side+'Arm',sign*6,10,0,10,sleeping?0:-.52*t);
    limb(side+'Leg',sign*2,0,0,12,sleeping?0:-1.4*t,sleeping?0:sign*.19*t);
  }
  return faces;
}

function pose(id,quads,t){
  if(!t)return quads;
  const parts=[];
  for(let i=0;i<quads.length;i+=6)parts.push(quads.slice(i,i+6));
  const props=[];
  const timber='856036',edge='a97b46',dark='372418',gold='f5b946';
  const red='b93631',green='366b50',cream='ffeac5',blue='41567a';
  function block(x,y,z,w,h,d,colour,lit=false) {
    for(const face of unitCube){
      const q=face.map((v,i)=>[x,y,z][i%3]+v*[w,h,d][i%3]);
      props.push([q,lit,[colour,0,0,1,1]]);
    }
  }
  function move(indices,fn){
    for(const i of indices)parts[i]=moveFaces(parts[i],fn);
  }
  const slide=(indices,distance)=>move(indices,(x,y,z)=>[x,y,z+distance*t]);

  function visitor(cx,sy,cz){
    props.push(...playerPose(cx,sy,cz,t));
  }

  if(id?.endsWith('_floor_cushion'))visitor(8,5,8);
  switch(id){
    case 'spruce_chair':visitor(8,9,8);break;
    case 'spruce_stool':visitor(8,10,8);break;
    case 'spruce_bench':visitor(2,9,8);break;
    case 'spruce_armchair':visitor(8,10.5,11);break;
    case 'spruce_sofa':visitor(8,11,10);break;
    case 'rocking_chair':visitor(8,10,10);break;
    case 'winter_rug_small':case 'winter_rug_square':case 'winter_rug':visitor(8,1,6);break;
    case 'spruce_trunk':{
      const a=1.38*t, c=Math.cos(a), s=Math.sin(a);
      move([1,2,4,5,6],(x,y,z)=>[x,9+(y-9)*c+(z-2)*s,2+(z-2)*c-(y-9)*s]);
      block(1,9,3,14,.04,10,dark);
      block(2,9.05,5,6,.12,4,red);
      block(9,9.05,4,4,.12,7,green);
      block(2,9.18,7,6,.05,1,cream);
      break;
    }
    case 'spruce_wardrobe':{
      // The closed model combines each door and its half of the carcass.
      // Split out the door face and hinge it at the outer edge.
      block(1,2,5,14,16,1,dark);
      for(const x of [1,14])block(x,2,6,1,16,5,timber);
      block(2,6,6,12,1,5,edge);
      for(const x of [3,9]){
        block(x,8,7,4,7,3,x===3?red:green);
        block(x-.5,12,7,5,3,2,x===3?red:green);
        block(x,9,10,4,1,.1,cream);
        block(x,3,7,4,2,3,blue);
      }
      for(const i of [2,3]){
        const hinge=i===2?1:15, a=(i===2?1:-1)*t*1.35;
        parts[i]=parts[i].filter(([q])=>q[2]===12 && q[5]===12 && q[8]===12);
        const first=props.length;
        block(i===2?1:8,2,11,7,16,.99,timber);
        parts[i].push(...props.splice(first));
        move([i,i+2],(x,y,z)=>[
          hinge+(x-hinge)*Math.cos(a)-(z-12)*Math.sin(a),y,
          12+(x-hinge)*Math.sin(a)+(z-12)*Math.cos(a),
        ]);
      }
      break;
    }
    case 'spruce_cabinet':{
      slide([4,5],6);
      const z=12+6*t;
      block(2,7.3,12,12,.5,6*t,dark);
      for(const x of [2,13])block(x,7.5,12,1,3.5,6*t,timber);
      block(3,8,z-3*t,5,1,2*t,cream);
      block(9,8,z-4*t,3,2,3*t,red);
      break;
    }
    case 'spruce_floor_lamp':
      for(const i of [6,7,8,9])parts[i]=parts[i].map(([q,,uv])=>[q,t>.35,uv]);
      break;
    case 'spruce_table':{
      const size=.55*t;
      props.push(...moveFaces(mug,(x,y,z)=>[8+(x-8)*size,16+y*size+14*t*(1-t),8+(z-8)*size]));
      break;
    }
    case 'spruce_shelf':
      for(let i=0;i<3;i++){
        const h=[6,8,7][i], y=14+12*t*(1-t);
        block(5+2*i,y,2,2,h*t,4,[red,green,blue][i]);
        block(5+2*i,y+(h-2)*t,6,2,.6*t,.05,gold);
      }
      break;
    case 'spruce_desk':{
      // Fold the drawing back to reveal the work grid.
      const a=t*Math.PI*.72;
      move([8,9],(x,y,z)=>[x,15+(y-15)*Math.cos(a)+(z-4)*Math.sin(a),4+(z-4)*Math.cos(a)-(y-15)*Math.sin(a)]);
      block(4,15,4,8,.08,8,dark);
      for(let i=0;i<3;i++)for(let j=0;j<3;j++)
        block(4.5+i*2.5,15.08,4.5+j*2.5,2,.05,2,edge);
      break;
    }
    case 'spruce_bed':{
      move([24,25,26,27,28],(x,y,z)=>[x,y+(y>9?4.4:0)*t,z]);
      props.push(...playerPose(8,13.3,11.8,t,true));
      const y=15;
      for(const [x,dy] of [[11,2],[15,7]]){
        const size=.75*t;
        for(const [row,col,w] of [[0,0,5],[1,1,1],[2,2,1],[3,3,1],[4,0,5]]){
          block(x+col*size,y+dy*t+row*size,0,w*size,size,.35,cream,true);
        }
      }
      break;
    }
  }
  return parts.flat().concat(props);
}

// Small camera-facing sparks stand in for the game's particle provider.
// Use depth-tested quads so nearer candles can hide the ones behind them.
const candleTiles=[
  ['..o..','..y..','.oyo.','.ywy.','oywyo','.oyo.'],
  ['...o.','..oo.','..yo.','.ywy.','oywyo','.oyo.'],
  ['.....','..o..','.oyo.','oyyyo','oywyo','.oyo.'],
  ['.o...','.yo..','.oyo.','oywy.','oywyo','.oyo.'],
].map(rows=>{
  const colors={o:[248,100,26],y:[255,200,45],w:[255,252,205]};
  return rows.flatMap(row=>[...row.padEnd(16,'.')].map(k=>colors[k]));
});
function adventPose({fixed,flames},quads,t,yaw,pitch,now){
  const base=quads.slice(0,fixed);
  if(!t)return base;
  const details=quads.slice(fixed);
  if(!flames)return base.concat(moveFaces(details,(x,y,z)=>[8+(x-8)*t,4+(y-4)*t,4+(z-4)*t]));
  const count=details.length/flames.length;
  const c=Math.cos(yaw),s=Math.sin(yaw),a=Math.cos(pitch),b=Math.sin(pitch);
  for(const [i,{x,y,z}] of flames.entries()){
    const f=Math.max(0,Math.min(1,(flames.length+1)*t-i));
    if(!f)continue;
    base.push(...moveFaces(details.slice(i*count,(i+1)*count),
      (a,b,c)=>[x+(a-x)*f,y+(b-y)*f,z+(c-z)*f]));
    const tile=(Math.floor(now/(130+i*12))+i)%candleTiles.length;
    const corner=(u,v)=>[x+(c*u+s*b*v)*f,y+(1.1+a*v)*f,z+(s*u-c*b*v)*f];
    base.push([[...corner(-.85,1),...corner(.85,1),...corner(-.85,-1)],1,[tile+1,0,0,5,6]]);
  }
  return base;
}

// The three views share a single fire. Smoke is a preview particle, never part of a block.
function paintHearth(canvas,quads,pixels,hearth,yaw,elevation,on,now){
  const {fire,stack,frames,base,height}=hearth;
  if(fire&&!on)quads=hearth.coldQuads;
  // Keep the 48 × 16 base in view when the stack shifts the camera up.
  const reach=(height/2+3)*Math.cos(elevation)+Math.hypot(24,8)*Math.abs(Math.sin(elevation));
  const span=fire?(stack?Math.max(57,1.8*reach):53):27;
  const fixed={center:[8,base+height/2+(stack?3:0),8],span};
  const faces=[], colours=[pixels];
  if(on && fire){
    for(const phase of [0,2]){
      const frame=frames[(Math.floor(now/140)+phase)%frames.length], tile=pixels.slice();
      frame.forEach((v,i)=>tile[128+Math.floor(i/10)*16+i%10]=v&&material(v.slice(1))[0]);
      colours.push(tile);
    }
  }
  for(const [q,lit,uv] of quads){
    if(!lit)faces.push([q,0,uv]);
    else if(on)faces.push([q,1,[q[2]<9?1:2,...uv.slice(1)]]);
  }
  renderModel(canvas,faces,yaw,elevation,k=>colours[k],false,false,fixed);
  if(on&&stack)drawSmoke(canvas,base+height-fixed.center[1],span,yaw,elevation,now);
  if(!on||!fire)return;
  // Occlude the flame with the mantel and back wall before blurring the glow.
  const mask=document.createElement('canvas'),black=Array(256).fill([0,0,0]);
  mask.width=mask.height=canvas.width;
  renderModel(mask,faces,yaw,elevation,k=>k===1||k===2?colours[k]:black,false,false,fixed);
  const ctx=canvas.getContext('2d');
  ctx.save();
  ctx.globalCompositeOperation='lighter';
  ctx.globalAlpha=.45;
  ctx.filter='blur(18px)';
  ctx.drawImage(mask,0,0);
  ctx.restore();
}


// Smoke drifts up from the open flue.
function drawSmoke(canvas,mouth,span,yaw,pitch,now){
  if(pitch<-.7)return;
  const ctx=canvas.getContext('2d'), mid=canvas.width/2, scale=canvas.width*.88/span;
  const puff=['..##..','.####.','######','#####.','.#####','..##..'];
  ctx.save();
  for(let i=0;i<4;i++){
    const u=(now/2450+i/4)%1;
    const drift=u*u*4+Math.sin(7*u+i)*.55;
    const x=mid+drift*Math.cos(yaw)*scale;
    const y=mid-((mouth+1+u*10)*Math.cos(pitch)+drift*Math.sin(yaw)*Math.sin(pitch))*scale;
    const size=Math.max(1,Math.round((.25+u*.72)*scale));
    ctx.globalAlpha=Math.min(1,8*u)*(1-u)*.58;
    for(const [j,row] of puff.entries()){
      ctx.fillStyle=j<3?'#d7d8d1':'#a8b1b1';
      const left=row.indexOf('#'),width=row.lastIndexOf('#')-left+1;
      ctx.fillRect(Math.round(x)+(left-3)*size,Math.round(y)+(j-3)*size,width*size,size);
    }
  }
  ctx.restore();
}

// The body pivots at the hanger. The clapper lags behind on its own hinge.
function bellPose(quads,bell,t){
  if(!t)return quads;
  const phase=6*Math.PI*t, decay=(1-t)**2;
  const shell=.37*Math.sin(phase)*decay;
  const striker=-.37*Math.sin(phase*1.35)*decay;
  function hinge(parts,y0,angle){
    const c=Math.cos(angle),s=Math.sin(angle);
    return moveFaces(parts,(x,y,z)=>[8+(x-8)*c-(y-y0)*s,y0+(x-8)*s+(y-y0)*c,z]);
  }
  const moving=hinge(quads.slice(bell.strikerStart),10,striker);
  return hinge(quads.slice(0,bell.strikerStart).concat(moving),16,shell);
}

// One short impact, followed by the more subdued return strike.
let bellAudio;
function ringBell(hz){
  if(!window.AudioContext)return;
  bellAudio??=new AudioContext();
  if(bellAudio.state==='suspended')bellAudio.resume();
  for(const [delay,strength] of [[.085,1],[.28,.44]]){
    const at=bellAudio.currentTime+delay;
    for(const [ratio,level,tail] of [[1,.09,1.35],[2.67,.032,.64],[4.12,.016,.32],[5.41,.008,.13]]){
      const tone=bellAudio.createOscillator(),amp=bellAudio.createGain();
      tone.frequency.value=hz*ratio;
      amp.gain.setValueAtTime(0,at);
      amp.gain.linearRampToValueAtTime(level*strength,at+.003);
      amp.gain.exponentialRampToValueAtTime(.00001,at+tail);
      tone.connect(amp).connect(bellAudio.destination);
      tone.start(at);
      tone.stop(at+tail);
    }
  }
}
