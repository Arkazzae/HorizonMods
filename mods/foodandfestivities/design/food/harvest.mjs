import {sculpt} from './everyday.mjs';

export const sweets=[
  ['cream_candy_drop','Śmietankowa','f','w','milk'],
  ['mint_candy_drop','Miętowa','T','V','mint'],
  ['raspberry_candy_drop','Malinowa','R','p','berries'],
  ['toffee_candy_drop','Toffi','c','e','syrup'],
  ['everlasting_candy','Cukierek bez końca','J','Q'],
];
function food(id,name,part,style,seconds){
  return {id,name,part,style,kind:style==='bottle'?'drink':'eat',seconds};
}
export const harvest=[
  food('pineapple','Ananas','pineapple','snack',1.6),
  food('sunflower_seeds','Pestki słonecznika','seed','toss',.8),
  food('cactus_juice','Sok z kaktusa','cactus_juice','bottle',1.6),
  ...sweets.map(([id,name])=>food(id,id==='everlasting_candy'?name:'Landrynka '+name.toLowerCase(),id,'candy',.8)),
];

export const harvestShapes={
  seed:[[7,7,6,9,9,10,'pixel_u'],[7,9,6,8,10,10,'pixel_I'],[8,9,6,9,10,10,'pixel_k'],
    [7,7,10,9,9,11,'pixel_k'],[7,8,5,9,9,6,'pixel_i']],
};
// Eat peeled wedges. The crown stays with the plant.
for(let n=0;n<3;n++){
  harvestShapes['pineapple_'+n]=sculpt((x,y,z)=>{
    const dx=Math.abs(x-7.5),dz=Math.abs(z-7.5);
    if(dx>5||dz>3||y<1||y>9||dx+dz>7||dx+y>13||y+dz>11)return;
    const edge=2+n*4+(y+z)%3%2;
    if(n&&x<edge)return;
    if(y===1)return 'pixel_o';
    if(y===2)return (x+z)%3?'pixel_a':'pixel_y';
    if(n&&x===edge)return 'pixel_z';
    return dx<1&&y>4?'pixel_w':(x*5+z+2*y)%7?'pixel_Y':'pixel_y';
  });
}
for(const [id,,dark,light] of sweets){
  const rare=id==='everlasting_candy';
  harvestShapes[id]=sculpt((x,y,z)=>{
    const a=Math.abs(x-7.5),b=Math.abs(y-7.5),c=Math.abs(z-7.5);
    if(a>3||b>3||c>2||a+b>5||a+c>4||b+c>4)return;
    const stripe=(x+y)%5;
    return 'pixel_'+(stripe<2?(rare?'Y':'W'):stripe===2?light:dark);
  });
  harvestShapes[id+'_wrap']=[[11,7,7,13,9,9,'pixel_'+light],[13,6,6,14,10,10,'pixel_'+dark],
    [14,5,6,15,11,10,'pixel_'+light],[15,5,6,16,11,10,'pixel_'+dark]];
}
