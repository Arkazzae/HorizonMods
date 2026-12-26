// One continuous band of needles per tier. The baubles and little lights
// are painted directly on the branches, so they don't break the outline.
const atlas=`
3333333333333333
3332222333322233
22L2222222222222
222222222Ra22L22
122211222aa12211
1111100111111111
3333333333334444
2233322223334443
22Ra222222223333
12aa2222L2123332
1111111111112222
888888887777gGGg
76777677RbbbgYYG
76777677bbbbGWWY
66666666aaaagYYG
555555559999gGGg
`;
const palette={
  0:'#174032',1:'#1c4d39',2:'#276646',3:'#317c50',4:'#388057',
  5:'#4c3021',6:'#68412b',7:'#825335',8:'#a57247',
  9:'#75221f',a:'#d83532',b:'#d03a32',R:'#ff7247',
  g:'#bd6f1c',G:'#f2a72f',Y:'#ffd65c',L:'#ffe6a0',W:'#ffdd78',
};
const sizes=[
  // Pot width and height, then [width, height] for each step of the crown.
  ['small','Mała',16,4,3,[[10,3],[7,3],[3,3]],3],
  ['medium','Średnia',32,7,5,[[16,5],[10,2],[13,5],[8,2],[9,4],[5,2]],5],
  ['large','Duża',48,10,6,[[24,7],[16,3],[20,6],[13,3],[15,5],[9,3],[10,4],[5,2]],7],
];
const stars={
  3:[[1,1],[3,1],[1,1]],
  5:[[1,1],[3,1],[5,1],[3,1],[1,1]],
  7:[[1,2],[3,1],[7,1],[3,1],[1,2]],
};

export function trees(emit){
  for(const [key,name,height,pot,rim,steps,star] of sizes){
    const base=height===48?-16:0, parts=[];
    const trunk=height-star-rim-steps.reduce((n,[,h])=>n+h,0);
    let y=base;
    function layer(w,h,side,top=side,depth=w,glow=false,cut=0){
      const faces={};
      for(const dir of ['north','south','east','west','up','down']){
        faces[dir]={texture:'#skin',uv:dir==='up'||dir==='down'?top:side};
      }
      if(cut){
        const edge={texture:'#skin',uv:[12,8,16,11]};
        for(const z of [8-w/2,8+w/2-cut]){
          parts.push({from:[8-w/2+cut,y,z],to:[8+w/2-cut,y+h,z+cut],
            faces:{...faces,east:edge,west:edge}});
        }
        faces.north=faces.south=edge;
        depth-=2*cut;
      }
      parts.push({from:[8-w/2,y,8-depth/2],to:[8+w/2,y+h,8+depth/2],faces,
        ...(glow?{light_emission:15,shade:false}:{})});
      y+=h;
    }
    const red=[8,12,12,16], wood=[0,11,8,16], dark=[0,14,8,16];
    layer(pot,rim-1,key==='small'?red:wood);
    layer(pot+1,1,key==='small'?[8,12,12,14]:[0,11,8,12],dark);
    layer(Math.max(2,Math.floor(pot/3)),trunk,dark);
    let band=0;
    steps.forEach(([w,h],i)=>{
      const plain=i===steps.length-1 || (height>16 && h<=3);
      const side=plain?[12,9,16,11]:[
        [0,0,16,6],[0,6,12,11],[15,0,5,6],[12,6,1,11]
      ][band++];
      layer(w,h,side,[12,6,16,10],w,false,plain?0:Math.round(w*.15));
    });
    for(const [w,h] of stars[star]){
      layer(w,h,w===star?[12,13,16,14]:[13,12,15,13],[12,11,16,12],star===7?2:1,true);
    }
    if(y-base!==height||trunk<=0)throw Error('Incorrect tree height: '+key);
    const lights=[...atlas.replaceAll('\n','')].flatMap((c,i)=>c==='L'?[i]:[]);
    emit(key,name,atlas,parts,.18,palette,'tree_',{height,base,lights});
  }
}
