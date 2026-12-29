// A fir garland that goes on from block to block, a sprig of mistletoe and an Advent calendar.
import {overlay,shadow,swag} from './greenery.mjs';
import {block,clamp,cross,drawing,flat,grid,hash,mat,publish,sheet} from './paint.mjs';

// ---------------------------------------------------------------- the garland
/** Every way a garland can look: where it hangs, on which sides it goes on, and whether its lamps burn. */
export const garlands=['wall','top'].flatMap(mount=>[true,false].flatMap(left=>[true,false].flatMap(right=>[false,true].map(off=>
  ({mount,left,right,off,name:'fir_garland'+(mount==='top'?'_top':'')+(left?'_l':'')+(right?'_r':'')+(off?'_off':'')})))));

const bow=drawing('r','.33.33.','3243423','.21412.','.32.23.','32...23','2.....2');
const lamp=drawing('y','32','21'),ball=drawing('r','.43.','4332','3321','.21.'),nut=drawing('j','.4.','342','231','.1.');
function layers(line,height){
  const top=swag(16,height,line,[1.2,1],[['long',4,-.6,1,1],['long',4,1,3,1]],5);
  const middle=shadow(swag(16,height,line,[2.1,0],[['long',5,-1.4,1,0],['long',5,2,4,0]],2),top);
  return [shadow(swag(16,height,line,[2.6,0],[['long',5,-2,0,-1],['long',6,3,4,-1]],1),middle),middle,top];
}
function garland({mount,left,right,off}){
  const line=x=>4+3.4*Math.sin(Math.PI*x/16),glow=off?{}:{light_emission:12};
  if(mount==='wall'){
    const [back,middle,top]=layers(line,14),blank=grid(16,14,()=>null);
    const hang=(picture,z,extra)=>sheet(0,2,z,()=>picture,extra);
    return [
      hang(back,.3),hang(middle,1.3),hang(overlay(top,[ball(),4,6],[nut(),11,6]),2.3),
      hang(overlay(blank,[lamp(),2,4],[lamp(),9,9],[lamp(),14,4]),2.9,glow),
      ...left?[]:[sheet(-2,8,3.5,bow)],...right?[]:[sheet(11,8,3.5,bow)],
    ];
  }
  // On a railing it lies over the top and falls down on both sides.
  const level=x=>5+Math.sin(Math.PI*x/8)*.8,[back,middle,top]=layers(level,11);
  const flat=overlay(top,[ball(),6,3],[nut(),12,4],[nut(),2,3]);
  const lamps=overlay(grid(16,11,()=>null),[lamp(),2,6],[lamp(),9,7],[lamp(),14,2]);
  return [
    mat(0,.4,2,()=>middle),mat(0,1.3,2,()=>flat),mat(0,1.7,2,()=>lamps,glow),
    ...[[10.7,1],[5.3,-1]].flatMap(([z,way])=>[
      sheet(0,-7,z,()=>back),sheet(0,-6,z+way,()=>middle),sheet(0,-6,z+way*1.5,()=>lamps,glow),
    ]),
    ...left?[]:[sheet(-2,-3,12.7,bow),sheet(-2,-3,3.3,bow)],...right?[]:[sheet(11,-3,12.7,bow),sheet(11,-3,3.3,bow)],
  ];
}

// -------------------------------------------------------------- the mistletoe
const mistletoe=drawing('n',
  '...RT..TR...','..RrkRRkrR..','...R.rr.R...','.....gg.....','.3H..gG..H3.','.HGG.gG.GGH.',
  'HGgGggGgGGgH','GgagGaGWgagG','.gGgaGWZWGg.','.HGgGgGWgGH.','HGWgagGaGgG3','GWZW.gGgG.gG','g.WgWZWG...g','...HGgW..H..','....H..H....',
);

// ---------------------------------------------------------------- the calendar
export const windows=24;
// Lower left corners of the windows, by the floor they are on. The door comes last.
const floors=[[2,[4,8,21,25]],[9,[4,8,12,17,21,25]],[14,[4,8,12,17,21,25]],[19,[4,8,12,17,21,25]]];
const panes=[...floors.flatMap(([y,xs])=>xs.map(x=>[x,y,3,4])),[14,25,4,4]];
// Neighbours don't open one after another. The door is the last of all.
const order=[...panes.keys()].map(i=>i*7%panes.length);
const doorway=[13,1,6,7];
/** The windows in the order in which they open. */
export const opening=[...order.map(i=>panes[i]),doorway];
if(opening.length!==windows)throw Error('An Advent calendar has 24 windows');

const icing=(x,y)=>'k'+(hash(x,y,3)<.25?3:4);
// The gingerbread wall. White icing runs around the windows and drips from the roof.
function wall(x,y){
  for(const [i,[a,b,w,h]] of opening.entries()){
    if(x>=a&&x<a+w&&y>=b&&y<b+h)return i===windows-1?'s1':'s0';
    if(i===windows-1&&x>=a-1&&x<=a+w&&y<=b+h)return icing(x,y);
    if(y===b-1&&x>=a&&x<a+w)return icing(x,y);
  }
  if(y>=24&&!(x>=13&&x<19))return 'u'+(hash(x,y,5)<.3?1:2);
  if(y===23||y===22&&hash(x>>1,y,9)<.45)return icing(x,y);
  if(y===0)return 'u0';
  return 'u'+clamp(Math.round(1.6+hash(x>>1,y>>1,4)*1.1-(x>27?.8:0)),1,2);
}
const shutters=['r','f','b'];
function shutter(i,[,,w,h]){
  if(i===windows-1)return (side,fw,fh)=>grid(fw,fh,(x,y)=>side!=='south'?'r1':y===3&&x===4?'b3':y===0?'r4':x===0||x===fw-1?'r1':x===2||x===3?'r2':'r3');
  const key=shutters[i%3],high=key==='f'?4:key==='b'?3:4;
  return (side,fw,fh)=>grid(fw,fh,(x,y)=>side!=='south'?key+1:y===0?key+high:y===h-1?key+1:x===w-2&&y===2?'k4':key+(x===w-1?high-2:high-1));
}
// What shows in an open window, one letter a pixel: a candle, a star, a bauble and a little tree.
const treats=[['...','.4.','.r.','.r.'],['.4.','444','.4.','...'],['.b.','rrr','rrr','...'],['.f.','.f.','fff','.b.']];
function lit(i,[,,w,h]){
  const treat=treats[i%4];
  return (side,fw,fh)=>grid(fw,fh,(x,y)=>{
    if(i===windows-1)return y===0||x===0||x===fw-1?'y0':(x===2||x===3)&&y>2?(y===3?'k3':'r3'):'y'+(y<3?2:1);
    const c=treat[y]?.[w===4?(x===3?2:x):x]??'.';
    return c==='4'?'y3':c==='r'?'r2':c==='f'?'f2':c==='b'?'b0':'y'+(y===h-1?0:1);
  });
}
function calendar(opened){
  const parts=[];
  // One slab of gingerbread, cut into the four blocks it covers.
  const slab=(x,y,w,h)=>{
    for(let a=x;a<x+w;a=16*Math.floor(a/16)+16)for(let b=y;b<y+h;b=16*Math.floor(b/16)+16){
      const W=Math.min(x+w,16*Math.floor(a/16)+16)-a,H=Math.min(y+h,16*Math.floor(b/16)+16)-b;
      const edge=flat('u0');
      parts.push(block(a,b,0,W,H,2,(side,fw,fh)=>grid(fw,fh,(i,j)=>wall(a+i,b+H-1-j)),
        {north:edge,east:a+W===x+w?edge:null,west:a===x?edge:null,up:b+H===y+h?edge:null,down:b===y?edge:null}));
    }
  };
  slab(2,0,28,24);slab(8,24,16,3);slab(12,27,8,3);
  for(const [i,pane] of opening.entries()){
    const [x,y,w,h]=pane;
    if(i<opened)parts.push(block(x,y,2,w,h,.1,lit(i,pane),{north:null,east:null,west:null,up:null,down:null},{light_emission:13,shade:false}));
    else parts.push(block(x,y,2,w,h,i===windows-1?1:.6,shutter(i,pane),{north:null}));
  }
  // Snow on a stepped roof, a red edge under it and a chimney.
  const snow=(side,w,h)=>grid(w,h,(x,y)=>side==='down'?'r1':side==='up'?'k4':y===h-1?'r2':y===h-2&&hash(x,w,8)<.35?'r3':'k'+(hash(x,y,w)<.3?3:4));
  for(const [x,y,w] of [[0,22,8],[4,24,6],[8,26,5],[12,28,4]]){
    parts.push(block(x,y,0,w,3,4,snow),block(32-x-w,y,0,w,3,4,snow));
  }
  parts.push(block(14,29,0,4,3,4,snow),block(24,25,0,3,5,3,(side,w,h)=>grid(w,h,(x,y)=>y<1?'k4':(x+y)%2?'r1':'r2')));
  // Two sugar canes beside the door.
  const cane=(side,w,h)=>grid(w,h,(x,y)=>(x+y)%3===0?'r3':'k3');
  parts.push(block(11,0,2,1,6,1,cane),block(20,0,2,1,6,1,cane));
  return parts;
}

export function festiveModels(emit,skin){
  publish('garland',Object.fromEntries(garlands.map(kind=>[kind.name,garland(kind)])),emit,skin);
  publish('mistletoe',{mistletoe:cross(8,1,8,mistletoe)},emit,skin);
  publish('calendar',Object.fromEntries(Array.from({length:windows+1},(_,n)=>['advent_calendar'+(n?'_'+n:''),calendar(n)])),emit,skin);
}
