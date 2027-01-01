import {expedition,polarSampler} from './polar.mjs';
import {readFileSync} from 'node:fs';
import {pack,display,heldItem,modelFor} from '../../../resourcepacks/pack.mjs';
import {pose,duration,useStart,ease} from './motion.mjs';
import {catches,fillet} from './fish.mjs';
import {heldTackle} from '../../angler/design/hands.mjs';
import {heldDishes} from '../../foodandfestivities/design/held.mjs';
import {catalog} from '../../foodandfestivities/design/catalog.mjs';
import {mealPose,pickup} from '../../foodandfestivities/design/meals.mjs';
import {offset,mouth,mix} from '../../foodandfestivities/design/snacks.mjs';
import {shapes} from '../../foodandfestivities/design/food/shapes.mjs';
import {vanillaModels,glassPane,itemStates} from '../../foodandfestivities/design/food/export-vanilla.mjs';
import {swatch} from '../../foodandfestivities/design/food/swatches.mjs';
import {texturePng} from '../../furnitureanddecor/design/lib/png.mjs';

const items=pack('Handcrafted','3D items\nPrzedmioty 3D w dłoni');
const animations=pack('Dynamics','Motion / Animacje\nFor / do Better Perspective');
items.put('pack.png',readFileSync(new URL('../../foodandfestivities/mod/icon.png',import.meta.url)));
animations.put('pack.png',readFileSync(new URL('../mod/icon.png',import.meta.url)));
const ns='betterperspective',assets='assets/'+ns+'/';
const models=[],textures=new Set(),meals=[];
const foods=catalog.filter(i=>i.style!=='cake');
for(const fish of catches)foods.push({...fish,owner:'angler',part:'caveFish',style:'snack',kind:'eat',seconds:1.6});

function model(id,boxes,display){
  const mesh=vanillaModels([{id}],()=>[boxes])[id];
  for(const [key,value] of Object.entries(mesh.textures)){
    const name=value.split('/')[1];
    mesh.textures[key]=ns+':block/meal/'+name;
    textures.add(name);
  }
  if(display)mesh.display=display;
  return save(id,mesh);
}
function save(id,mesh){
  const name=ns+':meal/'+id;
  items.json(assets+'models/meal/'+id+'.json',mesh);
  if(mesh.display)return name;
  // Item model components let Horizon resolve optional parts after a pack reload.
  items.json(assets+'items/meal/'+id+'.json',{model:modelFor(name)});
  return models.push(name)-1;
}
const add=(a,b)=>a.map((v,i)=>v+b[i]);
const middle=[8,8,8],zero=[0,0,0];
const placed=(boxes,center,scale=1)=>boxes.map(row=>[
  ...row.slice(0,6).map((v,i)=>center[i%3]+(v-8)*scale),row[6]]);
// Each sampler returns a base mesh, optionally a separately moving portion,
// its translation in model pixels and the scale about the model origin.
function parts(item){
  const {id,part:k,style}=item;
  const make=(key,boxes)=>model(id+'_'+key,boxes);
  if(item.owner==='angler'){
    const {png,stages}=fillet(item);
    items.put(assets+'textures/block/meal/angler_'+id+'.png',png);
    textures.add('angler_'+id);
    const pieces=stages.map((mesh,n)=>save('angler_'+id+'_'+n,mesh));
    return (p,m)=>[pieces[m.bitten]];
  }
  if(style==='snack'){
    const stages=[0,1,2].map(n=>make(n,shapes[k+'_'+n]));
    if(k==='fish')stages.push(make(3,shapes.fish_3));
    const face=k==='cookie'?['smile','fright'].map(x=>make(x,shapes['cookie_'+x])):[];
    if(k==='leg')face.push(make('foot',shapes.leg_foot));
    return (p,m)=>[stages[m.bitten],m.bitten?null:face[Number(m.fright&&k==='cookie')]];
  }
  if(style==='plate'){
    const pierog=k==='pierog',carp=k==='carp';
    const portions=[[8,7.2,8.6],[5,4.5,10],[11,4.5,10]];
    const meshes=[0,1,2,3].map(i=>{
      const food=pierog?portions.slice(i).flatMap(pt=>placed(shapes.pierog,pt,.86)):
        carp?shapes['carp_'+i]:i<3?[...shapes['pancake_'+i],...shapes.butter]:[];
      return make(i,[...(carp?shapes.platter:shapes.plate),...food]);
    });
    const piece=make('piece',carp?[[6.5,7,6.6,9.5,9,9.4,'fish_flesh']]:placed(pierog?shapes.pierog:shapes.pancake_piece,middle,pierog?.86:1));
    return (p,m,lips)=>{
      const pick=pickup(k,p.charge,p.lift,lips);
      if(p.lift>.02)m.other=pick.hand;
      return [meshes[pick.stuck],pick.full?piece:null,pick.at.map(x=>x-8)];
    };
  }
  if(style==='bottle'){
    const [full,glass]=itemStates(item);
    const shell=make('glass',glass),cork=make('cork',shapes.syrup_cork);
    const liquid=make('liquid',[full.at(-1)]);
    return (p,m)=>{
      const h=1-.98*ease(p.charge,.12,1);
      return [shell,liquid,[0,1-h,0],[1,h,1],cork,m.cork];
    };
  }
  if(style==='candy'){
    const candy=make('drop',shapes[k]),end=shapes[k+'_wrap'];
    const paper=make('wrap',[...end,...end.map(([x,y,z,X,Y,Z,t])=>[16-X,y,z,16-x,Y,Z,t])]);
    return (p,m,lips)=>{
      const lift=ease(p.charge,.32,.78);
      const refill=id==='everlasting_candy'&&p.charge>.83;
      const at=mix(middle,lips,lift);
      at[1]+=Math.sin(lift*Math.PI)*3;
      return [p.charge<.4||refill?paper:null,refill||lift<1?candy:null,
        refill?zero:at.map(v=>v-8)];
    };
  }
  if(style==='toss'){
    const y=k==='gummy'?2:1;
    const palm=make('palm',[[-2,1.5],[1.8,1.4],[-1.6,-1.7],[1.6,-1.6]].flatMap(
      ([x,z])=>placed(shapes[k],[8+x,y,8+z],.6)));
    const single=make('single',placed(shapes[k],middle,.6));
    return (p,m,lips)=>{
      const at=mix([8,y*2.7,8],lips,m.toss);
      at[1]+=29*m.toss*(1-m.toss);
      return [palm,p.charge<.84?single:null,at.map(v=>v-8)];
    };
  }
  const cup=make('cup',shapes[k]);
  const top=make('top',shapes[k==='mug_body'?'mug_cocoa':k+'_top']);
  const depth=style==='bucket'?7:style==='bowl'?2.7:5;
  return p=>[cup,p.charge<.95?top:null,[0,-depth*ease(p.charge,.12,.96),0]];
}
// Invert the pose basis to express the mouth in plate coordinates.
function destination(m){
  const dir=mouth.map((v,i)=>v-m.at[i]);
  return m.grip.map((v,i)=>{
    const unit=zero.map((_,j)=>Number(j===i));
    const axis=offset(unit,m.turn,zero,32);
    return v+axis.reduce((s,n,j)=>s+n*dir[j],0)*32/m.size;
  });
}
const quantize=(values,scale)=>values.map(v=>{
  const n=Math.round(v*scale);
  if(!Number.isFinite(n)||Math.abs(n)>32767)throw Error('Pose outside fixed point range '+v);
  return n;
});
// Angler has its own models of the game's fish. Potions keep the game's tint.
function heldFood(item){
  if(!item.vanilla||item.id==='potion')return;
  const {id,style}=item;
  if(['cod','cooked_cod','salmon','cooked_salmon','tropical_fish','pufferfish'].includes(id))return;
  const dish=style==='bowl'||style==='bucket';
  const first={rotation:[dish?20:12,18,-6],translation:[-1.2,dish?5.6:4.9,-.6],scale:[.46,.46,.46]};
  const third={rotation:[dish?62:42,0,0],translation:[0,dish?2:2.5,1],scale:Array(3).fill(dish?.49:.45)};
  // Draw translucent glass after the contents so it cannot hide the liquid.
  const [whole]=itemStates(item);
  const blocks=style==='bottle'?whole.toSorted((a,b)=>Number(a[6]==='pane')-Number(b[6]==='pane')):whole;
  const held=model(id+'_held',blocks,display(first,third));
  items.json('assets/minecraft/items/'+id+'.json',heldItem(held,'minecraft:item/'+id));
}

// What the other mods show flat. Furniture & Decor sets the dishes on this list upright on a table.
heldTackle(items);
items.put('assets/handcrafted/standing/dishes.txt',heldDishes(items).join('\n')+'\n');

const polar=polarSampler(save,(name,data)=>items.put(assets+'textures/block/meal/'+name,data));
for(const item of [...foods,...expedition]){
  heldFood(item);
  const sampler=expedition.includes(item)?polar(item):parts(item),frames=[];
  for(let n=0;n<=60;n++){
    const p=pose(item,(useStart+item.seconds*n/60)/duration(item),true);
    const m=mealPose(item,p);
    const [base,extra,by=zero,scale=[1,1,1],cap,capBy=zero]=sampler(p,m,destination(m));
    if(item.style==='bowl'){
      m.hand=[14,5,8.5];
      if(m.other)m.other=mix([-9,-6,16],[2,5,8.5],p.lift);
    }
    const hand=pt=>add(m.at,offset(pt,m.turn,m.grip,m.size));
    const frame=[base??-1,extra??-1,cap??-1,
      ...quantize(m.at,10000),...quantize(m.turn,100),...quantize(m.grip,100),
      ...quantize([m.size],1000),...quantize(hand(m.hand??m.grip),10000),
      ...quantize(m.other?hand(m.other):zero,10000),
      ...quantize(by,100),...quantize(scale,1000),...quantize(capBy,100)];
    frames.push(frame);
  }
  const owner=item.owner??(item.vanilla?'minecraft':'foodandfestivities');
  meals.push({id:owner+':'+item.id,style:item.style,frames});
}
for(const name of textures){
  if(name.startsWith('angler_'))continue;
  const mat=name.startsWith('tone_')?'pixel_'+String.fromCharCode(Number(name.slice(5))):name;
  const pixels=mat==='pane'?null:swatch(mat);
  const bytes=mat==='pane'?glassPane():pixels?texturePng([pixels]):
    readFileSync(new URL('../../foodandfestivities/design/food/gear_'+name+'.png',import.meta.url));
  items.put(assets+'textures/block/meal/'+name+'.png',bytes);
}
animations.put(assets+'animations/clips.json',readFileSync(new URL('../../../resourcepacks/clips.json',import.meta.url)));
animations.json(assets+'animations/meals.json',{models,meals});
console.log(meals.length+' meal tracks, '+models.length+' parts, '+textures.size+' textures');
