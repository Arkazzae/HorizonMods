// The pantry, drawn like the kitchen of Furniture & Decor. Whatever moves is a model of its own, and
// so is whatever fills a jar: shelves, jars and hooks are empty until somebody uses them.
import {block,cross,dark,pack,plain as colour,publish,sunken,wood} from '../lib/paint.mjs';
import {art,copper,cast,cut,iron,linen,oak,pair,panel,plain,post,shades,spruce,stone,upright} from '../lib/kitchen-kit.mjs';

const cork=shades('6b4a24 8f6a38 b48c50 cfa96a');

// ------------------------------------------------------------------------ the ice box
// Frost creeps over the door of the compartment for the ice.
const cold=art(spruce,
  'FFf76656766fFF','Ff000000000054','f50cCnCcncC064','540CenccneC0f4','650CcnCCncc0fF','540ccnCencC0ff',
  '65666666666654','5F45f4553F45f3','3f23F2322f32F2');
const store=art(spruce,
  '77667776677766','76541765417654','65541655416553','nMnnMnnnMn7654','mmmmmmmmmm6543','75531654307553','76541765416654','65541755417654',
  '65430655416543','75541764417553','76541655317654','nMnnMnnnMn6654','mmmmmmmmmm6543','65531754417553','65541655416543','33221332213322');
const zinc=art(stone,
  '5555555555555','4333333333333','4323332333233','4333333333333','4332333333323','4333333323333','4323333333333','4333332333233',
  '4333333333333','4333233333323','4323333323333','4333333333333','4332333333233','4333333323333','4323332333333','2222222222222');
const latch=y=>[block(13,y,14,1,3,1,iron,{north:null}),block(12,y+1,15,2,1,1,iron,{north:null})];
const iceDoor=(y,face)=>[block(1,y,13,14,face().length,1,plain(spruce,'65432'),{south:face,north:cut(zinc)}),...latch(y+(y>16?3:7))];
const iceBox=[
  ...pair(1,12,x=>pair(1,10,z=>block(x,0,z,3,2,3,post,{up:null}))),
  block(0,30,0,16,2,15,wood,{down:dark}),
  ...pair(0,15,x=>pair(2,16,y=>block(x,y,0,1,14,13,upright,{up:null,down:null,south:dark,[x?'west':'east']:cut(zinc)}))),
  ...pair(2,16,y=>block(1,y,0,14,14,1,cut(zinc,0,1),{up:null,down:null,east:null,west:null,north:wood})),
  ...[2,19,29].map(y=>block(1,y,1,14,1,12,cut(zinc,1,1),{east:null,west:null,north:null,south:dark})),
  // A rack of iron bars half way up, and a block of ice under the lid.
  block(1,11,1,14,1,10,cut(art(cast,'32')),{up:cut(art(cast,'3.')),down:cut(art(cast,'1.')),east:null,west:null,north:null}),
  {from:[2,20,2],to:[8,27,10],faces:Object.fromEntries([['south',[2,5,8,12]],['up',[2,2,8,10]],['east',[4,5,12,12]]].map(([side,uv])=>[side,{texture:'minecraft:block/packed_ice',uv}]))},
];

// ---------------------------------------------------------------------- the bread box
const boxEnd=art(oak,'5455454454','4544554443','4455444543','4344443432','2122112121');
const hood=art(oak,'677676676776','545544545454','434443434344','212121221212');
const boards=art(oak,'455565554555','554544455444','444455544445','344333443344','121112211211');
const breadBox=[
  block(1,0,3,14,1,10,plain(oak,'53221'),{up:cut(art(oak,'5455455455455','4454445444544','4545545554554','3433343433343'))}),
  ...pair(1,14,x=>[block(x,1,3,1,5,10,cut(boxEnd),{down:null}),block(x,6,3,1,1,9,cut(boxEnd,1,0),{down:null}),block(x,7,3,1,1,7,cut(boxEnd,2,0),{down:null})]),
  block(2,7,3,12,1,7,cut(hood),{up:cut(hood),down:cut(art(oak,'0')),east:null,west:null}),
  block(2,1,3,12,6,1,cut(art(oak,'1111','0101')),{up:null,down:null,east:null,west:null,north:cut(boards)}),
];
// The lid is a roll of slats, light, mid and dark in turn. Each one is a model that runs along the track.
const slat=rows=>block(2,0,0,12,1,1,cut(art(oak,rows)),{east:null,west:null});
const slats={slat_0:[slat('777677767776')],slat_1:[slat('543545434544')],slat_2:[slat('211212112121')],
  grip:[block(6,0,1,4,1,1,copper,{north:null})]};
/** The slats when shut, from the lowest to the highest, and the way they take: points as [y, z]. */
export const roll={slats:['slat_2','slat_1','slat_0','slat_2','slat_1','slat_0'],track:[[1,11],[5,11],[6,10],[6,3]]};
const at=way=>{
  const {track}=roll;
  for(let i=1;i<track.length;i++){
    const [a,b]=[track[i-1],track[i]],length=Math.hypot(b[0]-a[0],b[1]-a[1]);
    if(way<=length||i===track.length-1)return a.map((v,k)=>v+(b[k]-v)*way/length);
    way-=length;
  }
};
export const moved=(boxes,by)=>boxes.map(e=>({...e,from:e.from.map((v,i)=>v+by[i]),to:e.to.map((v,i)=>v+by[i])}));
/** The slats of the lid, pushed up by `way` pixels. */
export const lid=way=>roll.slats.flatMap((name,i)=>{
  const [y,z]=at(i+way);
  return [name,...i?[]:['grip']].map(part=>[part,[0,y,z]]);
});

// -------------------------------------------------------------------------- the jars
// Glass as in the windows of the game: a bright edge, a streak of light and nothing in between.
const glass=art([],'GgggG','G...g','G.G.h','gG..h','g...h','g...h','hhhhh');
const low=art([],'GgggG','G...g','G.G.h','gG..h','g...h','hhhhh');
const small=art([],'GgG','g.h','hhh'),slim=art([],'Gg','gh','hh');
/** Each jar with its corner, its width and the height under the lid. */
export const glasses={
  jars:[[.5,7,5],[5.5,7,7],[10.5,6,4]],
  spices:[[1,6,1,3],[5,6,1,3],[9,6,1,3],[12,6,1,3],[2,11,1,3],[6,11,1,2],[9,11,1,3],[13,11,1,2]],
};
const cloth=art(linen,'02120','24542','15451','24542','02120'),frill=art(linen,'24042');
const corked=(x,y,z)=>block(x,y,z,5,1,5,plain(cork,'32210'),{up:art(cork,'33323','32332','23323','33232','23322')});
const covers=[corked,corked,(x,y,z)=>block(x,y,z,5,1,5,frill,{up:cloth,down:null})];
const jars=glasses.jars.map(([x,h,z])=>block(x,0,z,5,h,5,h===7?glass:low,{down:null,up:null}));
const lids=Object.fromEntries(glasses.jars.map(([x,h,z],i)=>['lid_'+i,[covers[i](x,h,z)]]));

// -------------------------------------------------------------------- the spice rack
const little=art(spruce,'7664','5yY3','4332');
const spiceRack=[
  block(1,3,0,14,12,1,sunken('w',true),{down:null}),
  ...pair(0,15,x=>block(x,2,0,1,12,5,upright)),
  block(1,2,0,14,4,4,dark,{up:wood,east:null,west:null,north:null}),
  block(1,10,1,14,1,4,wood,{east:null,west:null,north:null}),
  ...glasses.spices.flatMap(([x,y,z,w])=>[block(x,y,z,w,3,w,w===3?small:slim,{down:null,up:null}),block(x,y+3,z,w,1,w,plain(cork,'32210'))]),
];
const drawers=Object.fromEntries([1,6,11].map((x,i)=>['drawer_'+i,[panel(x,2.5,4,little),block(x,2.5,1,4,2,3,dark,{north:null,south:null})]]));

// --------------------------------------------------------------------- the herb rack
/** The hooks, as the point from which a bunch hangs. */
export const hooks=[3,8,13].map(x=>[x,14,2.5]);
const herbRack=[
  block(0,14,0,16,2,1,wood),...hooks.map(([x])=>block(x-1,14,1,2,1,3,upright,{north:null})),
  ...hooks.flatMap(([x,y,z])=>cross(x,y-2,z,art([],'t','T'))),
];

// --------------------------------------------------------------------- the crate
const crateSide=art(spruce,'766676676667','5n55455545n4','433343334332','ssssssssssss','676667666766','5n54555455n3','334333433233','211121112111');
const crateEnd=art(spruce,'6766766676','5545554554','4334333433','ssssssssss','7667666766','5455545545','3343334333');
const crate=[
  block(1,0,3,14,1,10,wood),
  ...pair(2,13,z=>block(2,0,z,12,8,1,crateSide,{east:null,west:null,up:cut(art(spruce,'6766')),down:cut(art(spruce,'22'))})),
  ...pair(1,14,x=>block(x,1,3,1,7,10,crateEnd,{north:null,south:null,down:null,up:cut(art(spruce,'6','7','6'))})),
  ...pair(0,14,x=>pair(1,13,z=>block(x,0,z,2,9,2,post))),
];

// ------------------------------------------------------------------ what fills a jar
// The side of a filling is four pixels wide and six high. Below it comes the top.
const patterns={
  grain:[['3212','2321','1232','2123','3212','1221'],['2323','3132','2321','1232']],
  liquid:[['3332','2221','2221','2211','2211','1111'],['3333','3332','3332','3322']],
  sweets:[['3221','2132','1321','3213','2132','1121'],['3223','2132','3221','2132']],
  fruit:[['2331','1221','3122','2213','1331','1221'],['2331','1213','3322','2131']],
};
const fill=(kind,tones)=>({kind,tones:shades(tones)});
/** Grain, syrup, sweets and fruit in the colours of their items. The last one is for things of other mods. */
export const fills={
  'minecraft:wheat':fill('grain','8b6b24 b08c33 d5b94b ecdb7c'),
  'minecraft:honey_bottle':fill('liquid','c26a08 e08a14 f5a623 ffd35c'),
  'foodandfestivities:rice':fill('grain','bfb08a d9ceae efe7cf ffffff'),
  'foodandfestivities:popcorn':fill('fruit','c9962e f0cf6c fff0bc ffffff'),
  'foodandfestivities:syrup_bottle':fill('liquid','6a2b0c 8f3f12 b8591c e08a3c'),
  'foodandfestivities:dates':fill('fruit','3b1a0c 5d2c14 82421f ad6535'),
  'foodandfestivities:gummies':fill('sweets','a31f3a d23b57 f0647c ffa6b4'),
  'foodandfestivities:honeyberry':fill('fruit','8a1f12 bb3a1c e06a2a f7ab4f'),
  'foodandfestivities:candied_fan':fill('sweets','3b2a86 5a46b4 8370d8 b7a8f3'),
  'foodandfestivities:cream_candy_drop':fill('sweets','c2a37a dcc49c efdfc0 fff6e2'),
  'foodandfestivities:mint_candy_drop':fill('sweets','3c9076 63b899 98dcc0 d6f7ea'),
  'foodandfestivities:raspberry_candy_drop':fill('sweets','8d1c4e b93470 de5f98 f7a4c6'),
  'foodandfestivities:toffee_candy_drop':fill('sweets','6e3a12 95551e bd7a33 e3aa5f'),
  'foodandfestivities:echo_candy':fill('sweets','0f4a5a 1b7386 35a5b4 86e0e2'),
  'foodandfestivities:sour_jelly':fill('sweets','5c7a10 8dac1a b8d62c e3f27c'),
  'minecraft:sugar':fill('grain','b9c2c4 d3dbdd eaeff0 ffffff'),
  'minecraft:cocoa_beans':fill('grain','3f1f0f 5e3118 854a28 ab6d40'),
  'minecraft:blaze_powder':fill('grain','b3560a dd8413 f8b52b ffe678'),
  'minecraft:nether_wart':fill('grain','4b0a10 73121a 9d2129 c9454a'),
  'minecraft:wheat_seeds':fill('grain','2f6a1e 4d8f2c 74b044 a6d46f'),
  'minecraft:beetroot_seeds':fill('grain','7b5f3c 9d7d53 bf9f70 dcc294'),
  'minecraft:pumpkin_seeds':fill('grain','a89a63 cbbd85 e5dba9 f8f1cf'),
  'minecraft:melon_seeds':fill('grain','241a14 3d2e24 5c483a 85705d'),
  'minecraft:torchflower_seeds':fill('grain','4a1f5c 6d3a7d a45a3c e0913f'),
  'foodandfestivities:sunflower_seeds':fill('grain','1f1f22 3f3c3a 77706a c9c2b6'),
  'deepwild:mimosa_seeds':fill('grain','8a5a16 b98322 e0ae3a f8d873'),
  'deepwild:cryo_spores':fill('grain','3f7ea8 6bb0d2 a4d9ec e2f8ff'),
  'deepwild:echo_pollen':fill('grain','0f5f63 1d9391 45c8bd a5f3e6'),
  'deepwild:echo_stamen':fill('grain','34205f 55388e 8460c0 bb9cec'),
  '':fill('grain','6d5232 8f7048 b39365 d3b88d'),
};
/** The sheets with all fillings, and where the side and the top of each one are. */
export function filling(skin,mod){
  const names=Object.keys(fills),drawn=names.map(name=>{
    const {kind,tones}=fills[name],[side,top]=patterns[kind];
    return [{from:[0,0,0],to:[4,6,4],faces:{south:art(tones,...side)(),up:art(tones,...top)()}}];
  });
  const {sheets,models}=pack(drawn),sheetOf=i=>'fills_'+String.fromCharCode(97+i);
  sheets.forEach(({used},i)=>skin(sheetOf(i),Array.from(used,p=>colour(p??null))));
  return names.map((name,i)=>{
    const [{faces:{south,up}}]=models[i];
    return {name,side:[mod+':block/'+sheetOf(south.texture),south.uv],top:[mod+':block/'+sheetOf(up.texture),up.uv]};
  });
}

/** Every piece as a whole, for the hand and the inventory, and its parts. Names with a slash are parts. */
export function pantryModels(emit,skin,mod){
  const parts=(id,body,moving)=>({[id]:[...body,...Object.values(moving).flat()],['pantry/'+id+'_body']:body,
    ...Object.fromEntries(Object.entries(moving).map(([part,boxes])=>['pantry/'+id+'_'+part,boxes]))});
  for(const [name,models] of Object.entries({
    ice_box:parts('ice_box',iceBox,{ice:iceDoor(20,cold),food:iceDoor(3,store)}),
    pantry:{
      bread_box:[...breadBox,...lid(0).flatMap(([part,by])=>moved(slats[part],by))],'pantry/bread_box_body':breadBox,
      ...Object.fromEntries(Object.entries(slats).map(([part,boxes])=>['pantry/bread_box_'+part,boxes])),
      ...parts('storage_jars',jars,lids),...parts('spice_rack',spiceRack,drawers),herb_rack:herbRack,
      vegetable_crate:crate,
    },
  }))publish(name,models,emit,skin,undefined,mod);
}
