import {harvest} from './food/harvest.mjs';
import {vanilla,vanillaGroups} from './food/vanilla.mjs';
import {drawings,artPalette} from './food/vanilla-art.mjs';
// Hand-drawn stand-ins for everyday foods.
const palette={k:'#342331',r:'#a12124',R:'#d93528',s:'#f96339',w:'#ffefbb',g:'#618d36',G:'#a1c24c',
 b:'#66351d',c:'#a55c28',y:'#d78b37',Y:'#f5be62'};
function drawn(id,name,part,rows){
  return {id,name,part,kind:'eat',style:'snack',rows:rows.trim().split('\n'),palette};
}
// The three portions share the same two-tone wooden rim.
const rim=['.cyyyYyyyyyyc.','..bccyyyyccb..','...bbbbbbbb...'];
const plated={
  pierogi:[
    '.....tttt.....','....tfwwft....','...tfwwffft...','..tfffttttta..',
    '.twfftwwwffta.','tfwftwfftfwffa','tfatfwwftfffta','baatafftattacb',
  ],
  syrup_pancakes:[
    '.....wwY......','...cyYwwYYc...','..yYYyycyYYc..','.byyycccyyyyb.',
    '.cbbbbcycbbbc.','.yYYyycycyYyc.','.cbbbbyycbbbc.','.yYYyycyyyYyc.',
    'byyyyyccyyyycb','bccccccccccccb',
  ],
  carp_feast:[
    '.....ggG......','...cbYwycc..cb','..cywcyYcyccb.',
    '.cyFYcyycYyyb.','bykFycYycYycb.','bcYyycyccyybcb',
    '.gbcccccccb..b','bGggYGGggYYGgb',
  ],
};
const categories=['Przekąski','Napoje','Dania','Pozostałe','Cukierki'];
export const vanillaStart=categories.length;
export const sections=[...categories,...vanillaGroups];
const entries=[
  ['gingerbread_cookie','Piernik','snack','cookie'],
  ['gingerbread_piece','Nóżka ludzika','snack','leg'],
  ['poppy_seed_roll','Makowiec','snack','roll'],
  ['honeyberry_bun','Jagodzianka','snack','bun'],
  ['bread_with_dripping','Chleb ze smalcem','snack','bread'],
  ['baked_fish','Pieczona ryba','snack','fish'],
  ['gummies','Żelki','toss','gummy'],
  ['honeyberry','Miodowe jagody','toss','berry'],
  ['hot_cocoa','Kakao','mug','mug_body'],
  ['dried_fruit_compote','Kompot z suszu','mug','mug_compote'],
  ['sulfur_tea','Siarkowy napar','mug','mug_tea'],
  ['syrup_bottle','Butelka syropu','bottle','syrup_glass'],
  ['pierogi','Pierogi','plate','pierog'],
  ['syrup_pancakes','Naleśniki z syropem','plate','pancake'],
  ['carp_feast','Karp','plate','carp'],
  ['borscht','Barszcz','bowl','bowl_borscht'],
  ['burbot_soup','Zupa z miętusa','bowl','bowl_soup'],
  ['dates','Daktyle','snack','dates'],
  ['blind_fish','Ślepa rybka','snack','caveFish'],
];
export const catalog=[
  ...entries.map(([id,name,style,part])=>({id,name,style,part,
    kind:['mug','bottle','bowl'].includes(style)?'drink':'eat'})),
  drawn('apple','Jabłko','apple',`
.....bb..gggg
......b.gGGg.
......bbgg...
..kkkkbk.kk..
.kssRRRkkRRk.
kswwsRRRRRRrk
kswsRRRRRRRrk
ksRRRRRRRRrrk
kRRRRRRRRrrrk
.kRRRRRRrrrk.
.kRRRrrrrrrk.
..krrrkkrrk..
...kkk..kk...`),
  drawn('bread','Chleb','loaf',`
........bbbb..
......bbyYYyb.
....bbyYwcYYyb
...byYYyycyycb
..bywcyyccyccb
.byYYccyyccbb.
.byYyycyycb...
bywccyycbb....
bYYycccb......
byyycbb.......
.bbbb.........`),
];

for(const item of catalog){
  item.section=['dates','blind_fish','apple','bread'].includes(item.id)?3:
    {snack:0,toss:0,mug:1,bottle:1,plate:2,bowl:2}[item.style];
  if(item.style==='plate'){
    item.rows=[...plated[item.id],...rim];
    item.palette={...palette,t:'#d09d59',f:'#f4d28d',a:'#b07c4a',F:'#ffeda2'};
  }
  item.seconds=item.style==='bottle'?2:item.style==='toss'||item.id==='dates'?.8:1.6;
}

for(const item of harvest){
  catalog.push({...item,section:item.style==='candy'?4:item.style==='bottle'?1:3});
}

// Keep one entry per item, including the two previously modelled staples.
for(const entry of vanilla){
  const current=catalog.find(item=>item.id===entry.id);
  if(current){
    current.vanilla=true;
    current.source=entry.source;
    current.vanillaSection=vanillaStart+entry.section;
    continue;
  }
  catalog.push({...entry,section:vanillaStart+entry.section,vanillaSection:vanillaStart+entry.section,
    rows:drawings[entry.id].rows,palette:artPalette});
}
