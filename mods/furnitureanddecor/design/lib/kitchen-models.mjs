// A country kitchen: spruce cupboards under an oak worktop, a stone sink with an iron tap and an
// island. Worktops are a full block high, so they line up with the stove and the oven of Food &
// Festivities, which also has the ice box, the jars and the rest of the pantry. Every face is drawn
// by hand, a whole side at a time. Doors, drawers and the water of the tap are models of their own,
// because they move.
import {block,dark,publish,sunken,wood} from './paint.mjs';
import {art,copper,cast,cut,flipped,glaze,iron,knob,linen,oak,pair,panel,plain,shades,spruce,stone,upright} from './kitchen-kit.mjs';

const wicker=shades('5c4420 7d5f2e 9c7a3d b8954f d0b06a');

// ---------------------------------------------------------------------- the worktop
const boards=art(oak,
  '4555655545556554','5545444554445555','4444555444554444','3443444334443343','1211122112111221',
  '5655556555655565','5554455545544555','4445444455444544','4334443443344434','2112111211221112',
  '5556555565555655','4555544455554445','5444455444445554','4344444434454443','3433344334334434','6766676676667666');
const edge=art(oak,'6566656665666566','2321223212322123');
const ends=art(oak,'5355635536553563','2122312221231222');
const worktop=(x,z,w,d,sides={})=>block(x,14,z,w,2,d,cut(ends,z),{south:cut(edge,x),north:cut(edge,x),up:cut(boards,x,z),down:cut(art(oak,'11')),...sides});
// The boards meet along a diagonal where two worktops join.
const mitre=()=>{
  const across=boards(),row=across.slice(0,16);
  return row.map((line,y)=>line.map((p,x)=>x===y?oak[2]:x>y?p:row[x][y]));
};

// ------------------------------------------------------------------ doors and drawers
const door=art(spruce,'7667664','6100014','n145434','5134434','6145334','n134454','5355553','3332322');
const lining=art(spruce,'5445443','4333332','4322232','4323232','4322232','4323332','4333332','2222221');
const drawers=[
  art(spruce,'67766677667764','65545554455543','43323343323332'),
  art(spruce,'76667766776665','55455445554453','33433233432332'),
];
/** The leaf of a cupboard door with its knob. The lining shows once it opens. */
const leaf=(x,y,z,picture,inside,[u,v])=>[
  block(x,y,z,7,picture().length,1,plain(spruce,'65432'),{south:picture,north:inside}),knob(u,v,z+1),
];
const doors=(y,z,picture,inside,v)=>({left:leaf(1,y,z,picture,inside,[6,v]),right:leaf(8,y,z,flipped(picture),flipped(inside),[9,v])});
const plinth=block(0,0,0,16,2,12,dark);
const carcass=block(0,2,0,16,12,13,wood,{up:null,south:dark});
/** The same box without its front, with a board across at each height. */
const hollow=(...shelves)=>[
  ...pair(0,15,x=>block(x,2,0,1,12,13,upright,{up:null,south:dark})),
  block(1,2,0,14,12,1,sunken('w',true),{up:null,down:null,east:null,west:null,north:wood}),
  ...shelves.map(y=>block(1,y,1,14,1,12,wood,{east:null,west:null,north:null,south:dark})),
];

const crock=(x,y,z,front=art(glaze,'3443','bBbB','3432','2321'))=>block(x,y,z,4,4,4,front,{up:art(glaze,'3444','4SS3','4Ss3','3332'),down:null});
const weave=art(wicker,'34434344','12321232','32123212','01210121');
const basket=(x,y,z)=>[
  block(x,y,z,8,4,8,weave,{down:null,up:art(wicker,'34434343','4ssssss3','3ssssss2','4ssssss3','3ssssss3','4ssssss2','3ssssss3','33232332')}),
  ...[[1,1],[4,1],[1,4],[4,4]].map(([a,b],i)=>apple(x+a,y+2.5,z+b,i===1)),
];
function apple(x,y,z,green){
  const tones=green?shades('2f5a1c 4a7f28 68a236 8fc552 c4e58c'):shades('54090e 9c1017 b4131e dd1725 ff969d');
  return block(x,y,z,3,2,3,art(tones,'332','221'),{down:null,up:art(tones,'343','3S3','232')});
}

const counter=[
  plinth,worktop(0,0,16,16),panel(1,11,13,drawers[0]),knob(7,12,14,2),
  ...hollow(2),block(1,10,1,14,4,12,dark,{up:null,east:null,west:null,north:null}),
];
const chest=[
  plinth,carcass,worktop(0,0,16,16),
  ...[[2,0],[6,1]].flatMap(([y,i])=>[panel(1,y,13,drawers[i]),knob(3,y+1,14,2),knob(11,y+1,14,2)]),
];
// The upper drawer pulls out, box and all.
const drawer=[
  panel(1,10,13,drawers[0]),knob(3,11,14,2),knob(11,11,14,2),
  block(2,10,3,12,1,10,wood,{south:null}),...pair(2,13,x=>block(x,11,3,1,2,10,wood,{down:null,south:null})),
  block(3,11,3,10,2,1,wood,{down:null,east:null,west:null}),
];
const shelves=[plinth,worktop(0,0,16,16),...hollow(2,8),block(1,13,1,14,1,12,dark,{up:null,east:null,west:null,north:null})];
const corner=[
  block(0,0,0,16,2,12,dark),block(0,0,12,12,2,4,dark,{north:null}),
  block(0,2,0,16,12,14,wood,{up:null,south:dark}),block(0,2,14,14,12,2,wood,{up:null,north:null,east:dark}),
  worktop(0,0,16,16,{up:mitre}),
];

// --------------------------------------------------------------------------- the sink
const trough=art(stone,
  '5655556555565554','5433343334333342','4322122212221232','4324333433343342','4323433343334342','4333333333333332','1211121111211110');
const troughEnd=art(stone,
  '5565555655554','4334333433332','3433343334332','4333433333432','3343334333332','3333333333331','1121112111210');
const rim=art(stone,
  '5555655555565555','5455455545555454','5400000000000034','5500000000000045','5400000000000034','5400000000000044','4500000000000034',
  '5400000000000043','5500000000000034','5400000000000044','4400000000000034','5454445444544454','6566566656665665');
const inner=art(stone,'222122221222','212221222122','111211121112','111111111111');
const bed=art(stone,
  '111111111111','122222122221','122122222121','122222222221','122222mm2221','121222mm2221','122222222221','122122221221','111211121111');
// A curtain of checked linen in soft folds.
const curtain=art(linen,'012301230123','012301230123','234523452345','234523452345','012301230123','012301230123','345534553455');
const water={texture:'minecraft:block/water_still',tintindex:0};
const sink=[
  block(0,0,0,16,2,11,dark),
  // Posts, the hollow behind the curtain and the curtain on its rod.
  ...pair(0,14,x=>block(x,2,0,2,7,13,upright,{up:null})),
  block(2,2,0,12,7,1,wood,{up:null,down:null,east:null,west:null,south:cut(art(spruce,'SS'))}),
  block(2,2,11,12,7,1,cut(art(linen,'14')),{south:curtain,north:null,up:null,east:null,west:null}),block(2,8,12,12,1,1,iron,{east:null,west:null}),
  worktop(0,0,16,3),
  block(0,9,0,16,5,3,wood,{up:null,down:null,south:null}),
  // The trough is carved from one stone.
  block(0,9,3,16,2,11,cut(trough,0,5),{up:null,south:null,north:null,east:cut(troughEnd,0,5),west:cut(troughEnd,0,5)}),
  block(0,9,14,16,7,2,cut(troughEnd,11),{south:trough,north:null,up:cut(rim,0,11),down:null}),
  ...pair(0,14,x=>block(x,11,3,2,5,11,cut(troughEnd),{up:cut(rim,x,0),down:null,north:null,south:null,[x?'west':'east']:cut(inner)})),
  block(2,11,3,12,5,2,cut(inner),{up:cut(rim,2,0),down:null,east:null,west:null,north:null}),
  {from:[2,11,14],to:[14,16,14],faces:{north:cut(inner)('north',12,5)}},
  {from:[2,11,5],to:[14,11,14],faces:{up:bed()}},
  // The tap: a foot, a pipe that rises, bends over the trough and ends in a wider mouth.
  block(6,16,0,4,1,3,iron,{down:null}),block(7,17,0,2,5,2,art(cast,'34','23','23','23','12'),{up:null,down:null}),
  block(7,22,0,2,2,8,iron,{south:cut(art(cast,'43','32'))}),block(7,20,6,2,2,2,art(cast,'32','23'),{up:null,down:null}),
  block(6.5,19,5.5,3,1,3,iron),
];
/** The end of the tap, the way from there to the bottom, and the lowest and highest water in the trough. */
export const tap={spout:19,fall:8,basin:[11.1,14]};
const {fall}=tap;
const surface=[{from:[2,0,5],to:[14,0,14],faces:{up:{...water,uv:[2,4,14,13]}}}];
const stream=[{from:[7.25,-fall,6.5],to:[8.75,0,7.5],faces:Object.fromEntries([['south',1.5],['north',1.5],['east',1],['west',1]].map(([side,w])=>
  [side,{texture:'minecraft:block/water_flow',tintindex:0,uv:[4,0,4+w,fall]}]))}];

// ------------------------------------------------------------------------ on the wall
const bloom=art(spruce,'7667764','6100014','n135334','514R434','61RYr34','514r444','613l434','51Ll4L4','614lL34','n13k444','5355553','3332322');
const wallLining=art(spruce,'5445443','4333332','4322232','4323232','4322332','4323232','4322232','4332232','4323232','4322332','4333332','2222221');
const cupboard=[
  block(0,15,0,16,1,9,wood,{down:dark}),
  ...pair(0,15,x=>block(x,1,0,1,14,7,upright,{up:null,south:dark})),
  block(1,1,0,14,14,1,sunken('w',true),{up:null,down:null,east:null,west:null,north:wood}),
  ...pair(1,8,y=>block(1,y,1,14,1,6,wood,{east:null,west:null,north:null,south:dark})),
  block(1,14,1,14,1,6,dark,{up:null,east:null,west:null,north:null}),
];

// ------------------------------------------------------------------------- the island
// Boards in a frame, scarred by knives. The right half mirrors the frame of the left one.
const table=[
  art(oak,'7666766667666766','6555455545554555','6500000000000000','6054555455455545','6045444554445454','5044454444544444','6043344434434343',
    '6012112111211211','6055565554555655','5044554445544554','6045444244445444','6043434423443434','6033343334333433','6511111111111111','6545554555455545','5434443444344434'),
  art(oak,'7667666766667666','5554555455545554','0000000000000054','5545554555455064','5444544454445054','4454244445444063','3443424344343054',
    '1121112112111063','6555565556555054','4455444554454064','4544454444544053','3434344343434064','4333433343333053','1111111111111154','5545554555455543','4443444344434432'),
];
const side=art(oak,'6566656665666566','4344434344434344','1211121211121211');
const flap=art(linen,'012100120','012100120','454545454','012100120','012100120','454545454','012100120','.1.0.1.0.');
const island=[
  ...pair(0,16,x=>block(x,13,0,16,3,16,side,{up:table[x/16],down:cut(art(oak,'11')),[x?'west':'east']:null})),
  ...pair(1,28,x=>pair(1,12,z=>block(x,0,z,3,13,3,upright,{up:null}))),
  ...pair(4,16,x=>block(x,9,2,12,4,11,wood,{up:null,[x===4?'east':'west']:null,south:dark})),
  ...pair(2,29,x=>block(x,9,4,1,4,8,wood,{up:null,north:null,south:null})),
  ...pair(5,16,x=>[panel(x,9.5,13,art(spruce,'67766776664','65545545543','43323332332')),knob(x+4,10.5,14,2)]),
  ...pair(2,16,x=>block(x,3,2,14,1,12,wood,{[x===2?'east':'west']:null})),
  ...basket(6,4,4),crock(17,4,5),crock(22,4,4,art(glaze,'3443','3432','brrb','2321')),
  // A tea towel over the end of the table.
  block(31,5,4,1,8,9,cut(art(linen,'01')),{east:flap,west:flap,up:null}),
];

/** Every piece as a whole, for the hand and the inventory, and the parts of those that move. */
export function kitchenModels(emit,still,skin){
  const low=doors(2,13,door,lining,6),high=doors(2,7,bloom,wallLining,5);
  const write=(id,model)=>id.includes('/')?still(id.split('/')[1],model):emit(id,model);
  const parts=(id,body,moving)=>({[id]:[...body,...Object.values(moving).flat()],['hanging/'+id+'_body']:body,
    ...Object.fromEntries(Object.entries(moving).map(([part,boxes])=>['hanging/'+id+'_'+part,boxes]))});
  for(const [name,models] of Object.entries({
    counters:{...parts('kitchen_counter',counter,low),...parts('kitchen_drawers',chest,{drawer}),kitchen_shelves:shelves,kitchen_corner:corner},
    sink:{kitchen_sink:sink,'hanging/kitchen_sink_body':sink,
      'hanging/kitchen_sink_water':surface,'hanging/kitchen_sink_stream':stream},
    cupboards:{...parts('wall_cupboard',cupboard,high),kitchen_island:island},
  }))publish(name,models,write,skin);
}
