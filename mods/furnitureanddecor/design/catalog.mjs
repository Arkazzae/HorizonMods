// One entry per creative item. A second model on a row represents an alternate state.
export const catalog=[];
// Seat height is in sixteenths of a block. Storage uses the matching menu size.
function add(id,en,pl,alt=null,light=0,behavior={}){
  catalog.push({id,en,pl,alt,light,...behavior});
}

for(const [id,en,pl,behavior] of [
  ['chair','Chair','Krzesło',{seat:9}],['table','Table','Stół',{slots:1}],['stool','Stool','Stołek',{seat:10}],
  ['bench','Bench','Ławka',{seat:9}],['cabinet','Cabinet','Szafka',{slots:9}],['shelf','Shelf','Półka',{slots:1}],
  ['desk','Desk','Biurko'],
  ['wardrobe','Wardrobe','Szafa',{slots:27}],['trunk','Trunk','Kufer',{slots:27}],
  ['floor_lamp','Floor Lamp','Lampa stojąca'],['bed','Bed','Łóżko'],
]){
  const name='spruce_'+id;
  const alt=behavior?.slots>1?name+'_open':id==='floor_lamp'?name+'_off':null;
  add(name,'Spruce '+en,pl+' ze świerku',alt,id==='floor_lamp'?12:0,behavior);
}

add('spruce_armchair','Red Armchair','Czerwony fotel',null,0,{seat:10.5});
add('spruce_sofa','Red Sofa','Czerwona kanapa',null,0,{seat:11});
add('rocking_chair','Rocking Chair','Bujany fotel',null,0,{seat:10});
add('winter_rug_small','Winter Rug 2 × 1','Zimowy dywan 2 × 1',null,0,{seat:1});
add('winter_rug','Winter Rug 3 × 2','Zimowy dywan 3 × 2',null,0,{seat:1});
add('winter_rug_square','Winter Rug 3 × 3','Zimowy dywan 3 × 3',null,0,{seat:1});
for(const [colour,en,pl] of [
  ['red','Red','Czerwona'],['green','Green','Zielona'],
  ['navy','Navy','Granatowa'],['cream','Cream','Kremowa'],
])add(colour+'_floor_cushion',en+' Floor Cushion',pl+' poduszka podłogowa',null,0,{seat:5});

for(const [id,en,pl] of [
  ['pedestal','Café Table','Stolik kawiarniany'],
  ['dining','Dining Table','Stół jadalny'],
  ['feast','Christmas Dinner Table','Stół wigilijny'],
])add('table_'+id,en,pl,'table_'+id+'_set');

for(const [id,en,pl] of [
  ['cranberry','Cranberry','Żurawinowy'],['fir','Fir','Świerkowy'],['frost','Frost','Lodowy'],
  ['vanilla','Cream','Kremowy'],['plum','Plum','Śliwkowy'],['ginger','Gingerbread','Piernikowy'],
])add('gift_'+id,en+' Present',pl+' prezent','gift_'+id+'_open');

for(const [id,en,pl] of [
  ['small','Small','Mała'],['medium','Medium','Średnia'],['large','Large','Duża'],
])add('tree_'+id,en+' Christmas Tree',pl+' choinka','tree_'+id+'_off',7);
for(const [id,en,pl] of [
  ['blue','Blue','niebieska'],['red','Red','czerwona'],['green','Green','zielona'],
  ['purple','Purple','fioletowa'],['gold','Golden','złota'],['silver','Silver','srebrna'],
]){
  add('bauble_small_'+id,'Small '+en+' Bauble','Mała '+pl+' bombka','bauble_small_'+id+'_lit');
  add('bauble_large_'+id,'Large '+en+' Bauble','Duża '+pl+' bombka','bauble_large_'+id+'_lit');
}
for(const [id,en,pl,pitch] of [
  ['brass','Brass Bell','Mosiężny dzwonek',1],['silver','Silver Bell','Srebrny dzwonek',1.27],
  ['copper','Copper Bell','Miedziany dzwonek',.8],
])add('bell_'+id,en,pl,null,0,{pitch});
for(const [id,en,pl] of [
  ['diamond','Nordic Stocking','Norweska skarpeta'],['fir','Pine Stocking','Skarpeta z choinką'],
  ['snowflake','Snowflake Stocking','Skarpeta ze śnieżynką'],
])add('stocking_'+id,en,pl,'stocking_'+id+'_filled',0,{slots:1});

for(const [id,en,pl] of [
  ['cream','Cream','Kremowe'],['midnight','Midnight','Granatowe'],
  ['cranberry','Cranberry','Żurawinowe'],['spruce','Spruce','Świerkowe'],
]){
  const key='curtain_'+id;
  add(key,en+' Curtains',pl+' zasłony',key+'_open');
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
