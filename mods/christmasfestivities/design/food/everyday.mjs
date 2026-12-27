// The same 16-pixel grid as the festive foods. Each row runs along X.
// Slice the solids at the bite marks, then join adjacent pixels into boxes.
export function sculpt(material){
  const boxes=[];
  for(let y=0;y<16;y++){
    const strips=new Map();
    for(let z=0;z<16;z++){
      for(let x=0;x<16;){
        const mat=material(x,y,z);
        if(!mat){x++;continue;}
        const start=x++;
        while(x<16&&material(x,y,z)===mat)x++;
        const key=[start,x,mat].join(',');
        const last=strips.get(key);
        if(last&&last[5]===z)last[5]++;
        else{
          const strip=[start,y,z,x,y+1,z+1,mat];
          strips.set(key,strip);
          boxes.push(strip);
        }
      }
    }
  }
  return boxes;
}

function apple(stage){
  // Two lobes around a shallow stem socket, narrowing towards the base.
  const profile=[
    [2,3,3],[2,3,4,4],[3,4,4,5,5],[3,4,5,5,5],
    [3,4,5,5,5],[3,4,5,5,5],[3,4,5,5,5],[3,4,4,5,5],[2,3,4,4],
  ];
  const fruit=sculpt((x,y,z)=>{
    const row=profile[y],d=Math.floor(Math.abs(z-7.5));
    const radius=row?.[row.length-1-d]??0;
    if(Math.abs(x-7.5)>radius)return;
    const edge=stage===1?[6,5,4,4,5,5,4,4,5,6][z-3]:[3,3,2,2,3,2,2,3,3,3][z-3];
    if(stage&&(stage===2||x<8)){
      const cut=edge+(stage===1?Math.max(0,x-5):0);
      if(y>cut)return;
      if(y===cut)return 'apple_flesh';
      if(y===cut-1&&x>3&&x<12&&z>3&&z<12)return 'dough';
    }
    if(y===8&&x>=7&&x<=8&&d<2)return;
    if(z===12&&((x===5&&y===6)||(x===6&&y===6)||(x===5&&y===5)))return 'apple_shine';
    if(y<=1)return 'ribbon';
    return 'apple_skin';
  });
  if(stage<2)fruit.push(
    [8,8,7,9,11,8,'leather'],[7,11,7,9,12,8,'leather'],
    [9,10,7,11,11,9,'vine'],[10,11,6,13,12,9,'vine'],
    [12,12,6,14,13,8,'leaf'],[11,12,7,12,13,8,'leaf']);
  if(stage===2)fruit.push([7,4,7,8,4.25,8,'leather'],[9,3,8,10,3.3,9,'leather']);
  return fruit;
}

function loaf(stage){
  const edge=[3,2,1,1,1,2,3,4];
  return sculpt((x,y,z)=>{
    const d=Math.floor(Math.abs(z-7.5));
    if(y>=edge.length||d>=[3,4,4,4,4,4,3,2][y])return;
    const end=edge[y]+Math.max(0,d-1)+(y===7?1:0);
    if(x<end||x>=16-end)return;
    if(stage){
      const cut=(stage===1?5:9)+[0,0,1,1,0,1,1,0][z-4]+(y===4?1:0);
      if(x<cut)return;
      if(x===cut&&y>0&&y<7&&d<3)return (y+z)%6?'dough':'pancake_in';
    }
    if(y===0||y===1&&d===3)return 'bread_crust';
    const score=x+Math.floor((z-6)/2);
    if(y>=5&&z>=5&&z<=10&&[5,8,11].includes(score))return y>=6?'dough':'pancake_in';
    return y>=5?'bun':y>=3?'loaf_gold':'roll_crust';
  });
}

function dates(stage){
  const clusters=[[5,6,8],[6,2,10],[10,2,9]];
  return clusters.slice(stage).flatMap(([x,y,z])=>[
    [x-1,y-2,z-1,x+1,y+3,z+1,'leather'],
    [x-2,y-1,z-1,x-1,y+2,z+1,'roll_crust'],
    [x+1,y-1,z-1,x+2,y+2,z+1,'leather'],
    [x-1,y-1,z+1,x+1,y+2,z+2,'roll_crust'],
    [x-1,y+1,z+2,x,y+2,z+2.2,'ginger_crumb'],
    [x,y+3,z,x+1,y+4,z+1,'olive'],
  ]);
}

function caveFish(stage){
  const body=sculpt((x,y,z)=>{
    const radius=[0,2,3,3,4,4,4,4,3,3,2,2,1][x]??0;
    const h=Math.abs(y-6.5),d=Math.abs(z-7.5);
    if(h>radius||d>Math.min(2,radius)||h+d>radius+1)return;
    const cut=[0,5,9][stage]+Number(y===7||y===8||stage===2&&y>8);
    if(x<cut)return;
    if(stage&&x===cut)return 'fish_flesh';
    return y>=7?'fish_pink':'fish_rose';
  });
  body.push([13,5,7,14,9,9,'fish_rose'],[14,4,7,16,7,9,'fish_pink'],[14,7,7,16,10,9,'fish_pink']);
  if(stage<2)body.push([6,11,7,9,12,9,'fish_rose'],[7,6,10,10,8,11,'fish_rose']);
  if(!stage)body.push([3,8,10,4,9,10.2,'snow'],[1,6,10,3,7,10.18,'fish_rose']);
  return body;
}

export const everyday={};
for(const [id,shape] of Object.entries({apple,loaf,dates,caveFish})){
  for(let n=0;n<3;n++)everyday[id+'_'+n]=shape(n);
}
