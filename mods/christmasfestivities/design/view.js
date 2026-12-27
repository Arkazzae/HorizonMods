import * as T from 'three';
import {catalog,sections,vanillaStart} from './catalog.mjs';
import {pose,orbit,clamp,duration} from '../../betterperspective/design/motion.mjs';
import {assets,maps,texture} from './geometry.js';
import {stationFor,gathering,futureFish} from './recipes.mjs';
import {crafting} from './crafting.js';
import {kitchen} from './kitchen.js';
import {room} from './room.js';
import {actor} from './actor.js';

const $=sel=>document.querySelector(sel);
const canvases=[...document.querySelectorAll('.stage canvas')];
function icon(item){
  const c=document.createElement('canvas'),ctx=c.getContext('2d');
  c.width=c.height=16;
  const w=item.rows[0].length,h=item.rows.length;
  item.rows.forEach((row,y)=>[...row].forEach((key,x)=>{
    if(key==='.'){return;}
    ctx.fillStyle=item.palette[key];
    ctx.fillRect(x+Math.floor((16-w)/2),y+Math.floor((16-h)/2),1,1);
  }));
  return c.toDataURL();
}
async function start(){
  for(const item of catalog)if(item.rows)assets.images[item.id]=icon(item);
  await Promise.all(Object.entries(assets.images).map(async([key,src])=>{
    const img=new Image();
    img.src=src;
    await img.decode();
    maps[key]=texture(img);
  }));
  $('#brand').src=assets.images.gingerbread_cookie;
  const renderer=new T.WebGLRenderer({antialias:false,alpha:false});
  renderer.autoClear=false;
  const scene=new T.Scene(),front=new T.Scene();
  scene.background=new T.Color(0x342418);
  room(scene);
  for(const light of scene.children.filter(o=>o.isLight&&!o.isPointLight))front.add(light.clone());
  const camera=new T.PerspectiveCamera(54,1,.1,360),eye=new T.PerspectiveCamera(70,1,.1,64);
  const player=actor(scene,front);
  let vanilla=false,third=false,playing=!matchMedia('(prefers-reduced-motion: reduce)').matches;
  let time=playing?0:.21,rate=1,item,dirty=true,last=performance.now();
  const timeline=$('input[type=range]');
  function reset(){
    yaw=.48;
    pitch=.15;
    distance=45;
    dirty=true;
  }
  let yaw,pitch,distance,drag;
  reset();
  function perspective(showThird){
    third=showThird;
    $('#first').setAttribute('aria-pressed',!third);
    $('#third').setAttribute('aria-pressed',third);
    $('#mode').textContent=third?'Swobodna kamera':'Ruch ręki i kamery';
    $('#hint').textContent=third?'Przeciągnij widok Better Perspective, żeby obrócić kamerę. Kółko myszy zmienia odległość.':'Spacja zatrzymuje lub wznawia animację. Przełącz na 3. osobę, żeby obrócić kamerę.';
    $('#reset').hidden=!third;
    canvases[1].classList.toggle('orbit',third);
    canvases[1].tabIndex=third?0:-1;
    dirty=true;
  }
  const category=entry=>vanilla?entry.vanillaSection:entry.section;
  const lastChoice=[0,catalog.findIndex(entry=>entry.id==='apple')];
  function select(i){
    item=catalog[i];
    lastChoice[Number(vanilla)]=i;
    const active=category(item);
    $('#meals').classList.toggle('vanilla',vanilla);
    $('#food').setAttribute('aria-pressed',!vanilla&&!cooking);
    $('#vanillaTab').setAttribute('aria-pressed',vanilla&&!cooking);
    for(const [j,button] of [...$('nav').children].entries()){
      button.hidden=category(catalog[j])!==active;
      button.setAttribute('aria-pressed',i===j);
    }
    for(const [i,button] of [...$('.sections').children].entries()){
      button.hidden=vanilla!==(i>=vanillaStart);
      button.setAttribute('aria-pressed',i===active);
    }
    $('nav').style.setProperty('--count',catalog.filter(e=>category(e)===active).length);
    player.equip(item);
    const station=!vanilla&&stationFor(item.id);
    $('#recipeJump').hidden=!station;
    $('#recipeJump').textContent=station?(station.outdoor?'Zobacz zbiór':'Składniki i przepis')+' →':'';
    $('#obtain span').textContent=vanilla?item.source:gathering[item.id]??(futureFish.includes(item.id)?
      'Gatunek z planowanego moda rybnego. Tutaj dostępna jest animacja.':'');
    $('#action').textContent={eat:'Jedzenie',drink:'Picie'}[item.kind];
    if(playing)time=0;
    dirty=true;
  }
  sections.forEach((name,index)=>{
    const b=document.createElement('button');
    b.textContent=name;
    b.onclick=()=>{if(category(item)!==index)select(catalog.findIndex(entry=>category(entry)===index))};
    $('.sections').append(b);
  });
  for(const [i,entry] of catalog.entries()){
    const b=document.createElement('button'),img=new Image();
    img.src=assets.images[entry.id];
    img.alt='';
    b.append(img,entry.name);
    b.onclick=()=>select(i);
    $('nav').append(b);
  }
  function running(value){
    playing=value;
    $('#play').textContent=value?'Pauza':'Odtwórz';
  }
  $('#first').onclick=()=>perspective(false);
  $('#third').onclick=()=>perspective(true);
  $('#play').onclick=()=>running(!playing);
  $('#speed').onclick=()=>{
    rate=rate===1?.5:rate===.5?.25:1;
    $('#speed').textContent=String(rate).replace('.',',')+'×';
  };
  $('#reset').onclick=reset;
  timeline.oninput=()=>{
    running(false);
    time=Number(timeline.value)/1000;
    dirty=true;
  };
  document.addEventListener('keydown',e=>{
    if(!$('#craft').open&&!cooking&&e.code==='Space'&&!e.repeat&&!e.target.matches('button,input')){
      e.preventDefault();
      running(!playing);
    }
  });
  const canvas=canvases[1];
  canvas.onpointerdown=e=>{
    if(!third)return;
    canvas.setPointerCapture(e.pointerId);
    drag=[e.clientX,e.clientY,yaw,pitch];
  };
  canvas.onlostpointercapture=()=>drag=null;
  canvas.onpointermove=e=>{
    if(!drag||!third)return;
    yaw=drag[2]-(e.clientX-drag[0])*Math.PI*2/canvas.clientWidth;
    pitch=clamp(drag[3]+(e.clientY-drag[1])*.009,-.24,.91);
    dirty=true;
  };
  canvas.onwheel=e=>{
    if(!third)return;
    e.preventDefault();
    distance=clamp(distance+Math.sign(e.deltaY)*2,29,53);
    dirty=true;
  };
  canvas.onkeydown=e=>{
    if(!third)return;
    const d={ArrowLeft:[-.12,0],ArrowRight:[.12,0],ArrowUp:[0,.09],ArrowDown:[0,-.09]}[e.key];
    if(!d)return;
    e.preventDefault();
    yaw+=d[0];pitch=clamp(pitch+d[1],-.24,.91);dirty=true;
  };
  new ResizeObserver(()=>{
    const d=Math.min(devicePixelRatio,1.5);
    const w=Math.round(canvases[0].clientWidth*d),h=Math.round(canvases[0].clientHeight*d);
    if(!w||!h)return;
    for(const c of canvases){c.width=w;c.height=h;}
    renderer.setSize(w,h,false);
    camera.aspect=eye.aspect=w/h;
    eye.updateProjectionMatrix();
    dirty=true;
  }).observe($('.frame'));
  function draw(canvas,enhanced){
    const p=pose(item,time,enhanced);
    player.draw(item,p,enhanced,third);
    if(third){
      camera.fov=51;
      camera.position.set(...(enhanced?orbit(yaw,pitch,distance):orbit(.48,.15,45)));
      camera.lookAt(0,17,0);
    }else{
      camera.fov=60;
      camera.position.set(0,28,0);
      camera.rotation.set(-.045-p.nod,Math.PI,0,'YXZ');
    }
    camera.updateProjectionMatrix();
    renderer.clear();
    renderer.render(scene,camera);
    if(!third){
      // Reserve room for the grip below the mouth on a wide canvas.
      const lift=enhanced?.155:.31;
      eye.setViewOffset(canvas.width,canvas.height,0,lift*canvas.height,canvas.width,canvas.height);
      renderer.clearDepth();
      renderer.render(front,eye);
    }
    const ctx=canvas.getContext('2d'),x=canvas.width>>1,y=canvas.height>>1;
    ctx.drawImage(renderer.domElement,0,0);
    if(!third){
      ctx.fillStyle='#fffa';
      ctx.fillRect(x-6,y-1,12,2);
      ctx.fillRect(x-1,y-6,2,12);
    }
  }
  let cooking=false;
  function taste(id){
    show(false);
    vanilla=catalog.find(entry=>entry.id===id).section>=vanillaStart;
    select(catalog.findIndex(entry=>entry.id===id));
    time=0;
    running(true);
    $('.stage').scrollIntoView({block:'nearest'});
  }
  const work=kitchen(renderer,taste);
  const openBook=crafting(taste,id=>show(true,id));
  $('#bookOpen').onclick=()=>openBook(cooking?work.current():item.id,vanilla&&!cooking);
  $('#itemBook').onclick=()=>openBook(item.id,vanilla);
  $('#stationBook').onclick=()=>openBook(work.current());
  function show(value,id=item.id){
    cooking=value;
    $('#meals').hidden=value;
    $('#cooking').hidden=!value;
    $('#food').setAttribute('aria-pressed',!value&&!vanilla);
    $('#vanillaTab').setAttribute('aria-pressed',!value&&vanilla);
    $('#kitchenTab').setAttribute('aria-pressed',value);
    if(value)work.open(id);
    dirty=true;
  }
  $('#recipeJump').onclick=()=>show(true);
  $('#kitchenTab').onclick=()=>{if(!cooking)show(true)};
  function meals(isVanilla){
    show(false);
    if(isVanilla===vanilla)return;
    vanilla=isVanilla;
    select(lastChoice[Number(vanilla)]);
  }
  $('#food').onclick=()=>meals(false);
  $('#vanillaTab').onclick=()=>meals(true);
  function frame(now){
    if($('#craft').open){last=now;requestAnimationFrame(frame);return;}
    if(cooking){
      work.draw(now);
      last=now;
      requestAnimationFrame(frame);
      return;
    }
    if(playing&&now-last<1000/60-1){requestAnimationFrame(frame);return;}
    if(playing)time=(time+Math.min(now-last,90)/1000*rate/duration(item))%1;
    last=now;
    if(playing||dirty){
      const {width,height}=canvases[0];
      if(renderer.domElement.width!==width||renderer.domElement.height!==height)renderer.setSize(width,height,false);
      timeline.value=Math.round(time*1000);
      $('output').textContent=(time*duration(item)).toFixed(2).replace('.',',')+' s';
      draw(canvases[0],false);
      draw(canvases[1],true);
      dirty=false;
    }
    requestAnimationFrame(frame);
  }
  const hash=location.hash.slice(1);
  const requested=catalog.findIndex(entry=>entry.id===(hash==='vanilla'?'apple':hash==='candies'?'mint_candy_drop':hash));
  vanilla=!!catalog[requested]?.vanilla;
  select(Math.max(0,requested));perspective(false);running(playing);
  const target={kitchen:'pierogi',oven:'gingerbread_cookie',stove:'borscht',palm:'dates',garden:'pineapple',sunflower:'sunflower_seeds',cactus:'cactus_juice'};
  const key=location.hash.slice(1);
  if(key==='crafting'){
    show(true,'pierogi');
    work.draw(performance.now());
    openBook('pierogi');
  }
  if(Object.hasOwn(target,key))show(true,target[key]);
  requestAnimationFrame(frame);
}
start().catch(e=>{
  $('#problem').hidden=false;
  $('#problem').textContent='Nie udało się uruchomić podglądu 3D. Sprawdź, czy przeglądarka obsługuje WebGL 2.';
  console.error(e);
});
