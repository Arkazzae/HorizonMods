// A china cabinet, a gramophone, a table lamp and everything that shows other things: racks,
// a stand, a trophy board and a flower box. `design/exhibits.mjs` says where those things go.
import {block,clamp,cross,dark,drawing,dyed,flat,grid,hash,over,publish,sheet,sunken,timber,wood,wool} from './paint.mjs';

const upright=timber('w',{down:true}),post=timber('d',{down:true});
const pair=(a,b,f)=>[a,b].flatMap(f);
/** Copper and iron: bright above, dull below. */
const metal=(key,light)=>(side,w,h)=>grid(w,h,(x,y)=>key+(side==='down'?0:side==='up'?light:clamp(light-(y>0?1:0)-(x===w-1&&w>1?1:0),0,light)));
const copper=metal('h',3),brass=metal('b',3),iron=metal('i',3);
const knob=(x,y,z)=>block(x,y,z,1,1,1,flat('h2'),{north:null,up:flat('h3'),down:flat('h0')});

// ---------------------------------------------------------- the china cabinet
/** A panel in a frame, as on the doors of the wardrobe. */
const panel=(side,w,h)=>{
  if(side!=='south'&&side!=='north')return upright(side,w,h);
  const rim=timber('w',{down:true})(side,w,h),board=sunken('w',true)(side,w,h);
  return grid(w,h,(x,y)=>x<2||x>=w-2||y<2||y>=h-2?rim[y][x]:x===2||y===2?'d2':x===w-3||y===h-3?'w5':board[y][x]);
};
// A pane with two streaks of light. The rest is clear.
const glazed=(side,w,h)=>{
  if(side!=='south'&&side!=='north')return upright(side,w,h);
  const rim=timber('w',{down:true})(side,w,h),flip=side==='north';
  return grid(w,h,(x,y)=>{
    const at=flip?w-1-x:x;
    if(at===0||at===w-1||y===0||y===h-1)return rim[y][x];
    const streak=at+y;
    return (streak===6||streak===7)&&y<6||streak===16&&y>7&&y<11?'#dff1f4':null;
  });
};
function chinaCabinet(open){
  const parts=[
    // The lower part: a plinth, the carcass, drawers and doors under a dark counter.
    ...pair(0,16,x=>block(x,0,0,16,2,13,dark,{[x?'west':'east']:null})),
    ...pair(0,16,x=>block(x,2,0,16,12,12,wood,{[x?'west':'east']:null,up:null,down:null,south:open?(side,w,h)=>grid(w,h,(i,j)=>j<4?'d3':i<2||i>=w-2||j===h-1?'d2':'s1'):dark})),
    ...pair(0,16,x=>block(x,14,0,16,2,14,wood,{[x?'west':'east']:null})),
    // The upper part: a back, sides, one shelf and a cornice.
    ...pair(1,16,x=>block(x,16,0,15,14,1,sunken('w',true),{up:null,down:null,[x>1?'west':'east']:null})),
    ...pair(1,30,x=>block(x,16,1,1,14,7,upright,{up:null,down:null,north:null})),
    ...pair(2,16,x=>block(x,22,1,14,1,6,wood,{[x>2?'west':'east']:null,north:null})),
    ...pair(0,16,x=>block(x,30,0,16,2,10,wood,{[x?'west':'east']:null,down:dark})),
    // Glass doors with a knob on each side of the middle.
    ...pair(1,16,x=>block(x,16,8,15,14,1,glazed,{up:null,down:null})),
    knob(14,22,9),knob(17,22,9),
  ];
  for(const x of [1,17]){
    parts.push(block(x,10,12,14,4,.6,(side,w,h)=>grid(w,h,(i,j)=>j===0?'w6':j===h-1||i===w-1?'w2':i===0?'w5':'w'+(3+(hash(i>>1,j,x)<.4?1:0))),{north:null,down:flat('w1')}));
    parts.push(...pair(x+3,x+10,k=>knob(k,11,12.6)));
    if(open){
      const left=x===1;
      parts.push(block(left?1:30,2,12,1,8,14,panel,{east:(side,w,h)=>panel('south',w,h),west:(side,w,h)=>panel('south',w,h),south:upright}));
    }else parts.push(block(x,2,12,14,8,.6,panel,{north:null}),knob(x===1?13:18,6,12.6));
  }
  return parts;
}

// -------------------------------------------------------------- racks and stands
const coatRack=[
  block(0,6,0,16,5,1,wood),block(0,5,0,16,1,1.6,dark),
  block(0,12,0,16,1,8,wood,{north:null}),block(0,11,0,16,1,2,dark,{north:null}),
  ...pair(0,14,x=>[block(x,9,1,2,2,3,upright,{north:null}),block(x,11,2,2,1,5,upright,{up:null})]),
  ...pair(4,11,x=>[block(x,8,1,1,1,3,copper,{north:null}),block(x,9,3,1,1,1,copper,{down:null})]),
];
const weaponRack=[
  ...pair(1,8,y=>[block(1,y,0,14,6,1,wood)]),
  ...pair(2,12,x=>[block(x,0,1,2,16,1,post,{north:null}),
    ...[2,7,12].flatMap(y=>[block(x,y,2,2,1,2,iron,{north:null}),block(x,y+1,3,2,1,1,iron,{down:null})])]),
];
const displayStand=[
  block(1,0,3,14,2,10,dark),block(2,2,4,12,1,8,wood,{down:null}),
  block(5,.4,13,6,1.2,.4,copper,{north:null}),
  ...pair(3,11,x=>[
    block(x,3,7,2,5,2,upright,{down:null,up:null}),block(x,8,5,2,1,6,dark),
    block(x,9,5,2,3,1,dark,{down:null}),block(x,9,10,2,1,1,dark,{down:null}),
  ]),
];
// A shield of dark oak with a lighter field and a copper plate for the name.
const field=(side,w,h)=>{
  const base=wood(side,w,h);
  return side==='south'?grid(w,h,(x,y)=>y===0||x===0?'d7':y===h-1||x===w-1?'w6':base[y][x]):base;
};
/** The copper plate for the name of the trophy. */
export const nameplate={at:[8,3,1.6],size:[10,2]};
const trophyBoard=[
  block(1,3,0,14,10,1,dark),block(3,13,0,10,2,1,dark,{down:null}),block(3,1,0,10,2,1,dark,{up:null}),
  block(3,5,1,10,8,1,field,{north:null}),
  block(8-nameplate.size[0]/2,2,1,...nameplate.size,.6,(side,w,h)=>grid(w,h,(x,y)=>side!=='south'?'h1':x===0||x===w-1?'h1':y===0?'h3':'h2'),{north:null}),
];

// --------------------------------------------------------------- the flower box
const soil=(side,w,h)=>grid(w,h,(x,y)=>'s'+(hash(x,y,6)<.3?2:hash(y,x,2)<.35?0:1));
function flowerBox(y,z,hung){
  const board=timber('w',{down:false});
  return [
    block(0,y+1,z,16,4,1,board),block(0,y+1,z+5,16,4,1,over(board,drawing('r','.3...3...3.','3b3.3b3.3b3','.2...2...2.'))),
    ...pair(0,15,x=>block(x,y+1,z+1,1,4,4,board,{north:null,south:null})),
    block(1,y+1,z+1,14,3,4,soil,{north:null,south:null,east:null,west:null}),
    ...pair(0,14,x=>block(x,y,z,2,1,6,dark)),
    ...hung?pair(2,12,x=>[block(x,y-3,z,2,3,1,iron),block(x,y-1,z+1,2,1,4,iron,{north:null})]):[],
  ];
}

// --------------------------------------------------------------- the table lamp
const cream=wool.cream;
const shade=(side,w,h)=>grid(w,h,(x,y)=>{
  if(side==='down')return cream[2];
  if(side==='up')return x===0||y===0||x===w-1||y===h-1?'d6':cream[5];
  if(y===h-1)return 'd5';
  if(y===h-2)return x%3===1?'k4':'r2';
  if(y===h-3)return x%3===1?'r3':'r2';
  return cream[clamp(6-(x===0||x===w-1?2:0)-(y===0?0:hash(x,y,w)<.25?1:0),3,6)];
});
/** The shade of the small lamps with its lower edge at `y`. */
const lampshade=(y,glow)=>[
  block(3,y,3,10,5,10,shade,{},glow),block(4,y+5,4,8,2,8,(side,w,h)=>grid(w,h,(x,j)=>side==='up'?cream[x===0||j===0||x===w-1||j===h-1?6:4]:cream[j===0?6:5]),{down:null},glow),
  block(7,y+7,7,2,1,2,copper,{down:null}),
];
const tableLamp=lit=>{
  const glow=lit?{light_emission:12}:{};
  return [
    block(5,0,5,6,1,6,dark),block(6,1,6,4,1,4,copper,{down:null}),block(7,2,7,2,4,2,upright,{up:null,down:null}),
    ...lampshade(6,glow),
  ];
};

// ---------------------------------------------------------------- the gramophone
/** Where the record lies and turns. */
export const platter=[7,6.1,9];
const horn=(size,inner)=>(side,w,h)=>{
  if(side==='north'&&inner)return grid(w,h,(x,y)=>Math.min(x,w-1-x)+Math.min(y,h-1-y)<2?null:(x+y)%5===0?'b1':'b2');
  if(side!=='south')return grid(w,h,(x,y)=>'b'+(side==='up'?3:side==='down'?0:(x+y)%5===0?1:2));
  return grid(w,h,(x,y)=>{
    const edge=Math.min(x,y,w-1-x,h-1-y),corner=Math.min(x,w-1-x)+Math.min(y,h-1-y);
    // The mouth of the horn is a flower with its corners cut.
    if(inner&&corner<2)return null;
    if(inner&&corner===2)return x<w/2?'b3':'b1';
    if(inner&&edge>1&&(x+y)%4===0&&edge===2)return 'b1';
    return edge===0?(x===0||y===0?'b3':'b2'):edge===1?(y<h/2?'b1':'b2'):inner&&edge>1?(edge===2?'b0':'s0'):'b1';
  });
};
const gramophone=[
  block(1,0,2,13,1,13,dark),block(2,1,3,11,4,11,wood,{down:null,south:over(wood,drawing('b','.2..2.','232232','.1..1.'))}),
  block(1,5,2,13,1,13,dark,{up:(side,w,h)=>{const base=dark(side,w,h);return grid(w,h,(x,y)=>x>0&&x<w-1&&y>0&&y<h-1?'w'+clamp(+base[y][x][1],3,6):base[y][x]);}}),
  // The crank on the right.
  block(14,3,8,2,1,1,iron,{west:null}),block(15,1,8,1,2,1,iron,{up:null}),
  // The arm with its needle, and the horn that rises behind the record.
  block(11,6,4,2,4,2,brass,{down:null}),block(8,8,6,3,1,1,brass),block(8,7,6,1,1,1,iron,{up:null}),
  ...[
    block(11,9,2,2,2,2,brass),block(10,10,3,4,4,2,horn(4)),block(9,9,5,6,6,2,horn(6)),
    block(8,8,7,8,8,1,horn(8)),block(7,7,8,10,10,1,horn(10,true),{up:null,down:null,east:null,west:null}),
  ].map(e=>({...e,rotation:{axis:'x',angle:-22.5,origin:[12,9,4]}})),
];

/** The record lies on the origin, so it can turn. Its label takes the colour of the song. */
const vinyl={0:'#0f0f13',1:'#1c1c22',2:'#33333d'};
const disc=()=>['..0110..','.011210.','01000211','10011001','10011001','11200010','.012110.','..0110..'].map(row=>[...row].map(c=>vinyl[c]??null));
const label=side=>side==='up'?[['#ffffff','#e8e8e8'],['#e8e8e8','#d4d4d4']]:null;
const record=[
  {from:[-4,0,-4],to:[4,.5,4],faces:{up:disc()}},
  {from:[-1,.5,-1],to:[1,.55,1],faces:{up:label('up')}},
];

export function householdModels(emit,still,skin){
  publish('household',{
    china_cabinet:chinaCabinet(false),china_cabinet_open:chinaCabinet(true),
    table_lamp:tableLamp(true),table_lamp_off:tableLamp(false),
  },emit,skin);
  publish('display',{
    coat_rack:coatRack,weapon_rack:weaponRack,display_stand:displayStand,trophy_board:trophyBoard,
    flower_box:flowerBox(0,5,false),flower_box_hung:flowerBox(10,0,true),
    gramophone,
  },emit,skin);
  // The game multiplies the label by the colour of the song.
  const tinted=({up,...faces},i)=>i===record.length-1?{...faces,up:{...up,tintindex:0}}:{...faces,up};
  publish('record',{record},(id,model)=>still(id,{...model,elements:model.elements.map((e,i)=>({...e,faces:tinted(e.faces,i)}))}),skin);
}
