import {garden} from './garden.mjs';
import {shapes} from './food/shapes.mjs';
import {swatch} from './food/swatches.mjs';
// Each tile is 16 pixels across. The preview and exported block models
// use the same face UVs, measured in sixteenths of one block.
const tiles={};
function tile(name,palette,rows){
  const colors=palette.split(' ').map(hex=>hex==='-'?null:'#'+hex);
  if(rows.length!==16||rows.some(row=>row.length!==16))throw Error('Bad tile '+name);
  tiles[name]=[...rows.join('')].map(key=>colors[parseInt(key,16)]);
}
const timber='301d16 44291a 593921 6d4527 80532e 936239 a97442 bd8953 dba967';
const planks=[
  '6666556667666676','5544445444554444','4344443344445544','2223222222222322',
  '6666676666656666','4544544444455444','4444333444444434','2222222222322222',
  '6676666556666656','4444455444445544','3444334444433444','2223222222222222',
  '6666666766666666','4544445554444455','4443444444334444','2222222222322222',
];
tile('spruce',timber,planks);
tile('floor','231410 321e16 3c251a 472b1f 523326 593729 613f2e 714c35 916346',planks);
tile('frame',timber,[
  '3555555555555552','5211111111111124','5112222222222114','4123334433333214',
  '5124443334444214','4123333333343213','4121111111111213','4124455444454214',
  '5123433344433214','4123333343333213','4121111111111214','4124445544444214',
  '4123333444333214','4112222222222114','3211111111111123','2333333333333332',
]);
tile('board','583023 783f24 95552b af6d38 c18449 d59b58 e4b36b f3c887 fde4ae',[
  '3333333333333333','3777766677776672','3655556555655552','3655544555555552',
  '3555555555566552','3444444444444442','3666667666666662','3555556655554452',
  '3455655555455552','3555555555555552','3444444444444442','3666676666666762',
  '3566655555555652','3555555544555552','3455555555554452','2222222222222221',
]);
// The top five columns form one dumpling at countertop scale.
// Reserve a second strip below for the potato filling.
tile('pastry','c48e4c e6b774 f6d496 ffe6b4 d89b36 f4ba48 ffd870',[
  '2322223322232232','2233222223322223','2221222122212221','1111111111111111',
  '2332323233232322','2223222322222222','2122212221222212','1111111111111111',
  '6566565656656665','5655556555565555','5455554554554555','4454455455444554',
  '6556666566565656','5655655565556555','5554555554455545','4455544455445444',
]);
tile('runner','761523 a11c24 bb272c da3733 f15845 c68557 ffe6b7 fff7df',[
  '1233333212333332','1232233212322332','1226622212266222','1267762212677622',
  '1226622212266222','1222222212222222','1566666515666665','1222122212221222',
  '1233333212333332','1226622212266222','1267762212677622','1677776216777762',
  '1267762212677622','1226622212266222','1566666515666665','0111111001111110',
]);
tile('brick','422628 66362e 78392c 904734 a65137 bc6944 d47c54',[
  '5555455055455550','4443344044443440','3333233033223330','1111111111111111',
  '5450555554505555','4430444434404433','3320333323303333','1111111111111111',
  '5554555055554550','4344444044344440','3233333033333230','1111111111111111',
  '5550545545505455','3440444344404444','2330333332303332','1111111111111111',
]);
const metal='18181d 27252b 343238 46444c 5a5860 73717a 8f8e93 b1b3af';
tile('iron',metal,[
  '5444445454444544','4333333333333332','4323333333233332','4333233333332332',
  '3323333333333332','4333333323333322','4333333333333332','4332333333332332',
  '4333333333233332','3333332333333332','4333333333332332','4333233333333332',
  '4333333323333332','4323333333332332','4333332333333332','2222222222222221',
]);
tile('range',metal,[
  '2555555555555551','5100000000000014','5034444444444304','5042333333332404',
  '5043011111103404','5043112222113404','5043123113213404','5043121111213404',
  '5043121111213404','5043123113213404','5043112222113404','5043011111103404',
  '5042333333332404','5032222222222304','4100000000000013','1333333333333331',
]);
tile('copper','53241b 733220 934324 b85a31 ce6b39 e38648 f59e5c ffbe78',[
  '6666676666666766','5545554555555554','4444344443444444','3333333333333333',
  '6666666666766666','4544454444554454','4343343444443444','3344333334333333',
  '3233333332333333','2221222222221222','2222221222222222','1111111111111111',
  '5444455554455544','3433443444344344','3333332333323333','2222212222222222',
]);
tile('coals','21191b 4c2122 7e2c19 b04017 eb5313 ff8c16 ffca37 fff4a2',[
  '0000000000000000','0000000000000000','0000000000000000','0000001000000000',
  '0000002000000000','0000103000001000','0100204000002000','0200305300103000',
  '0302456500204300','0433567533405400','1455676566546531','2557655567667653',
  '1756443445445631','1322221123222221','0011112111121100','0000000000000000',
]);
tile('bark','46281e 583520 6d4429 80532f 965e35 a76d40 ba844e',[
  '3334543223455543','3444432123444433','2333221112333322','1211001211001122',
  '2244345432345432','2332344333444321','1233223233322112','5111112111122345',
  '4443223455443454','3321123444332333','2210123333211122','0112211001122110',
  '3234544333234554','2344333232333443','2233322112233322','1111210011122111',
]);
tile('rings','46281e 704328 975a34 b67b47 ce965a e4b470 f3d18e',[
  '1011110101110110','1245554555455421','1454444444444551','1543333333334451',
  '1543555555533450','0443544444553451','1543543334453441','1543543434453451',
  '1543543434453451','0443543334453450','1543544444553441','1543555555533451',
  '1544333333334451','1444444444444451','1255554555545521','0111010110111110',
]);
// Open gaps and darker veins keep the canopy readable from underneath.
tile('frond','- 20442a 2b5931 346b35 47803b 5b933e 79a444',[
  '3420233442303453','4320345421002442','2102432232331023','3233210235420034',
  '4531132454212344','3320234320133542','0234422100344230','0343220345421302',
  '3431132453210234','2310243321043443','3202432002343210','4323210344520033',
  '3421034552303244','2102343231024342','0244320323343210','2433100345421032',
]);
tile('sand','c9a163 d9b675 e6ca8b f3db9a',[
  '2222322222122222','2222222222222223','2222212222223222','2122222222222222',
  '2222222322122222','2223222222222221','2222222222223222','2222221222222222',
  '3222222222221222','2222212222222222','2222222322222222','2221222222222322',
  '2222222222122222','2222232222222222','2322222222222122','2222222212222222',
]);
tile('fruit','4f2417 7c2914 a53a12 ca5210 ec7717 ffaa22 ffd862',[
  '5565445456454355','6454346453543364','5343245342433253','4242234232322242',
  '3231123211211132','2120012100100021','5554564556544355','6453453645453264',
  '5342342534342253','4242232423231142','3231121322121132','2120010211010021',
  '5665654556645456','4554543445534345','3443432334423234','2332321223312123',
]);
tiles.plate=swatch('plate');
export {tiles};

// South is the working side of a station.
function cube(x,y,z,w,h,d,material,overrides={}){
  const faces={};
  for(const [dir,width,height] of [
    ['east',d,h],['west',d,h],['up',w,d],['down',w,d],['south',w,h],['north',w,h],
  ]){
    const [key,u,v]=overrides[dir]??[material,0,0];
    faces[dir]={texture:'#'+key,uv:[u,v,u+width,v+height]};
  }
  return {from:[x,y,z],to:[x+w,y+h,z+d],faces};
}
const wooden_plate=shapes.plate.map(([x,y,z,X,Y,Z])=>cube(x,y,z,X-x,Y-y,Z-z,'plate'));
// A folded half-moon with a single higher row over the filling.
const table_dumpling=[
  cube(5,0,7,5,1,2,'pastry',{south:['pastry',0,2]}),
  cube(6,0,9,3,1,1,'pastry',{south:['pastry',1,3]}),
  cube(6,1,7,3,1,2,'pastry',{up:['pastry',1,4],south:['pastry',1,1]}),
];
const table=[
  cube(0,0,0,16,2,16,'spruce'),
  cube(0,2,0,16,12,2,'spruce'),
  ...[0,14].map(x=>cube(x,2,2,2,12,13,'spruce',{[x?'east':'west']:['frame',1,2]})),
  cube(2,2,2,12,1,13,'board'),
  cube(2,8,2,12,6,12,'frame',{south:['spruce',2,1]}),
  cube(3,9,14,10,4,1,'spruce'),
  cube(6,10,15,4,1,1,'iron',{south:['copper',4,0]}),
  cube(0,14,0,16,2,16,'board',{south:['board',0,2]}),
  cube(2,3,5,7,3,8,'runner'),
  cube(3,6,6,5,1,6,'board'),
  cube(10,3,6,3,3,6,'spruce'),
  cube(10,6,4,3,1,10,'iron'),
  cube(10,7,4,3,1,10,'board'),
];
function grate(y){
  return [
    cube(3,y,13,10,4,1,'coals',{south:['coals',3,9]}),
    ...[4,7,10].map(x=>cube(x,y,14,1,4,1,'iron')),
  ];
}
const oven=[
  cube(0,0,0,16,2,16,'iron'),
  cube(0,2,0,16,5,13,'brick',{up:['iron',0,0]}),
  cube(0,7,0,16,5,2,'brick'),
  ...[0,13].map(x=>cube(x,7,2,3,5,11,'brick')),
  cube(0,12,0,16,2,13,'brick'),
  ...[0,13].map(x=>cube(x,2,13,3,12,3,'brick',{south:['brick',x,0]})),
  ...grate(2),
  cube(3,6,13,10,1,3,'iron'),
  cube(3,7,2,10,5,1,'coals',{south:['coals',3,5]}),
  cube(3,12,13,10,2,2,'brick',{south:['brick',3,0]}),
  ...[3,12].map(x=>cube(x,11,14,1,1,2,'brick')),
  cube(0,14,0,16,2,16,'iron',{up:['range',0,0]}),
  cube(3,12,15,10,2,1,'iron'),
];
const hotplate=[
  cube(0,0,0,16,2,16,'iron'),
  cube(0,2,0,16,9,13,'iron',{east:['range',1,3],west:['range',1,3]}),
  ...[0,13].map(x=>cube(x,2,13,3,9,3,'iron')),
  ...grate(2),
  cube(3,6,13,10,5,2,'iron',{south:['iron',0,9]}),
  cube(4,8,15,8,1,1,'copper'),
  cube(0,11,0,16,1,16,'iron',{up:['range',0,0]}),
];
export const liquids={borscht:'beetroot',hot_cocoa:'cocoa',dried_fruit_compote:'compote',
  syrup_bottle:'syrup',gummies:'jam',sulfur_tea:'sulfur',burbot_soup:'broth'};
const stove=[
  ...hotplate,
  cube(3,12,3,10,1,10,'copper'),
  ...[2,13].flatMap(a=>[
    cube(a,12,2,1,4,12,'copper'),cube(3,12,a,10,4,1,'copper'),
  ]),
  ...[0,14].map(x=>cube(x,15,6,2,1,4,'iron')),
];
const trunk=[cube(0,0,0,16,16,16,'bark',{up:['rings',0,0],down:['rings',0,0]})];
const leaves=[cube(0,0,0,16,16,16,'frond')];
const cluster=[
  cube(7,12,7,2,4,2,'bark'),
  cube(4,5,4,8,7,8,'fruit'),
  cube(6,2,6,4,3,4,'fruit'),
];

// World positions in blocks. A fruit occupies the air block directly
// below its leaf, so harvesting it never removes part of the crown.
export const palmLayout=[
  ...Array.from({length:6},(_,y)=>['trunk',0,y,0]),
  ['leaves',0,6,0],['leaves',0,7,0],
];
for(const [x,z] of [[0,1],[1,0],[0,-1],[-1,0]]){
  palmLayout.push(
    ['leaves',x,6,z],['leaves',x,7,z],
    ['leaves',x-z,6,z+x],['leaves',2*x,6,2*z],
    ['cluster',x-z,5,z+x],
  );
  if(z!==1)palmLayout.push(['leaves',3*x,6,3*z],['leaves',3*x,5,3*z],['leaves',4*x,5,4*z]);
  if(x)palmLayout.push(['leaves',2*x,6,x],['leaves',2*x,5,x]);
}
export const blocks=Object.fromEntries(Object.entries({table,table_dumpling,oven,stove,hotplate,wooden_plate,trunk,leaves,cluster,...garden(cube,tiles)}).map(([id,elements])=>{
  const textures={};
  for(const e of elements)for(const {texture} of Object.values(e.faces)){
    const name=texture.slice(1);
    textures[name]='christmasfestivities:block/'+name;
  }
  textures.particle=Object.values(textures)[0];
  return [id,{textures,elements}];
}));

// The browser moves these parts separately. Static models use the first
// stirring pose, rounded to the closest block model rotation.
export function servedPot(dish){
  const prefix='christmasfestivities:block/';
  const textures={...blocks.stove.textures,board:prefix+'board',spruce:prefix+'spruce',liquid:prefix+liquids[dish]};
  const tilt=part=>({...part,rotation:{axis:'z',origin:[11,15,8],angle:-22.5}});
  const elements=[...blocks.stove.elements,cube(3,14,3,10,1,10,'liquid'),
    tilt(cube(10.5,13,7.5,1,9,1,'spruce')),tilt(cube(10.45,22,7.45,1.1,1,1.1,'board'))];
  return {textures,elements};
}
