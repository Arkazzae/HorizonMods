// The furniture in two rooms and one piece at a time. `#{"item":"mirror","yaw":30}` opens one of them,
// `#{"room":"living"}` a room.
const [across,down]=DATA.tiles.size;
const FACES={
  south:{n:[0,0,1],at:(f,t)=>[[f[0],t[1],t[2]],[t[0],t[1],t[2]],[t[0],f[1],t[2]],[f[0],f[1],t[2]]]},
  north:{n:[0,0,-1],at:(f,t)=>[[t[0],t[1],f[2]],[f[0],t[1],f[2]],[f[0],f[1],f[2]],[t[0],f[1],f[2]]]},
  east:{n:[1,0,0],at:(f,t)=>[[t[0],t[1],t[2]],[t[0],t[1],f[2]],[t[0],f[1],f[2]],[t[0],f[1],t[2]]]},
  west:{n:[-1,0,0],at:(f,t)=>[[f[0],t[1],f[2]],[f[0],t[1],t[2]],[f[0],f[1],t[2]],[f[0],f[1],f[2]]]},
  up:{n:[0,1,0],at:(f,t)=>[[f[0],t[1],f[2]],[t[0],t[1],f[2]],[t[0],t[1],t[2]],[f[0],t[1],t[2]]]},
  down:{n:[0,-1,0],at:(f,t)=>[[f[0],f[1],t[2]],[t[0],f[1],t[2]],[t[0],f[1],f[2]],[f[0],f[1],f[2]]]},
};
const turned=([x,y,z],turn,c=8)=>{
  const [s,k]=[[0,1],[-1,0],[0,-1],[1,0]][turn];
  return [c+(x-c)*k+(z-c)*s,y,c-(x-c)*s+(z-c)*k];
};
const twist=(p,{axis,angle,x=0,y=0,z=0,origin})=>{
  const q=[...p];
  for(const [i,j,turn] of axis?[[...{x:[1,2],y:[2,0],z:[0,1]}[axis],angle]]:[[1,2,x],[2,0,y],[0,1,z]]){
    const [s,c]=[Math.sin(turn*RAD),Math.cos(turn*RAD)],[a,b]=[q[i]-origin[i],q[j]-origin[j]];
    q[i]=origin[i]+a*c-b*s;q[j]=origin[j]+a*s+b*c;
  }
  return q;
};
/** Adds boxes to `out`. `turn` counts quarter turns from south through west, `light` colours a point. */
function bake(out,elements,{at=[0,0,0],turn=0,light=()=>[1,1,1]}={}){
  for(const e of elements)for(const [side,{texture,uv,turn:quarter=0}] of Object.entries(e.faces)){
    // Things on show carry a matrix and a move of their own.
    const [matrix,move]=e.after??[],after=(v,far=1)=>matrix?matrix.map((row,j)=>row.reduce((sum,m,k)=>sum+m*v[k],far*move[j])):v;
    const straight=after(e.rotation?twist(FACES[side].n,{...e.rotation,origin:[0,0,0]}):FACES[side].n,0),length=Math.hypot(...straight);
    const i=DATA.tiles.at[texture],n=turned(straight.map(v=>v/length),turn,0);
    const shade=e.shade===false?1:n[1]>.5?1:n[1]<-.5?.5:Math.abs(n[2])>.5?.8:.6;
    const map=(u,v)=>[(i%across*16+u)/(across*16),((i/across|0)*16+v)/(down*16)],pad=.06;
    const [a,b]=[Math.sign(uv[2]-uv[0])*pad,Math.sign(uv[3]-uv[1])*pad],[l,t,r,m]=[uv[0]+a,uv[1]+b,uv[2]-a,uv[3]-b];
    const uvs=[map(l,t),map(r,t),map(r,m),map(l,m)];
    FACES[side].at(e.from,e.to).forEach((corner,k)=>{
      const p=turned(after(e.rotation?twist(corner,e.rotation):corner),turn).map((v,j)=>v+at[j]*16);
      const tint=e.light_emission?[1,1,1]:light(p,n).map(c=>c*shade);
      out.push(...p,...n,...uvs[(k+quarter*3)%4],...tint,1,0,0,0,0);
    });
  }
  return out;
}
/** A model with the flames that the game adds over burning wicks. */
const burning=elements=>[...elements,...elements.filter(e=>e.light_emission===15&&e.rotation?.angle===45&&Object.values(e.faces)[0].texture.endsWith('candle_lit')).flatMap(e=>{
  const tip=[(e.from[0]+e.to[0])/2,e.to[1]-.6,e.from[2]];
  return DATA.flame.map(f=>({...f,from:f.from.map((v,i)=>v+tip[i]),to:f.to.map((v,i)=>v+tip[i]),rotation:{...f.rotation,origin:tip}}));
})];

// A room lists its pieces as [id, x, y, z, quarter turns, second state]. The floor and the walls are
// blocks of the game, `window` is the gap in the back wall as [left, right, bottom, top].
const ROOMS={
  living:{name:'Salon',floor:()=>'oak_planks',wall:()=>'calcite',window:[7,9,1,2],
    lamps:[[2,.8,1],[1,3,.6],[6.5,3,.6],[5.5,1.7,5.5],[9.5,1.8,3.5]],
    pieces:[
      ['brick_fireplace',2,0,0],['mantel_clock',2,2,0],['candelabra',1,2,0],['snow_globe',3,2,0],['simple_wreath',2,3,0],
      ['tree_large',5,1,1],['gift_vanilla',7,0,2],['stocking_diamond',4,1,0],
      ['curtain_cranberry',8,1,0,0,1],['spruce_bench',8,0,0],['china_cabinet',10,0,0,0,1],['table_lamp',11,2,0],['grandfather_clock',0,0,6,3],['wall_sconce',6,2,0],
      ['carpentry_table',0,0,1,3],['painting_fox',0,2,1,3],['spruce_sofa',0,0,3,3],['advent_calendar',0,2,2,3,1],['wall_clock',0,2,4,3],
      ['spruce_cabinet',0,0,5,3],['gramophone',0,1,5,3,1],
      ['fir_garland',2,1,1,0,1],['trophy_board',4,2,0,0,1],['flower_box',7,1,-1,0,1],['flower_box',9,1,-1,0,1],
      ['winter_rug',3,0,4],['spruce_armchair',5,0,4,1],['red_floor_cushion',2,0,4],['spruce_floor_lamp',0,0,0],['gift_fir',7,0,1],
      ['table_feast',9,0,3,0,1],['advent_candles',9,1,3],['spruce_chair',8,0,1],['spruce_chair',10,0,1],['spruce_stool',8,0,5],['spruce_stool',10,0,5],
    ]},
  kitchen:{name:'Kuchnia',floor:(x,z)=>(x+z)%2?'smooth_stone':'polished_andesite',wall:y=>y===1?'quartz_bricks':'calcite',window:[5,6,1,2],
    lamps:[[2.5,.6,1],[5.5,2.5,1.5],[4,1.5,4],[8.5,2.4,3.5]],
    guests:[['table',2,0,0],['stove',3,0,0]],
    pieces:[
      ['kitchen_corner',0,0,0],['kitchen_counter',1,0,0],['kitchen_drawers',4,0,0],['kitchen_sink',5,0,0],['kitchen_shelves',6,0,0,0,1],['ice_box',7,0,0],
      ['kitchen_drawers',0,0,1,3],['kitchen_counter',0,0,2,3],
      ['wall_cupboard',0,2,0],['wall_cupboard',1,2,0],['spice_rack',2,2,0],['herb_rack',9,2,0,0,1],['wall_cupboard',3,2,0],['wall_cupboard',4,2,0],
      ['bread_box',1,1,0],['storage_jars',4,1,0],['storage_jars',0,1,2,3],
      ['vegetable_crate',8,0,0,0,1],['kitchen_island',8,0,3,0,1],['china_cabinet',0,0,4,3,1],
      ['winter_rug_small',5,0,2],['wall_cupboard',0,2,2,3],['painting_cake',11,2,0],['spruce_cabinet',11,0,0],['folk_vase',11,1,0],
      ['table_pedestal',4,0,5,0,1],['spruce_chair',3,0,5,3],['spruce_chair',5,0,5,1],
    ]},
};
/** The blocks of the game around a room. */
const world=({floor,wall,window:[left,right,bottom,top]})=>{
  const out=[],put=(id,x,y,z)=>out.push([DATA.world[id],[x,y,z]]);
  for(let x=0;x<12;x++)for(let z=0;z<7;z++)put(floor(x,z),x,-1,z);
  for(let y=0;y<4;y++){
    for(let x=0;x<12;x++)if(!(y>=bottom&&y<=top&&x>=left&&x<=right))put(wall(y),x,y,-1);
    for(let z=0;z<7;z++)put(wall(y),-1,y,z);
    for(const x of [-1,12])put('dark_oak_log',x,y,-1);
  }
  for(let x=-1;x<13;x++)put('stripped_spruce_log',x,4,-1);
  for(let z=0;z<7;z++)put('stripped_spruce_log',-1,4,z);
  for(let x=left-1;x<=right+1;x++)for(const [y,z] of [[-1,-2],[0,-3],[0,-4]])put('snow_block',x,y,z);
  out.push([[{from:[left*16-52,-16,-96],to:[right*16+66,56,-96],shade:false,light_emission:15,faces:{south:{texture:'day',uv:[0,0,16,16]}}}],[0,0,0]]);
  return out;
};

(async()=>{
  const $=id=>document.getElementById(id),canvas=$('c'),stage=new Stage(canvas),atlas=await stage.texture(DATA.tiles.png);
  // As in the game, a face shows only from its front.
  stage.gl.enable(stage.gl.CULL_FACE);
  stage.gl.frontFace(stage.gl.CW);
  const mesh=out=>stage.mesh(new Float32Array(out)),cache=new Map();
  const made=(key,create)=>{
    if(!cache.has(key))cache.set(key,mesh(create()));
    return cache.get(key);
  };
  // Floors and walls are a little darker where they meet, as in the game.
  const lit=lamps=>(p,n)=>{
    const [x,y,z]=p.map(v=>v/16),near=v=>Math.max(0,1-Math.abs(v)*1.4);
    const nook=1-.2*(n[1]>.5?Math.max(near(z)*(z>-.1),near(x)*(x>-.1))*(y<.1):near(y)*.8);
    const glow=lamps.reduce((s,q)=>s+Math.max(0,1-Math.hypot(q[0]-x,q[1]-y,q[2]-z)/3),0);
    return [.93,.91,.9].map((c,i)=>Math.min(1.05,c+glow*[.12,.08,.02][i])*nook);
  };
  const state={room:'kitchen',item:null,old:false,second:false,minutes:600,yaw:0,pitch:0,zoom:1};
  // One picture out of the motion of a piece: its body, its leaves and whatever they let you see.
  const joined=([m,v],[n,w])=>[m.map(row=>[0,1,2].map(j=>row.reduce((sum,a,k)=>sum+a*n[k][j],0))),m.map((row,i)=>row.reduce((sum,a,k)=>sum+a*w[k],v[i]))];
  const same=[[[1,0,0],[0,1,0],[0,0,1]],[0,0,0]];
  const picture=({body,leaves},step)=>[...body,...leaves.filter(({inside})=>step||!inside).flatMap(({parts,poses})=>
    poses?parts.map(e=>({...e,after:joined(poses[step],e.after??same)})):parts)];
  for(const {motion,models} of Object.values(DATA.items))if(motion)models['']=[picture(motion,0),picture(motion,DATA.steps)];
  const model=(id,old,second)=>{
    const {models}=DATA.items[id],[first,other]=models[old?'old/':'']??models[''];
    return second&&other||first;
  };
  // Doors open quickly at first and gently at the end, in half a second.
  let since=-1e9;
  const step=(second=state.second)=>{
    const t=Math.min(1,(performance.now()-since)/500),eased=1-(1-t)**3;
    return Math.round((second?eased:1-eased)*DATA.steps);
  };
  const posed=(id,at,options)=>made(['frame',id,at,options?.key].join(),()=>bake([],picture(DATA.items[id].motion,at),options));
  const single=(id,old,second)=>DATA.items[id].motion&&!old?posed(id,step(second)):made([id,old,second].join(),()=>bake([],burning(model(id,old,second))));
  const room=(name,old)=>made('room '+name+old,()=>{
    const out=[],{lamps,pieces,guests=[]}=ROOMS[name],light=lit(lamps);
    for(const [elements,at] of world(ROOMS[name]))bake(out,elements,{at,light});
    for(const [id,x,y,z,turn=0] of guests)if(DATA.world[id])bake(out,DATA.world[id],{at:[x,y,z],turn,light});
    for(const [id,x,y,z,turn=0,second=0] of pieces)if(DATA.items[id]&&(old||!DATA.items[id].motion))bake(out,burning(model(id,old,second)),{at:[x,y,z],turn,light});
    return out;
  });
  const pendulum=mesh(bake([],DATA.pendulum)),skies=DATA.skies.map(m=>mesh(bake([],m)));
  const bones=matrix=>{const all=new Float32Array(640);all.set(matrix);return all;};
  function hands(id,at,turn,ms){
    const {sky,pendulum:pivot}=DATA.clocks[id],base=place(at.map((v,i)=>v*16+(i===1?0:8)),-turn*90);
    const local=p=>M.mul(base,M.bone([p[0]-8,p[1],p[2]-8],[0,0,0],[1,1,1]));
    // Midnight is 18 of the 24 hours after sunrise at six.
    const index=Math.floor(((state.minutes/1440+.75)%1)*skies.length+.5)%skies.length;
    stage.draw(skies[index],1,atlas,{bones:bones(local([sky[0],sky[1],sky[2]+.05]))});
    if(pivot)stage.draw(pendulum,1,atlas,{bones:bones(M.mul(local(pivot),M.bone([0,0,0],[0,0,Math.sin(ms/1000*Math.PI)*5.5],[1,1,1])))});
  }
  const hanging=id=>/^(painting_|glass_\w+_pane|curtain_|strand_|stocking_|mirror|simple_wreath|wall_clock|fir_garland|mistletoe|advent_calendar|herb_rack|spice_rack)/.test(id);
  const start=()=>Object.assign(state,{zoom:1},state.item?{yaw:28,pitch:/^(winter_rug|table_)/.test(state.item)?38:18}:{yaw:14,pitch:22});
  function look([w,h],id,yaw,pitch,zoom,fog){
    const fov=30;
    let at,far;
    if(id){
      const all=DATA.items[id].models[DATA.items[id].models[state.old?'old/':'']?state.old?'old/':'':''].flatMap(m=>m??[]).flatMap(e=>e.after?[0,1,2,3,4,5,6,7].map(k=>e.after[0].map((row,j)=>row.reduce((sum,m,i)=>sum+m*(k>>i&1?e.to:e.from)[i],e.after[1][j]))):[e.from,e.to]),lo=[0,1,2].map(i=>Math.min(...all.map(p=>p[i]))),hi=[0,1,2].map(i=>Math.max(...all.map(p=>p[i])));
      at=lo.map((v,i)=>(v+hi[i])/2);
      far=Math.hypot(...hi.map((v,i)=>v-lo[i]))/2/Math.sin(fov*RAD/2)/Math.min(1,w/h)*1.05;
    }else{at=[5.5*16,1.1*16,2.6*16];far=Math.max(15.5,29/(w/h))*16;}
    far/=zoom;
    const [a,b]=[yaw*RAD,pitch*RAD];
    stage.begin({eye:[at[0]+Math.sin(a)*Math.cos(b)*far,at[1]+Math.sin(b)*far,at[2]+Math.cos(a)*Math.cos(b)*far],at,fov,area:[0,0,w,h],fog});
  }
  function draw(id,ms){
    stage.draw(id?single(id,state.old,state.second):room(state.room,state.old),1,atlas);
    if(!id&&!state.old)for(const [other,x,y,z,turn=0,always] of ROOMS[state.room].pieces)if(DATA.items[other]?.motion){
      const key=[state.room,x,y,z].join();
      stage.draw(posed(other,always?DATA.steps:step(),{at:[x,y,z],turn,light:lit(ROOMS[state.room].lamps),key}),1,atlas);
    }
    if(DATA.clocks[id])hands(id,[0,0,0],0,ms);
    if(!id)for(const [other,x,y,z,turn=0] of ROOMS[state.room].pieces)if(DATA.clocks[other])hands(other,[x,y,z],turn,ms);
  }
  // The pictures in the list come from the same renderer.
  const buttons=[];
  let shown;
  function pictures(){
    if(shown===state.old)return;
    shown=state.old;
    canvas.width=canvas.height=144;
    const second=state.second;
    state.second=false;
    for(const b of buttons){
      const id=b.dataset.id;
      look([144,144],id,hanging(id)?0:28,hanging(id)?0:/^winter_rug/.test(id)?50:20,1.08,[.24,.24,.24]);
      draw(id,0);
      b.firstChild.src=canvas.toDataURL();
    }
    state.second=second;
  }
  for(const [title,ids] of DATA.groups){
    const heading=document.createElement('h2'),grid=document.createElement('div');
    heading.textContent=title;
    grid.className='grid';
    for(const id of ids){
      const button=document.createElement('button'),img=new Image();
      img.alt='';
      button.append(img,DATA.items[id].name);
      button.dataset.id=id;
      button.onclick=()=>{state.item=id;state.second=false;since=-1e9;start();show();};
      grid.append(button);
      buttons.push(button);
    }
    $('list').append(heading,grid);
  }
  function show(){
    const {item}=state,press=(id,on)=>$(id).setAttribute('aria-pressed',on);
    $('name').textContent=item?DATA.items[item].name:ROOMS[state.room].name;
    $('compare').hidden=!DATA.compare;
    press('before',state.old);press('after',!state.old);
    for(const id of Object.keys(ROOMS))press(id,!item&&state.room===id);
    const opens=item?DATA.items[item].motion:ROOMS[state.room].pieces.some(([id])=>DATA.items[id]?.motion);
    $('toggle').hidden=item?!DATA.items[item].models[''][1]:!opens||state.old;
    $('toggle').textContent=item==='kitchen_sink'?'Odkręć wodę':opens?'Otwórz':'Drugi stan';
    press('toggle',state.second);
    $('clock').hidden=!(item?[item]:ROOMS[state.room].pieces.map(([id])=>id)).some(id=>DATA.clocks[id]);
    $('hour').textContent=[state.minutes/60|0,state.minutes%60].map(n=>String(n).padStart(2,'0')).join(':');
    for(const b of buttons)b.setAttribute('aria-pressed',b.dataset.id===item);
    pictures();
  }
  $('before').onclick=()=>{state.old=true;show();};
  $('after').onclick=()=>{state.old=false;show();};
  $('toggle').onclick=()=>{state.second=!state.second;since=performance.now();show();};
  for(const id of Object.keys(ROOMS))$(id).onclick=()=>{Object.assign(state,{room:id,item:null,second:false});since=-1e9;start();show();};
  $('time').oninput=e=>{state.minutes=+e.target.value;show();};

  const fingers=new Map(),span=()=>{const [a,b]=[...fingers.values()];return Math.hypot(a[0]-b[0],a[1]-b[1]);};
  const zoom=by=>{state.zoom=Math.max(.6,Math.min(6,state.zoom*by));};
  canvas.onpointerdown=e=>{canvas.setPointerCapture(e.pointerId);fingers.set(e.pointerId,[e.clientX,e.clientY]);};
  canvas.onpointerup=canvas.onpointercancel=e=>fingers.delete(e.pointerId);
  canvas.onpointermove=e=>{
    const last=fingers.get(e.pointerId);
    if(!last)return;
    const before=fingers.size===2&&span();
    fingers.set(e.pointerId,[e.clientX,e.clientY]);
    if(before)return zoom(span()/before);
    const [low,high]=state.item?[-1e9,1e9]:[-20,80];
    state.yaw=Math.max(low,Math.min(high,state.yaw-(e.clientX-last[0])*.4));
    state.pitch=Math.max(state.item?-89:2,Math.min(89,state.pitch+(e.clientY-last[1])*.4));
  };
  canvas.addEventListener('wheel',e=>{e.preventDefault();zoom(Math.exp(-e.deltaY*.0012));},{passive:false});

  start();
  const asked=decodeURIComponent(location.hash.slice(1)),fixed=asked.startsWith('{')&&JSON.parse(asked);
  if(fixed){state.item=fixed.item??null;start();Object.assign(state,fixed,{old:DATA.compare&&!!fixed.old});$('time').value=state.minutes;}
  show();
  const calm=fixed||matchMedia('(prefers-reduced-motion: reduce)').matches;
  function frame(ms){
    const size=canvas.getBoundingClientRect(),ratio=Math.min(2,devicePixelRatio),area=[size.width,size.height].map(v=>Math.round(v*ratio));
    if(canvas.width!==area[0]||canvas.height!==area[1])[canvas.width,canvas.height]=area;
    look(area,state.item,state.yaw,state.pitch,state.zoom,[.21,.21,.21]);
    draw(state.item,calm?0:ms);
    document.body.dataset.ready=1;
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
})();
