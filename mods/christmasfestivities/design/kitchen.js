import * as T from 'three';
import {assets} from './geometry.js';
import {stations,stationFor} from './recipes.mjs';
import {workstation} from './kitchen-models.js';
import {room} from './room.js';
import {catalog} from './catalog.mjs';

export function kitchen(renderer,taste){
  const $=s=>document.querySelector(s);
  const scene=new T.Scene(),camera=new T.PerspectiveCamera(36,1,.1,890);
  const cabin=new T.Group();
  scene.add(cabin);
  room(cabin,true);
  cabin.rotation.y=-1.05;
  cabin.children.find(child=>child.isDirectionalLight).position.set(3,10,6);
  scene.background=new T.Color(0x84b9ee);
  const outdoors=new T.Group();
  const sun=new T.DirectionalLight(0xffefd9,2.1);
  sun.position.set(-35,58,32);
  outdoors.add(sun,new T.HemisphereLight(0xfff9ef,0xf2dad0,1.8));
  scene.add(outdoors);
  const canvas=$('#work'),prepare=$('#prepare'),models=new Map();
  const reduced=matchMedia('(prefers-reduced-motion: reduce)');
  let last=0,progress=0;
  let selected,recipe,model,yaw,pitch,drag,start=null,dirty=true;
  const reset=()=>{
    yaw=model.yaw;
    pitch=model.pitch;
    dirty=true;
  };
  $('#home').onclick=reset;
  const buttons=(target,entries,choice,choose)=>{
    $(target).replaceChildren(...entries.map(entry=>{
      const button=document.createElement('button');
      const icon={sunflower_seeds:'giant_sunflower',cactus_juice:'barrel_cactus'}[entry.id]??entry.id;
      if(assets.images[icon]){
        const img=new Image();
        img.src=assets.images[icon];
        img.alt='';
        button.append(img);
      }
      button.append(entry.name??catalog.find(item=>item.id===entry.id).name);
      button.setAttribute('aria-pressed',entry===choice);
      button.onclick=()=>choose(entry);
      return button;
    }));
  };
  function choose(station,food=station.recipes[0]){
    const {id,recipes}=station;
    if(station!==selected){
      if(model)model.root.visible=false;
      if(!models.has(id))models.set(id,workstation(scene,id));
      model=models.get(id);
      model.root.visible=true;
      outdoors.visible=!!station.outdoor;
      cabin.visible=!outdoors.visible;
      reset();
    }
    $('#stationBook').textContent=station.outdoor?'Pokaż w książce':'Otwórz '+({table:'stół',oven:'piec',stove:'kuchenkę'})[id];
    selected=station;
    recipe=food;
    start=null;
    prepare.disabled=false;
    prepare.textContent=(food.action??station.action)+' (PPM)';
    $('#size').textContent=food.size??station.size;
    $('#taste').textContent='Zobacz '+(catalog.find(item=>item.id===food.id).kind==='drink'?'picie':'jedzenie');
    $('#guide').textContent='Przeciągnij model, żeby go obrócić. PPM uruchamia animację.';
    $('#ingredients').textContent=!food.ingredients.length?'Zbiór':'Składniki';
    $('#needs').replaceChildren(...food.ingredients.map(({count,name,how,link})=>{
      const li=document.createElement('li');
      const details=document.createElement('details'),title=document.createElement('summary');
      title.textContent=count+' × '+name;
      const info=document.createElement('div');
      info.textContent=how;
      details.append(title,info);
      if(link){
        const jump=document.createElement('button');
        jump.textContent='Pokaż przygotowanie →';
        jump.onclick=()=>open(link);
        details.append(jump);
      }
      li.append(details);
      return li;
    }));
    $('#source').textContent=food.source;
    const palm=id==='palm';
    $('#related').hidden=!palm&&food.id!=='dried_fruit_compote';
    $('#related').textContent=palm?'Zrób kompot z daktyli →':'Zobacz, jak zebrać daktyle →';
    $('#related').onclick=()=>open(palm?'dried_fruit_compote':'dates');
    buttons('#stations',stations,station,s=>choose(s));
    buttons('#recipes',recipes,food,r=>choose(station,r));
    progress=0;
    model.move(progress,food.id);
    dirty=true;
  }
  function open(id){
    const station=stationFor(id)??stations[0];
    choose(station,station.recipes.find(r=>r.id===id));
  }
  $('#taste').onclick=()=>taste(recipe.id);
  function run(){
    if(start!==null)return;
    canvas.scrollIntoView({block:'nearest'});
    start=performance.now();
    prepare.disabled=true;
    prepare.textContent='W trakcie…';
    dirty=true;
  }
  prepare.onclick=run;
  canvas.oncontextmenu=e=>{e.preventDefault();run()};
  canvas.onpointerdown=e=>{
    if(e.button!==0)return;
    canvas.setPointerCapture(e.pointerId);
    drag=[e.clientX,e.clientY,yaw,pitch];
  };
  canvas.onlostpointercapture=()=>drag=null;
  canvas.onpointermove=e=>{
    if(!drag)return;
    yaw=drag[2]-(e.clientX-drag[0])*Math.PI*2/canvas.clientWidth;
    pitch=T.MathUtils.clamp(drag[3]+(e.clientY-drag[1])*.008,.06,1.25);
    dirty=true;
  };
  canvas.onkeydown=e=>{
    if(e.key==='Enter'||e.code==='Space'){e.preventDefault();run();return;}
    const change={ArrowUp:[0,.12],ArrowDown:[0,-.12],ArrowLeft:[-.16,0],ArrowRight:[.16,0]}[e.key];
    if(!change)return;
    e.preventDefault();
    yaw+=change[0];
    pitch=T.MathUtils.clamp(pitch+change[1],.06,1.25);
    dirty=true;
  };
  new ResizeObserver(()=>dirty=true).observe(canvas);
  function draw(now){
    if(!canvas.clientWidth)return;
    if(!dirty&&(!model.fx||reduced.matches||now-last<1000/24))return;
    last=now;
    if(start!==null){
      const baking=selected.id==='oven';
      const t=T.MathUtils.clamp((now-start)/(baking?4200:2600),0,1);
      progress=t;
      if(baking){
        const label=t<.19?'Wsuwanie blachy…':t<.45?(['baked_fish','carp_feast'].includes(recipe.id)?'Pieczenie…':'Ciasto rośnie…'):t<.74?'Rumienienie…':'Gotowe!';
        if(prepare.textContent!==label)prepare.textContent=label;
      }
      model.move(t,recipe.id);
      if(t===1){
        start=null;
        prepare.disabled=false;
        prepare.textContent='Powtórz (PPM)';
      }
    }
    model.fx?.(reduced.matches&&start===null?.44:now/1000,progress);
    dirty=start!==null;
    const d=Math.min(devicePixelRatio,1.5);
    const w=Math.round(canvas.clientWidth*d),h=Math.round(canvas.clientHeight*d);
    if(canvas.width!==w||canvas.height!==h){canvas.width=w;canvas.height=h;}
    if(renderer.domElement.width!==w||renderer.domElement.height!==h)renderer.setSize(w,h,false);
    camera.aspect=w/h;
    camera.fov=36/Math.min(1,camera.aspect);
    model.root.rotation.y=model.yaw-yaw;
    camera.position.setFromSphericalCoords(model.distance,Math.PI/2-pitch,model.yaw);
    camera.position.y+=model.height;
    camera.lookAt(0,model.height,0);
    camera.updateProjectionMatrix();
    renderer.clear();
    renderer.render(scene,camera);
    canvas.getContext('2d').drawImage(renderer.domElement,0,0);
  }
  return {draw,open,current:()=>recipe.id};
}
