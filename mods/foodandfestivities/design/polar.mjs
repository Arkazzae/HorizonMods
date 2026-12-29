// Polar recipes are appended so existing station button IDs stay stable.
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
};
export const fillings=['glacier_chowder','hot_cocoa','borscht','burbot_soup','dried_fruit_compote','sulfur_tea'];
export const foods=Object.entries(meals).map(([id,[,,style,part]])=>({
  id,style,part,kind:style==='mug'||['glacier_chowder','foragers_soup','burrower_broth'].includes(id)?'drink':'eat',seconds:style==='plate'?2.4:1.6,
}));
export const equipment={
  expedition_flask:['Expedition Flask','Termos wyprawowy'],
  insulated_flask:['Insulated Flask','Termos izolowany'],
  husky_ration:['Husky Trail Ration','Karma wyprawowa dla husky'],
  fish_treat:['Fish Treat','Rybny przysmak'],
};
export function addPolarRecipes(add,loose){
  const dish=(id,station,items,count=1)=>add('kitchen',id,station,loose(items),meals[id]?.[1]??equipment[id][1],count,'shapeless');
  const fish=['cod','salmon'];
  dish('glacier_chowder','stove',[fish,'milk_bucket','carrot','deepwild:cryo_spores','bowl']);
  dish('polar_pierogi','table',['wheat','wheat','egg',fish,'deepwild:ice_fern','wooden_plate']);
  dish('echo_blossom_tea','stove',['deepwild:echo_stamen','honey_bottle','water_bottle']);
  dish('frost_bun','oven',['wheat','wheat','sugar','deepwild:mimosa_seeds','sweet_berries']);
  dish('ice_pancakes','hotplate',['wheat','egg','milk_bucket','syrup_bottle','deepwild:frost_flower','wooden_plate']);
  dish('polar_sorbet','table',['pineapple','mint','syrup_bottle','deepwild:winter_petal','bowl']);
  dish('candied_fan','stove',['deepwild:fan_rim','honey_bottle','sugar'],2);
  dish('echo_candy','table',['sugar','deepwild:echo_pollen'],4);
  dish('insulated_flask','table',['expedition_flask','deepwild:fan_plate']);
  dish('husky_ration','table',[fish,'wheat','deepwild:mimosa_seeds'],4);
  dish('fish_treat','table',['angler:burbot','deepwild:ice_fern'],2);
  dish('fern_rolls','table',['deepwild:fern_shoot','deepwild:fern_shoot',fish,'wheat','wooden_plate']);
  dish('snatcher_juice','stove',['deepwild:snatcher_fruit','sugar','water_bottle']);
  dish('stuffed_cap','oven',['deepwild:glowcap','deepwild:glowcap','deepwild:fern_shoot','egg','wooden_plate']);
  dish('foragers_soup','stove',['deepwild:chanterelle','deepwild:oyster_mushroom','deepwild:lions_mane','carrot','bowl']);
  dish('ink_pasta','stove',['deepwild:inkcap','deepwild:inkcap','wheat','wheat','deepwild:oyster_mushroom','wooden_plate']);
  dish('chanterelle_scramble','hotplate',['egg','egg','deepwild:chanterelle','deepwild:chanterelle','wooden_plate']);
  dish('crispy_larvae','hotplate',['deepwild:raw_larva','deepwild:raw_larva','wheat','wooden_plate']);
  dish('sour_jelly','table',['deepwild:acid_bucket','sugar','sugar'],4);
  dish('burrower_broth','stove',['deepwild:burrower_claw','carrot','water_bottle','bowl']);
  dish('brood_omelette','hotplate',['deepwild:brood_eggs','milk_bucket','wooden_plate']);
  dish('geode_cookie','oven',['wheat','honey_bottle','sugar','deepwild:violet_shard','deepwild:rose_shard','deepwild:honey_shard'],2);
}
