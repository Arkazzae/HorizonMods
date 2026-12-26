// Branches taper both towards the tip and out from the trunk. Keep the
// lights on the ends of the boughs, clear of the dark band underneath.
const atlas=`
4343343344334334
3333233323333332
3222222322332233
2221222222222122
1211112111221111
1101111101111011
0011001000100100
7778778878887787
6667777666777776
5656666566656566
5555555555555555
aaRRbbbaGGYYggGG
abbbbbaaGYYYggGG
abbbbbaaGYYGggGG
999aaaa9gggggggg
01123344LLWWWWLL`;
const palette={
  0:'#102e28',1:'#184633',2:'#225939',3:'#2e7045',4:'#418451',
  5:'#4c3021',6:'#68412b',7:'#825335',8:'#a57247',
  9:'#75221f',a:'#aa2425',b:'#d83b31',R:'#ff7751',
  g:'#bd6f1c',G:'#f2a72f',Y:'#ffd65c',L:'#ffe6a0',W:'#fff6cd',
};
const sizes=[
  // Total height, pot, then diameter and height of each whorl.
  ['small','Mała',16,5,3,[[11,4],[7,3],[3,2]],3],
  ['medium','Średnia',32,8,5,[[18,7],[14,6],[10,5],[5,3]],5],
  ['large','Duża',48,11,6,[[28,9],[23,8],[18,7],[13,6],[7,4]],7],
];
const stars={3:[1,3,1],5:[3,3,5,1,1],7:[1,3,5,7,3,1,1]};

export function trees(emit){
  for(const [key,name,height,pot,rim,steps,star] of sizes){
    const base=height===48?-16:0, parts=[];
    const trunk=height-star-rim-steps.reduce((n,[,h])=>n+h,0);
    const small=height===16;
    function box(x,y,z,w,h,d,side,top=side,glow=false){
      const faces={};
      for(const dir of ['north','south','east','west','up','down']){
        faces[dir]={texture:'#skin',uv:dir==='up'||dir==='down'?top:side};
      }
      parts.push({from:[x,y,z],to:[x+w,y+h,z+d],faces,...(glow?{light_emission:15,shade:false}:{})});
    }
    const red=[0,11,8,15],wood=[0,7,12,11],gold=[8,11,12,15],light=[8,15,10,16];
    const center=(w,y,h,t)=>box(8-w/2,y,8-w/2,w,h,w,t);
    center(pot,base,rim-1,small?red:wood);
    center(pot+1,base+rim-1,1,small?gold:[0,7,10,8]);
    center(Math.floor(pot/2),base+rim,trunk,[0,9,12,11]);
    let y=base+rim+trunk;
    for(const [i,[width,h]] of steps.entries()){
      const r=width/2, arm=Math.max(1,Math.round(r*.47)), cut=Math.max(1,Math.round(r*.26));
      const top=[0,0,12,3];
      // A central branch and a shorter pair on each face.
      const layer=(radius,low,tall,reach,uv)=>{
        const inner=radius-reach;
        box(8-inner,low,8-inner,inner*2,tall,inner*2,uv,top);
        for(const sign of [-1,1]){
          const a=sign<0?8-radius:8+inner;
          box(8-arm,low, a,arm*2,tall,reach,uv,top);
          box(a,low,8-arm,reach,tall,arm*2,uv,top);
        }
      };
      const lower=Math.ceil(h*.52);
      if(width<=5)center(width,y,h,[0,0,6,6]);
      else{
        layer(r,y,lower,cut,[0,2,12,7]);
        center((r-cut)*2-1,y+lower,h-lower,[0,0,10,5]);
        for(let side=0;side<4;side++){
          const bit=(u,v,radius,n,colour,lit=false)=>{
            let x=u-n/2,z=radius-.15,w=n,d=small?.55:1;
            for(let j=0;j<side;j++)[x,z,w,d]=[-z-d,x,d,w];
            box(x+8,y+v,z+8,w,n,d,colour,colour,lit);
          };
          const sign=(side+i)%2?-1:1;
          const n=small?1:width>=18?2.5:2;
          bit(sign*(arm-n/2-.4),lower-n,r,n,(i+side)%3===1?gold:red);
          bit(-sign*(arm-.8),lower-1,r,1,light,true);
          if(width>=13){
            bit(-sign*(r-cut-1.6),.5,r-cut,2,i%2?red:gold);
            bit(sign*(r-cut-1),lower-1,r-cut,1,light,true);
          }
        }
      }
      y+=h;
    }
    const depth=small?1:2;
    for(const w of stars[star]){
      box(8-w/2,y++,8-depth/2,w,1,depth,w===star?[8,12,12,13]:[9,11,11,12],gold,true);
    }
    if(y-base!==height||trunk<=0)throw Error('Incorrect tree height: '+key);
    emit(key,name,atlas,parts,.18,palette,'tree_',{height,base,lights:[]});
  }
}
