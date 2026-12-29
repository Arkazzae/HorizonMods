// Blocks with states of their own, next to the direction they face: what the states are, which
// model shows each of them and where the piece can be aimed at.
import {facingShapes} from './model.mjs';
import {garlands,windows} from './festive-models.mjs';
import {outlines} from '../exhibits.mjs';

const yes={type:'boolean'},one=(...values)=>({type:'enum',values});
/** `looks` pairs a state with a model. `boxes` gives the outline for each value of one property. */
export const states={
  fir_garland:{
    properties:{mount:one('wall','top'),left:yes,right:yes},start:{mount:'wall',left:'false',right:'false'},
    looks:garlands.map(({mount,left,right,off,name})=>[`alternate=${off},left=${left},mount=${mount},right=${right}`,name]),
    boxes:['mount',{wall:[0,3,0,16,16,4],top:[0,0,2,16,3,14]}],
  },
  flower_box:{
    properties:{mount:one('floor','wall')},start:{mount:'floor'},
    looks:[['mount=floor','flower_box'],['mount=wall','flower_box_hung']],
    boxes:['mount',{floor:[0,0,5,16,8,11],wall:[0,7,0,16,16,6]}],
    solid:{floor:[[0,0,5,16,5,11]],wall:[[0,10,0,16,15,6]]},
  },
  gramophone:{
    properties:{playing:yes},start:{playing:'false'},
    looks:[['playing=false','gramophone'],['playing=true','gramophone']],
  },
  advent_calendar:{
    properties:{opened:one(...Array.from({length:windows+1},(_,n)=>String(n)))},start:{opened:'0'},
    looks:Array.from({length:windows+1},(_,n)=>['opened='+n,'advent_calendar'+(n?'_'+n:'')]),
    light:{properties:['opened'],values:Object.fromEntries(Array.from({length:windows+1},(_,n)=>[n,Math.ceil(n/3)])),default:0},
  },
};
/** Pieces with many small parts that stand as one plain box. */
const whole=[0,0,0,16,16,16];
const plain={
  kitchen_counter:whole,kitchen_drawers:whole,kitchen_shelves:whole,kitchen_corner:whole,kitchen_sink:whole,wall_cupboard:[0,1,0,16,16,8],
};
/** The models of a block that are neither its first nor its alternate one. */
export const further=item=>(states[item.id]?.looks??[]).map(([,name])=>name).filter(name=>![item.id,item.alt].includes(name));

const table=(property,boxes)=>{
  const all=Object.entries(boxes).map(([value,list])=>[value,facingShapes(list).values]);
  return {properties:['facing',property],
    values:Object.fromEntries(all.flatMap(([value,sides])=>Object.entries(sides).map(([dir,list])=>[dir+','+value,list])))};
};
/** The outline and the solid parts, where they differ from the boxes of the model. */
export function shapesOf(id){
  if(outlines[id])return {shapes:facingShapes([outlines[id]])};
  if(plain[id])return {shapes:facingShapes([plain[id]]),collision_shapes:facingShapes([plain[id]])};
  const {boxes,solid}=states[id]??{};
  if(!boxes)return {};
  const [property,sides]=boxes,wrap=Object.fromEntries(Object.entries(sides).map(([value,box])=>[value,[box]]));
  return {shapes:table(property,wrap),...solid?{collision_shapes:table(property,solid)}:{}};
}
