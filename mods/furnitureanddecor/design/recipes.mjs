// Everything the carpentry table makes, in the order of its tabs. A recipe lists the
// nine cells of the grid. The table takes the items from the inventory, wherever they are.
const materials={
  plank:'spruce_planks',slab:'spruce_slab',log:['spruce_log','stripped_spruce_log'],fence:'spruce_fence',
  leaves:'spruce_leaves',bonemeal:'bone_meal',sapling:'spruce_sapling',flowerpot:'flower_pot',berries:'sweet_berries',
  glowstone:'glowstone_dust',ice:['ice','packed_ice'],pane:'glass_pane',
  redcandle:'red_candle',redcarpet:'red_carpet',goldcarpet:'yellow_carpet',iron:'iron_ingot',gold:'gold_ingot',
  bottle:'glass_bottle',
  copper:'copper_ingot',goldnugget:'gold_nugget',ironnugget:'iron_nugget',coppernugget:'copper_nugget',
  redwool:'red_wool',greenwool:'green_wool',bluewool:'blue_wool',whitewool:'white_wool',
};
for(const dye of ['red','green','blue','white','yellow','orange','purple','brown','black'])materials[dye]=dye+'_dye';
materials.sky='light_blue_dye';

const row=(id,cells,count=1)=>{
  const slots=cells.split('/').flatMap(line=>line.trim().split(/ +/)).map(name=>
    name==='.'?[]:[materials[name]??name].flat().map(item=>'minecraft:'+item));
  if(slots.length!==9)throw Error(id+' needs nine cells');
  return {id,slots,count};
};
const wools=[['red','redwool'],['green','greenwool'],['navy','bluewool'],['cream','whitewool']];

/** `icon` is the block on the tab. */
export const tabs=[
  {id:'furniture',icon:'spruce_chair',en:'Furniture',pl:'Meble',recipes:[
    row('spruce_chair','stick . . / plank redcarpet plank / stick . stick'),
    row('spruce_table','slab redcarpet slab / stick . stick / stick . stick'),
    row('spruce_stool','. greenwool . / slab slab slab / stick . stick'),
    row('spruce_bench','. . . / slab slab slab / plank stick plank'),
    row('spruce_cabinet','plank plank plank / plank coppernugget plank / plank plank plank'),
    row('china_cabinet','slab pane slab / plank pane plank / plank chest plank'),
    row('coat_rack','slab slab slab / plank plank plank / coppernugget . coppernugget'),
    row('spruce_shelf','. . . / slab slab slab / stick . stick'),
    row('spruce_desk','slab slab slab / plank crafting_table plank / stick . stick'),
    row('spruce_wardrobe','plank plank plank / coppernugget chest coppernugget / plank plank plank'),
    row('spruce_trunk','slab slab slab / plank chest plank / ironnugget iron ironnugget'),
    row('spruce_bed','. . whitewool / redwool redwool plank / plank plank plank'),
    row('spruce_armchair','plank redwool . / plank redwool plank / stick coppernugget stick'),
    row('spruce_sofa','redwool redwool redwool / plank slab plank / stick coppernugget stick'),
    row('rocking_chair','stick greenwool . / plank redwool plank / slab slab slab'),
    row('table_pedestal','slab redcarpet slab / . log . / . slab .'),
    row('table_dining','plank redcarpet plank / slab slab slab / fence . fence'),
    row('table_feast','plank redcarpet plank / plank plank plank / log . log'),
  ]},
  {id:'kitchen',icon:'kitchen_counter',en:'Kitchen',pl:'Kuchnia',recipes:[
    row('kitchen_counter','slab slab slab / plank chest plank / plank coppernugget plank'),
    row('kitchen_drawers','slab slab slab / coppernugget chest coppernugget / plank plank plank'),
    row('kitchen_shelves','slab slab slab / plank . plank / plank chest plank'),
    row('kitchen_corner','slab slab slab / plank plank slab / plank slab .'),
    row('kitchen_sink','. iron . / stone bucket stone / plank whitewool plank'),
    row('kitchen_island','slab slab slab / plank plank plank / fence . fence'),
    row('wall_cupboard','plank plank plank / coppernugget chest coppernugget / slab slab slab'),
    row('ice_box','plank ice plank / ironnugget chest ironnugget / plank iron plank'),
    row('bread_box','. slab . / slab coppernugget slab / slab slab slab'),
    row('storage_jars','slab slab slab / glass glass glass / glass glass glass'),
    row('spice_rack','slab slab slab / bottle bottle bottle / slab slab slab'),
    row('herb_rack','stick stick stick / string string string / . . .'),
    row('vegetable_crate','stick . stick / slab . slab / slab slab slab'),
  ]},
  {id:'fabrics',icon:'winter_rug',en:'Fabrics',pl:'Tkaniny',recipes:[
    row('winter_rug_small','. . . / redcarpet goldcarpet redcarpet / . . .'),
    row('winter_rug','redcarpet goldcarpet redcarpet / redcarpet goldcarpet redcarpet / . . .'),
    row('winter_rug_square','redcarpet redcarpet redcarpet / redcarpet goldcarpet redcarpet / redcarpet redcarpet redcarpet'),
    ...wools.map(([id,wool])=>row(id+'_floor_cushion',`. string . / ${wool} feather ${wool} / . . .`)),
    ...[['cream','whitewool'],['midnight','bluewool'],['cranberry','redwool'],['spruce','greenwool']].map(([id,wool])=>
      row('curtain_'+id,`stick stick stick / ${wool} . ${wool} / ${wool} . ${wool}`)),
    ...[['diamond','bluewool'],['fir','greenwool'],['snowflake','redwool']].map(([id,wool])=>
      row('stocking_'+id,`string . . / whitewool . . / ${wool} ${wool} .`)),
  ]},
  {id:'ornaments',icon:'painting_fox',en:'Paintings and ornaments',pl:'Obrazy i ozdoby',recipes:[
    row('painting_cabin','green white blue / painting painting painting / . brown .'),
    row('painting_ship','orange purple brown / painting . painting / . . .'),
    row('painting_lake','sky white green / painting . painting / . . .'),
    row('painting_forest','blue white brown / painting . painting / . . .'),
    row('painting_birches','white red black / . painting . / . painting .'),
    row('painting_fox','. orange . / . painting . / . white .'),
    row('painting_cake','. red . / . painting . / . brown .'),
    row('painting_mushrooms','. red . / . painting . / . green .'),
    row('wall_clock','. goldnugget . / goldnugget clock goldnugget / . goldnugget .'),
    row('mantel_clock','. goldnugget . / plank clock plank / slab slab slab'),
    row('cuckoo_clock','slab feather slab / plank clock plank / stick goldnugget stick'),
    row('grandfather_clock','plank clock plank / plank gold plank / plank plank plank'),
    row('mirror','goldnugget goldnugget goldnugget / goldnugget pane goldnugget / goldnugget iron goldnugget'),
    row('snow_globe','. glass . / glass sapling glass / slab snowball slab'),
    row('gramophone','. gold . / goldnugget jukebox goldnugget / slab slab slab'),
    row('flower_box','. . . / slab dirt slab / slab slab slab'),
    row('trophy_board','. coppernugget . / slab plank slab / . coppernugget .'),
    row('display_stand','stick . stick / slab coppernugget slab / . . .'),
    row('weapon_rack','ironnugget slab ironnugget / ironnugget slab ironnugget / ironnugget slab ironnugget'),
    row('folk_vase','poppy cornflower dandelion / blue flowerpot white / . . .'),
    row('book_stack','. book . / . book . / . book .'),
    row('desk_globe','green paper blue / goldnugget paper goldnugget / . slab .'),
    ...[['brass','gold'],['silver','iron'],['copper','copper']].map(([id,metal])=>
      row('bell_'+id,`. redwool . / . ${metal} . / . ${metal}nugget .`)),
  ]},
  {id:'light',icon:'candelabra',en:'Light and fire',pl:'Światło i ogień',recipes:[
    row('spruce_floor_lamp','whitewool torch whitewool / . fence . / slab slab slab'),
    row('table_lamp','. whitewool . / . torch . / . slab .'),
    row('candelabra','candle candle candle / goldnugget gold goldnugget / . gold .'),
    row('wall_sconce','. candle . / . gold . / . goldnugget .'),
    row('advent_candles','redcandle leaves redcandle / leaves string leaves / redcandle leaves redcandle'),
    row('brick_fireplace','slab slab slab / bricks campfire bricks / bricks iron bricks'),
    row('brick_hearth','slab bricks slab / bricks campfire bricks / bricks iron bricks'),
    row('brick_chimney','bricks . bricks / . . . / bricks . bricks',4),
    ...[['lantern','lantern . lantern'],['house','slab glowstone slab'],['stocking','redwool glowstone redwool'],
      ['bulbs','red glowstone green'],['globe','glass glowstone glass'],['star','goldnugget glowstone goldnugget'],
      ['icicles','ice glowstone ice']].map(([id,pendants])=>row('strand_'+id,`string string string / ${pendants} / . . .`,2)),
  ]},
  {id:'christmas',icon:'gift_cranberry',en:'Christmas',pl:'Święta',recipes:[
    row('tree_small','. leaves . / . sapling . / . glowstone .'),
    row('tree_medium','. leaves . / leaves glowstone leaves / . sapling .'),
    row('tree_large','leaves glowstone leaves / leaves glowstone leaves / . sapling .'),
    row('simple_wreath','leaves leaves leaves / leaves berries leaves / . redwool .'),
    row('fir_garland','. . . / leaves string leaves / glowstone berries glowstone',4),
    row('mistletoe','. string . / leaves redwool leaves / . bonemeal .'),
    row('advent_calendar','red paper green / cookie cookie cookie / cookie sugar cookie'),
    ...[['cranberry','red'],['fir','green'],['frost','sky'],['vanilla','white'],['plum','purple'],['ginger','orange']].map(([id,dye])=>
      row('gift_'+id,`paper string paper / paper ${dye} paper / paper paper paper`)),
    ...[['blue','blue'],['red','red'],['green','green'],['purple','purple'],['gold','goldnugget'],['silver','ironnugget']].flatMap(([id,dye])=>[
      row('bauble_small_'+id,`. string . / . ${dye} . / . glass .`,4),
      row('bauble_large_'+id,`. string . / glass ${dye} glass / . . .`,4),
    ]),
  ]},
  {id:'glass',icon:'glass_stained',en:'Glass',pl:'Szkło',recipes:
    [['frost','snowball'],['spruce','stick'],['gingerbread','cookie'],['stained','red yellow blue'],
      ['holly','berries'],['star','goldnugget']].flatMap(([id,extra])=>{
      const mark=extra.includes(' ')?extra:`. ${extra} .`;
      return [row('glass_'+id,`glass . glass / ${mark} / glass . glass`,4),
        row('glass_'+id+'_pane',`pane . pane / ${mark} / pane . pane`,4)];
    })},
];

/** The table itself comes from an ordinary crafting table. */
export const table={type:'minecraft:crafting_shaped',category:'misc',pattern:['sis','ptp','p p'],
  key:{s:'minecraft:spruce_slab',i:'minecraft:iron_ingot',p:'minecraft:spruce_planks',t:'minecraft:crafting_table'},
  result:{id:'furnitureanddecor:carpentry_table',count:1}};

export const labels={
  craft:['Craft','Wykonaj'],missing:['Missing items','Brakuje rzeczy'],full:['Inventory full','Brak miejsca'],
};
/** What the clocks say. Hours and minutes follow. */
export const time=['It is %s:%s','Jest %s:%s'];
/** What an Advent calendar says when it stays closed. */
export const advent={
  tomorrow:['The next window opens tomorrow.','Następne okienko otworzysz jutro.'],
  done:['All the windows are open.','Wszystkie okienka są już otwarte.'],
};
