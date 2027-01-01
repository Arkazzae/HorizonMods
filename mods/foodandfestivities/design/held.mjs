// The dishes as models. The mod itself shows flat pictures, as the game does. The Handcrafted
// resource pack puts these in the hands, on tables and on shelves.
import {readFileSync} from 'node:fs';
import {texturePng} from '../../furnitureanddecor/design/lib/png.mjs';
import {catalog} from './catalog.mjs';
import {shapes} from './food/shapes.mjs';
import {swatch} from './food/swatches.mjs';
import {glassPane,vanillaModels} from './food/export-vanilla.mjs';
import {polarAssets} from './polar-models.mjs';
import {equipment,fillings,foods as polarFoods} from './polar.mjs';

const ns='foodandfestivities',assets='assets/'+ns+'/';
/** Mugs, bottles and flasks are small next to a plate. */
const vessel=({id,style})=>['mug','bottle'].includes(style)||id==='expedition_flask'?.64:undefined;
// Furniture & Decor draws them as an item frame does, in Fixed with the front to the
// north. On its tables and shelves the scale is 0.6 and the anchor hangs 0.205 blocks
// above the board, so the lowest texel comes to rest there.
/** Sets a model down for a table. Returns whether it stands on a base. The thin ones lie on their back. */
function serve(mesh,size=.88){
  const low=[0,1,2].map(i=>Math.min(...mesh.elements.map(e=>e.from[i])));
  const high=[0,1,2].map(i=>Math.max(...mesh.elements.map(e=>e.to[i])));
  const [w,h,depth]=high.map((v,i)=>v-low[i]),flat=depth<Math.max(w,h)*.45;
  const scale=Math.min(size,12.4/Math.max(w,h,depth));
  // The back of a thin one is level with the back of an ordinary item.
  const z=flat?.5-(8-low[2])*scale:((low[2]+high[2])/2-8)*scale;
  mesh.display={...mesh.display,fixed:{rotation:[0,180,0],scale:[scale,scale,scale],
    translation:[((low[0]+high[0])/2-8)*scale,(8-low[1])*scale-5.44,z].map(v=>+v.toFixed(4))}};
  return !flat;
}

function whole(food,defaults){
  const {id}=food;
  const combined=(...parts)=>parts.flatMap(name=>shapes[name]);
  if(id==='gingerbread_cookie')return [combined('cookie_0','cookie_smile')];
  if(id==='gingerbread_piece')return [combined('leg_0','leg_foot')];
  if(id==='syrup_pancakes')return [combined('plate','pancake_0','butter')];
  if(id==='carp_feast')return [combined('platter','carp_0')];
  if(id==='pierogi'){
    const dumplings=[[-3,-4,2],[3,-4,2],[0,-4,-3]].flatMap(([x,y,z])=>
      shapes.pierog.map(([a,b,c,A,B,C,m])=>[a*.75+x+2,b+y,c*.8+z+1,A*.75+x+2,B+y,C*.8+z+1,m]));
    return [[...shapes.plate,...dumplings]];
  }
  if(id==='hot_cocoa')return [combined('mug_body','mug_cocoa')];
  return defaults(food);
}

/** Writes the models with `put`, which takes a path and bytes, and `json`. Returns the ids of those that stand. */
export function heldDishes({put,json}){
  const standing=[],textures=new Set();
  const show=(id,mesh,food)=>{
    const stands=serve(mesh,vessel(food));
    json(assets+'models/item/'+id+'_held.json',mesh);
    return stands;
  };
  const use=(id,stands,model=id)=>{
    const ref=path=>({type:'minecraft:model',model:ns+':item/'+path});
    json(assets+'items/'+id+'.json',{model:{type:'minecraft:select',property:'minecraft:display_context',
      cases:[{when:'gui',model:ref(id)}],fallback:ref(model+'_held')}});
    if(stands)standing.push(ns+':'+id);
  };
  const foods=catalog.filter(food=>!food.vanilla),models=vanillaModels(foods,whole);
  for(const food of foods){
    const {id}=food,mesh=models[id];
    mesh.parent='minecraft:block/block';
    mesh.display={firstperson_righthand:{rotation:[12,20,-8],translation:[1,3,1],scale:[.64,.64,.64]},
      thirdperson_righthand:{rotation:[30,5,0],translation:[0,3,1],scale:[.55,.55,.55]}};
    if(id==='carp_feast'||id==='burbot_soup'){
      const hand={rotation:[24,18,-6],translation:[-1.6,5.5,0],scale:[.48,.48,.48]};
      mesh.display.firstperson_righthand=mesh.display.firstperson_lefthand=hand;
    }
    for(const name of Object.keys(mesh.textures))if(name!=='particle')textures.add(name);
    use(id,show(id,mesh,food));
  }
  for(const name of textures){
    const mat=name.startsWith('tone_')?'pixel_'+String.fromCharCode(Number(name.slice(5))):name;
    const pixels=mat==='pane'?null:swatch(mat);
    put(assets+'textures/item/'+name+'.png',mat==='pane'?glassPane():pixels?texturePng([pixels]):
      readFileSync(new URL('./food/gear_'+name+'.png',import.meta.url)));
  }
  const stands={};
  for(const [path,bytes] of polarAssets()){
    if(path.endsWith('.png')){
      put(assets+path,bytes);
      continue;
    }
    const id=path.slice('models/item/'.length,-'_held.json'.length);
    stands[id]=show(id,JSON.parse(bytes),polarFoods.find(food=>food.id===id)??{id});
  }
  for(const {id} of polarFoods)use(id,stands[id]);
  for(const id of [...Object.keys(equipment).filter(id=>id.endsWith('_flask')),...fillings.map(id=>'flask_'+id)])use(id,stands.expedition_flask,'expedition_flask');
  return standing;
}
