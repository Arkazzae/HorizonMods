// The head of the Brood Mother of Deepwild on a shield of dark oak. It has the paints and the measures of the head that
// she wears herself, see `mother.mjs` in the design of Deepwild. Asleep, and awake after a click.
import {ahead,flat as plain,hex,ink,plate,shade,spine,stained} from '../../../deepwild/design/brood-warrens/bug.mjs';
import {block,dark,grid,publish,sunken} from './paint.mjs';

/** Where the head hangs, measured from its place on the mother. */
const HANG=[8,-17,-6];
const NAMES={south:'front',north:'back',east:'left',west:'right',up:'up',down:'down'};
/** A box of the mother, in her own measures. Her pictures are seen from another corner than those of a block. */
function part(from,to,paint,skip=[],extra={}){
  const [x,y,z]=from.map((v,i)=>v+HANG[i]),[w,h,d]=to.map((v,i)=>v-from[i]);
  const look=(side,fw,fh)=>grid(fw,fh,(a,b)=>{
    const u=side==='north'||side==='east'?fw-1-a:a,v=side==='down'?fh-1-b:b;
    const at={south:[from[0]+u+.5,to[1]-v-.5,to[2]],north:[from[0]+u+.5,to[1]-v-.5,from[2]],
      east:[to[0],to[1]-v-.5,from[2]+u+.5],west:[from[0],to[1]-v-.5,from[2]+u+.5],
      up:[from[0]+u+.5,to[1],from[2]+v+.5],down:[from[0]+u+.5,from[1],from[2]+v+.5]}[side];
    const colour=paint(u,v,fw,fh,NAMES[side],at);
    return colour&&hex(colour);
  });
  return block(x,y,z,w,h,d,look,Object.fromEntries(skip.map(side=>[side,null])),extra);
}
const hinge=(turn,at)=>({rotation:{...turn,origin:at.map((v,i)=>v+HANG[i])}});

const face=(u,v,w,h,side,at)=>{
  if(side!=='front')return stained(106,38,24)(u,v,w,h,side,at);
  const x=Math.min(u,w-1-u);
  if(v>7&&x>3)return v===8&&x===4?ink('bone',5):ink('gum',v===8?.7:0);
  return ink('bone',3.5+shade(107,1.2)(u,v,w,h,side,at)+(x===6?.8:x>1&&x<5&&v<7?-.7:0));
};
const lens=(u,v)=>ink('acid',[4.6,3.9,3][v]??3),lids=(u,v)=>ink('bone',v===1?1.6:3.4);
function mother(awake){
  const parts=[
    part([-7,25,8],[7,37,19],face,['north']),
    part([-8,35,8],[8,39,20],plate(108,4.2),['north']),
  ];
  for(const s of [1,-1]){
    for(const [x,y,z] of [[5,33,18.2],[6.6,30,16],[6.6,34,13.5]]){
      const r=awake?1.5:1.65;
      parts.push(part([s*x-r,y-r,z-r],[s*x+r,y+r,z+r],awake?lens:lids,[],awake?{light_emission:6}:{}));
    }
    const span=(a,b)=>s>0?[a,b]:[-b,-a],[a,b]=span(3,7),[c,d]=span(2,4.5);
    const jaw=hinge({axis:'y',angle:awake?s*24:0},[s*6,27,16]);
    parts.push(part([a,24,15],[b,28,23],spine(110,ahead(13,28)),['north'],jaw),
      part([c,24.5,21],[d,27.5,28],spine(111,ahead(15,28)),[],jaw));
  }
  // Three horns behind the hood. On her they lean back, but here is a wall.
  for(const [i,[x,lean,wide,long]] of [[0,0,6,13],[5,34,5,11],[-5,34,5,11]].entries()){
    const paint=spine(112+i,([,at])=>(at-36)/long,2.6),half=Math.round(long*.62),turn=hinge({axis:'z',angle:-Math.sign(x)*lean},[x,36,9]);
    parts.push(part([x-wide/2,35,8],[x+wide/2,35+half,10],paint,['down'],turn),
      part([x-wide/4,35+half,8.2],[x+wide/4,35+long,9.8],paint,['down'],turn));
  }
  return parts;
}
const gilt=(side,w,h)=>grid(w,h,(x,y)=>side!=='south'?'b1':x===0||x===w-1?'b1':y===0?'b3':'b2');
/** A shield with a sunken field, and a brass plate below. */
const board=[
  block(0,9,0,16,15,2,dark),block(1,5,0,14,4,2,dark,{up:null}),block(3,2,0,10,3,2,dark,{up:null}),block(5,0,0,6,2,2,dark,{up:null}),
  block(1,10,2,14,13,.5,sunken('w',true),{north:null}),block(2,6,2,12,4,.5,sunken('w',true),{north:null,up:null}),
  block(4.5,2.5,2,7,3,.6,gilt,{north:null}),
];
export const broodModels=(emit,skin)=>publish('brood',{trophy_brood_mother:[...board,...mother(false)],trophy_brood_mother_awake:[...board,...mother(true)]},emit,skin);
