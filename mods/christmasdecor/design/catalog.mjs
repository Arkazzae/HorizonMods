// One entry per creative item. A second model on a row is an empty-hand toggle.
export const catalog=[];
function add(id,en,pl,alt=null,light=0){
  catalog.push({id,en,pl,alt,light});
}

for(const [id,en,pl] of [
  ['chair','Chair','Krzesło'],['table','Table','Stół'],['stool','Stool','Stołek'],
  ['bench','Bench','Ławka'],['cabinet','Cabinet','Szafka'],['shelf','Shelf','Półka'],
  ['armchair','Armchair','Fotel'],['bookcase','Bookcase','Regał'],['desk','Desk','Biurko'],
  ['wardrobe','Wardrobe','Szafa'],['sofa','Sofa','Kanapa'],['trunk','Trunk','Kufer'],
  ['floor_lamp','Floor Lamp','Lampa stojąca'],['bed','Bed','Łóżko'],
])add('spruce_'+id,'Spruce '+en,pl+' ze świerku',null,id==='floor_lamp'?12:0);

for(const [id,en,pl] of [
  ['pedestal','Café Table','Stolik kawiarniany'],
  ['dining','Dining Table','Stół jadalny'],
  ['feast','Christmas Dinner Table','Stół wigilijny'],
])add('table_'+id,en,pl,'table_'+id+'_set');

for(const [id,en,pl] of [
  ['cranberry','Cranberry','Żurawinowy'],['fir','Fir','Świerkowy'],['frost','Frost','Lodowy'],
  ['vanilla','Cream','Kremowy'],['plum','Plum','Śliwkowy'],['ginger','Gingerbread','Piernikowy'],
])add('gift_'+id,en+' Present',pl+' prezent');

for(const [id,en,pl] of [
  ['small','Small','Mała'],['medium','Medium','Średnia'],['large','Large','Duża'],
])add('tree_'+id,en+' Christmas Tree',pl+' choinka',null,7);
for(const [id,en,pl] of [
  ['blue','Blue','niebieska'],['red','Red','czerwona'],['green','Green','zielona'],
  ['purple','Purple','fioletowa'],['gold','Golden','złota'],['silver','Silver','srebrna'],
]){
  add('bauble_small_'+id,'Small '+en+' Bauble','Mała '+pl+' bombka');
  add('bauble_large_'+id,'Large '+en+' Bauble','Duża '+pl+' bombka');
}
for(const [id,en,pl] of [
  ['brass','Brass Bell','Mosiężny dzwonek'],['silver','Silver Bell','Srebrny dzwonek'],
  ['copper','Copper Bell','Miedziany dzwonek'],
])add('bell_'+id,en,pl);
for(const [id,en,pl] of [
  ['diamond','Nordic Stocking','Norweska skarpeta'],['fir','Pine Stocking','Skarpeta z choinką'],
  ['snowflake','Snowflake Stocking','Skarpeta ze śnieżynką'],
])add('stocking_'+id,en,pl,'stocking_'+id+'_filled');

for(const [id,en,pl] of [
  ['cream','Cream','Kremowe'],['midnight','Midnight','Granatowe'],
  ['cranberry','Cranberry','Żurawinowe'],['spruce','Spruce','Świerkowe'],
]){
  const key='curtain_'+id;
  add(key,en+' Curtains',pl+' zasłony',key+'_open');
  add(key+'_glass',en+' Curtains with Glass',pl+' zasłony z szybą',key+'_open_glass');
}
for(const [id,en,pl,pane] of [
  ['frost','Frosted Glass','Szronowe szkło','Szronowa szyba'],
  ['spruce','Frosted Window','Okno ze szronem','Szyba ze szronem'],
  ['gingerbread','Gingerbread Window','Piernikowe okno','Piernikowa szyba'],
  ['stained','Stained Glass','Witraż','Szyba witrażowa'],
  ['holly','Holly Glass','Szkło z ostrokrzewem','Szyba z ostrokrzewem'],
  ['star','Star Glass','Szkło z gwiazdą','Szyba z gwiazdą'],
]){
  add('glass_'+id,en,pl);
  add('glass_'+id+'_pane',en+' Pane',pane);
}

add('advent_candles','Advent Candles','Świecznik adwentowy','advent_candles_unlit',13);
add('simple_wreath','Christmas Wreath','Wieniec świąteczny','simple_wreath_plain');
add('brick_chimney','Chimney','Komin');
add('brick_fireplace','Fireplace','Kominek','brick_fireplace_unlit',15);
add('brick_hearth','Fireplace with Chimney','Kominek z kominem','brick_hearth_unlit',15);
for(const [id,en,pl] of [
  ['lantern','Lanterns','Lampiony'],['house','Snowy Houses','Zaśnieżone domki'],
  ['stocking','Stockings','Skarpety'],['bulbs','Coloured Bulbs','Kolorowe żarówki'],
  ['globe','Globes','Kule'],['star','Paper Stars','Papierowe gwiazdy'],['icicles','Icicles','Sople'],
])add('strand_'+id,en+' on a String',pl+' na sznurze',null,11);
