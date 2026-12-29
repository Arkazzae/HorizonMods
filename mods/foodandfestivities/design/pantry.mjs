// The pantry: pieces that keep a lot of a few things. The kitchen stations cook straight from them,
// and from every other block in the tag `c:kitchen_storage`, such as the cupboards of Furniture & Decor.
import {leaf,spots} from '../../furnitureanddecor/design/lib/moving.mjs';
import {glasses} from './pantry-models.mjs';

/** The most of one thing that a store takes. */
export const limit=1024;
const game=(...ids)=>ids.map(id=>id.startsWith('#')?'#minecraft:'+id.slice(1):'minecraft:'+id);
const own=(...ids)=>ids.map(id=>'foodandfestivities:'+id);
const wild=(...ids)=>ids.map(id=>({id:'deepwild:'+id,required:false}));

/** `keeps` is the number of kinds that fit in. The `caption` stands in the menu and has to fit on one line. */
export const pantry=[
  {id:'ice_box',en:'Ice Box',pl:'Lodówka',keeps:8,sounds:'spruce_planks',outline:[0,0,0,16,32,15],tall:true,opens:true,
    recipe:['PIP','nCn','PiP'],caption:['Meat, fish, dairy and meals','Mięso, ryby, nabiał i dania'],items:[
      ...game('#meat','#fishes','#eggs','milk_bucket','potion','mushroom_stew','rabbit_stew','beetroot_soup','ice','packed_ice','snowball'),
      ...own('baked_fish','carp_feast','pierogi','polar_pierogi','fern_rolls','stuffed_cap','syrup_pancakes','ice_pancakes','borscht','burbot_soup','glacier_chowder','polar_sorbet','foragers_soup','ink_pasta','chanterelle_scramble','crispy_larvae','burrower_broth','brood_omelette',
        'hot_cocoa','dried_fruit_compote','sulfur_tea','echo_blossom_tea','cactus_juice','snatcher_juice','fish_treat','husky_ration'),
      ...wild('roasted_chanterelle','roasted_oyster_mushroom','raw_larva','brood_eggs','burrower_claw')]},
  {id:'bread_box',en:'Bread Box',pl:'Chlebak',keeps:4,sounds:'spruce_planks',outline:[1,0,3,15,8,13],opens:true,
    recipe:[' S ','SgS','SSS'],caption:['Bread and cakes','Pieczywo i ciasta'],items:[
      ...game('bread','cookie','cake','pumpkin_pie'),
      ...own('gingerbread_cookie','gingerbread_piece','geode_cookie','poppy_seed_roll','honeyberry_bun','frost_bun','bread_with_dripping')]},
  {id:'storage_jars',en:'Storage Jars',pl:'Słoje',keeps:3,sounds:'glass',outline:[.5,0,4,15.5,8,12],opens:true,
    recipe:['SSS','GGG','GGG'],caption:['Wheat, preserves and sweets','Zboże, przetwory i słodycze'],items:[
      ...game('wheat','honey_bottle'),
      ...own('syrup_bottle','dates','gummies','honeyberry','candied_fan','cream_candy_drop','mint_candy_drop','raspberry_candy_drop','toffee_candy_drop','echo_candy','sour_jelly')]},
  {id:'spice_rack',en:'Spice Rack',pl:'Półka z przyprawami',keeps:8,sounds:'spruce_planks',outline:[0,2,0,16,15,5],wall:true,opens:true,
    recipe:['SSS','BBB','SSS'],caption:['Sugar, seeds and spices','Cukier, nasiona i przyprawy'],items:[
      ...game('sugar','cocoa_beans','blaze_powder','nether_wart','wheat_seeds','beetroot_seeds','pumpkin_seeds','melon_seeds','torchflower_seeds'),
      ...own('sunflower_seeds'),...wild('mimosa_seeds','cryo_spores','echo_pollen','echo_stamen')]},
  {id:'herb_rack',en:'Herb Rack',pl:'Wieszak na zioła',keeps:3,sounds:'spruce_planks',outline:[0,2,0,16,16,6],wall:true,
    recipe:['sss','ttt'],caption:['Herbs, flowers, mushrooms','Zioła, kwiaty i grzyby'],items:[
      ...game('#small_flowers','#mushrooms','crimson_fungus','warped_fungus','fern','kelp','dried_kelp'),
      ...own('mint'),...wild('ice_fern','fern_shoot','frost_flower','winter_petal','fan_plate','fan_rim','glowcap','chanterelle','oyster_mushroom','lions_mane','inkcap','coral_fungus')]},
  {id:'vegetable_crate',en:'Vegetable Crate',pl:'Skrzynka na warzywa',keeps:6,sounds:'spruce_planks',outline:[0,0,3,16,9,13],
    recipe:['s s','S S','SSS'],caption:['Vegetables and fruit','Warzywa i owoce'],items:[
      ...game('carrot','potato','baked_potato','poisonous_potato','golden_carrot','beetroot','pumpkin','melon','melon_slice','apple','sweet_berries','glow_berries','chorus_fruit'),
      ...own('pineapple','barrel_cactus'),...wild('snatcher_fruit')]},
];
/** The letters of the recipes. */
export const materials={P:'#minecraft:planks',S:'#minecraft:wooden_slabs',I:['minecraft:ice','minecraft:packed_ice'],C:'minecraft:chest',
  i:'minecraft:iron_ingot',n:'minecraft:iron_nugget',g:'minecraft:gold_nugget',G:'minecraft:glass',B:'minecraft:glass_bottle',s:'minecraft:stick',t:'minecraft:string'};

/** The parts that move with the menu, and where things stand behind them. */
export const pieces={
  ice_box:{hides:true,leaves:[leaf('ice',{hinge:[1,0,14],degrees:-100}),leaf('food',{hinge:[1,0,14],degrees:-100})],
    spots:spots(.46,[[3.6,12,8],[8,12,8],[12.4,12,8],[3.6,3,8],[8,3,8],[12.4,3,8],[12.4,20,8.5],[9.6,20,5]])},
  bread_box:{hides:true,spots:spots(.44,[[4,1,8.4],[8,1,8.8],[12,1,8.4],[6,1,5.6]])},
  storage_jars:{leaves:glasses.jars.map(([x,h,z],i)=>leaf('lid_'+i,{hinge:[x,h,z],axis:'z',degrees:10,slide:[0,1.5,0]}))},
  spice_rack:{leaves:[0,1,2].map(i=>leaf('drawer_'+i,{slide:[0,0,2.5]}))},
};
export const words={
  'store.put':['Put everything in','Włóż wszystko'],
  'store.count':['%s: %s of %s','%s: %s z %s'],
  'store.full':['There is no room for this.','Nie ma na to miejsca.'],
};
