// Dishes that came after the first ones: those of Deepwild, and those of the fields and the lemon tree.
// Their recipes are appended, so the button IDs of the stations stay stable.
export const meals = {
  glacier_chowder: ['Glacier Chowder','Zupa lodowcowa','bowl','bowl_soup',9,10.8],
  polar_pierogi: ['Polar Pierogi','Pierogi polarnika','plate','pierog',10,12],
  echo_blossom_tea: ['Echo Blossom Tea','Napar echokwiatu','mug','mug_tea',2,1.2],
  frost_bun: ['Frost Bun','Szronowa drożdżówka','snack','bun',6,8,'regeneration',8],
  ice_pancakes: ['Ice Pancakes','Lodowe naleśniki','plate','pancake',8,9.6],
  polar_sorbet: ['Polar Sorbet','Polarny sorbet','bowl','bowl_soup',4,3.2,'fire_resistance',60],
  candied_fan: ['Candied Ice Fan','Kandyzowany wachlarz','snack','roll',3,2.4],
  echo_candy: ['Resonant Candy','Landrynki rezonansowe','candy','mint_candy_drop',2,.4,'night_vision',45],
  fern_rolls: ['Fern Rolls','Roladki z paproci','plate','pierog',7,8.4],
  snatcher_juice: ['Snatcher Juice','Sok z Pnączaka','mug','mug_tea',3,2.4],
  stuffed_cap: ['Stuffed Glowcap','Nadziewany kapelusz','plate','pierog',9,10.8],
  foragers_soup: ["Forager's Soup",'Zupa grzybiarza','bowl','bowl_soup',9,10.8],
  ink_pasta: ['Black Pasta','Czarny makaron','plate','pierog',8,9.6],
  chanterelle_scramble: ['Eggs with Chanterelles','Jajecznica z kurkami','plate','pierog',11,13.2],
  crispy_larvae: ['Crispy Larvae','Chrupiące larwy','plate','pierog',8,9.6],
  sour_jelly: ['Sour Jellies','Kwaśne żelki','candy','mint_candy_drop',2,.4],
  burrower_broth: ['Burrower Broth','Rosół z Ryjca','bowl','bowl_soup',8,9.6,'haste',60],
  brood_omelette: ['Brood Egg Omelette','Omlet z jaja robala','plate','pierog',14,16.8],
  geode_cookie: ['Geode Cookie','Ciastko-geoda','snack','cookie',5,4],
  tomato: ['Tomato','Pomidor','snack','apple',3,2.4],
  corn: ['Corn','Kukurydza','snack','loaf',3,1.8],
  cabbage: ['Cabbage','Kapusta','snack','apple',3,1.8],
  strawberry: ['Strawberry','Truskawka','snack','dates',2,1.2],
  lemon: ['Lemon','Cytryna','snack','apple',1,.2],
  tomato_soup: ['Tomato Soup','Pomidorowa','bowl','bowl_soup',8,9.6],
  bigos: ['Bigos','Bigos','bowl','bowl_soup',12,14.4],
  cabbage_rolls: ['Cabbage Rolls','Gołąbki','plate','pierog',13,15.6],
  strawberry_rice: ['Strawberry Rice','Ryż z truskawkami','bowl','bowl_soup',7,8.4],
  roasted_corn: ['Roasted Corn','Pieczona kukurydza','snack','loaf',5,6],
  popcorn: ['Popcorn','Popcorn','bowl','bowl_soup',3,1.2],
  strawberry_shake: ['Strawberry Shake','Koktajl truskawkowy','bottle','syrup_glass',5,4],
  lemonade: ['Lemonade','Lemoniada','bottle','syrup_glass',3,2.4],
};
const soups=['glacier_chowder','foragers_soup','burrower_broth','tomato_soup'];
const pace={plate:2.4,bottle:2};
export const foods=Object.entries(meals).map(([id,[,,style,part]])=>({
  id,style,part,kind:['mug','bottle'].includes(style)||soups.includes(id)?'drink':'eat',seconds:id==='popcorn'?.8:pace[style]??1.6,
}));
/** A whole pizza stands on the table, and everybody takes a piece of it. Each piece feeds this much. */
export const pizza={names:['Pizza','Pizza'],pieces:4,nutrition:5,saturation:6};
export const equipment={
  expedition_flask:['Expedition Flask','Termos wyprawowy'],
  husky_ration:['Husky Trail Ration','Karma wyprawowa dla husky'],
};
export function addPolarRecipes(add,loose){
  const dish=(id,station,items,count=1)=>add('kitchen',id,station,loose(items),(meals[id]?.[1]??equipment[id]?.[1]??pizza.names[1]),count,'shapeless');
  const fish=['cod','salmon'];
  dish('glacier_chowder','cooking',[fish,'milk_bucket','carrot','deepwild:cryo_spores']);
  dish('polar_pierogi','table',['wheat','wheat','egg',fish,'deepwild:ice_fern','bowl']);
  dish('echo_blossom_tea','cooking',['deepwild:echo_stamen','honey_bottle','water_bottle']);
  dish('frost_bun','baking',['wheat','wheat','sugar','deepwild:mimosa_seeds','sweet_berries']);
  dish('ice_pancakes','frying',['wheat','egg','milk_bucket','syrup_bottle','deepwild:frost_flower','bowl']);
  dish('polar_sorbet','table',['pineapple','mint','syrup_bottle','deepwild:winter_petal','bowl']);
  dish('candied_fan','cooking',['deepwild:fan_rim','honey_bottle','sugar'],2);
  dish('echo_candy','table',['sugar','deepwild:echo_pollen'],4);
  dish('husky_ration','table',[fish,'wheat','deepwild:mimosa_seeds'],4);
  dish('fern_rolls','table',['deepwild:fern_shoot','deepwild:fern_shoot',fish,'wheat','bowl']);
  dish('snatcher_juice','cooking',['deepwild:snatcher_fruit','sugar','water_bottle']);
  dish('stuffed_cap','baking',['deepwild:glowcap','deepwild:glowcap','deepwild:fern_shoot','egg','bowl']);
  dish('foragers_soup','cooking',['deepwild:chanterelle','deepwild:oyster_mushroom','deepwild:lions_mane','carrot']);
  dish('ink_pasta','cooking',['deepwild:inkcap','deepwild:inkcap','wheat','wheat','deepwild:oyster_mushroom','bowl']);
  dish('chanterelle_scramble','frying',['egg','egg','deepwild:chanterelle','deepwild:chanterelle','bowl']);
  dish('crispy_larvae','frying',['deepwild:raw_larva','deepwild:raw_larva','wheat','bowl']);
  dish('sour_jelly','table',['deepwild:acid_bucket','sugar','sugar'],4);
  dish('burrower_broth','cooking',['deepwild:burrower_claw','carrot','water_bottle']);
  dish('brood_omelette','frying',['deepwild:brood_eggs','milk_bucket','bowl']);
  dish('geode_cookie','baking',['wheat','honey_bottle','sugar','deepwild:violet_shard','deepwild:rose_shard','deepwild:honey_shard'],2);
  dish('tomato_soup','cooking',['tomato','tomato','tomato','wheat','carrot']);
  dish('bigos','cooking',['cabbage','cabbage','cooked_porkchop',['brown_mushroom','red_mushroom']]);
  dish('cabbage_rolls','baking',['cabbage','rice','cooked_porkchop','tomato','bowl']);
  dish('strawberry_rice','table',['rice','strawberry','strawberry','milk_bucket','bowl']);
  dish('pizza','baking',['wheat','wheat','wheat','tomato','tomato','milk_bucket']);
  dish('roasted_corn','baking',['corn']);
  dish('popcorn','frying',['corn','bowl']);
  dish('strawberry_shake','table',['strawberry','strawberry','milk_bucket','sugar','glass_bottle']);
  dish('lemonade','table',['lemon','lemon','sugar','water_bottle']);
}
