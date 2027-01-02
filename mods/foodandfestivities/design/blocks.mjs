import {garden} from './garden.mjs';
import {models as fields,tiles as fieldTiles} from './fields.mjs';
// Each tile is 16 pixels across. Face UVs are measured in sixteenths of a block.
const tiles={};
function tile(name,palette,rows){
  const colors=palette.split(' ').map(hex=>hex==='-'?null:'#'+hex);
  if(rows.length!==16||rows.some(row=>row.length!==16))throw Error('Bad tile '+name);
  tiles[name]=[...rows.join('')].map(key=>colors[parseInt(key,16)]);
}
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
tile('fruit','4f2417 7c2914 a53a12 ca5210 ec7717 ffaa22 ffd862',[
  '5565445456454355','6454346453543364','5343245342433253','4242234232322242',
  '3231123211211132','2120012100100021','5554564556544355','6453453645453264',
  '5342342534342253','4242232423231142','3231121322121132','2120010211010021',
  '5665654556645456','4554543445534345','3443432334423234','2332321223312123',
]);
Object.assign(tiles,fieldTiles);
export {tiles};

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
export const blocks=Object.fromEntries(Object.entries({trunk,leaves,cluster,...garden(cube,tiles),...fields}).map(([id,elements])=>{
  const textures={};
  for(const e of elements)for(const {texture} of Object.values(e.faces)){
    const name=texture.slice(1);
    textures[name]='foodandfestivities:block/'+name;
  }
  textures.particle=Object.values(textures)[0];
  return [id,{...fields[id]?{render_type:'minecraft:cutout'}:{},textures,elements}];
}));
