// Clocks with a window onto the sky. The renderer picks one of the drawn skies
// by the time of day, so the pixels never turn away from the grid.
import {cube,blockModel,tile,ramp} from './cuboid.mjs';

export const skies=32;
/** Lower left corner of each sky window and where a pendulum hangs. */
export const clocks={
  wall_clock:{sky:[4,8,2]},
  mantel_clock:{sky:[4,4,11]},
  cuckoo_clock:{sky:[4,5,4],cuckoo:true},
  grandfather_clock:{sky:[4,22,9],pendulum:[8,17,5]},
};

const gold=ramp('0123456','2a1206 7a3a0c b8701a dc9a24 f2c23a fbe063 fff6b8');
const wood=ramp('abcdef','22140a 301e0e 3f2914 4d341c 5e4124 70502e');
const pine=ramp('ghijk','4a3216 5e4524 705430 82633a 957448');
const colours={...gold,...wood,...pine,W:gold[0],L:'#3f6a2c',l:'#5b8c3c',
  u:'#4f6f96',U:'#36506f',o:'#e8912c',w:'#f2ede0',n:'#14100e'};

// The sun rises on the left and the moon follows half a turn behind.
export function sky(index){
  const turn=(index/skies-.25)*2*Math.PI,sun=[Math.sin(turn),Math.cos(turn)],out=[];
  for(let y=0;y<4;y++)for(let x=0;x<8;x++){
    const p=[x-3.5,3.5-y],far=Math.hypot(...p);
    if(far>4.1){out.push(null);continue;}
    const day=p[0]*sun[0]+p[1]*sun[1]>=0;
    const near=side=>Math.hypot(p[0]-side*sun[0]*2.3,p[1]-side*sun[1]*2.3);
    out.push(near(1)<.8?'#fffbb0':near(1)<1.45?'#f8dc28':near(-1)<1.25?(p[0]+sun[0]*2.3>.2?'#6e7196':'#c3c6de'):
      day?(far>3.3?'#3a58b4':'#4c74da'):(far>3.3?'#13131f':'#1d1d30'));
  }
  return out;
}
const sheetOf=i=>'clock_sky_'+'abcd'[i>>3];
export function skyPart(index,[x,y,z]){
  const u=index%2*8,v=(index%8>>1)*4;
  return {from:[x,y,z+.05],to:[x+8,y+4,z+.05],faces:{south:{texture:'#'+sheetOf(index),uv:[u,v,u+8,v+4]}}};
}

const wallFace=[
  '................','.....111111.....','...1135543311...','..135500004321..',
  '..1350WWWW0421..','.1350WWWWWW0321.','.140WWWWWWWW021.','.140WWWWWWWW021.',
  '.15500000000321.','.14566544433221.','.13455444333211.','..134554333221..',
  '..123444332211..','...1123332211...','.....111111.....','................',
];
const mantelFace=[
  '................','................','................','................','................','................',
  '.....feeedc.....','...fee4444dcc...','...ee4WWWW3db...','...e4WWWWWW3b...','...4WWWWWWWW2...','...4WWWWWWWW2...',
  '...4333333332...','...edddddddcb...','...dccc43cccb...','................',
];
const cuckooFace=[
  '................','................','................','.......dd.......','.......4d.......','.....ijjjji.....',
  '.....i4444i.....','...ij4WWWW3ji...','...i4WWWWWW3i...','...4WWWWWWWW2...','...4WWWWWWWW2...','...h33333333g...',
  '...lLgLllLgLl...','................','................','................',
];
const hood=[
  '................','................','................','..edddddddddcb..','..edcccccccccb..','..edcc4444ccbb..',
  '..edc4WWWW3cbb..','..ed4WWWWWW3cb..','..e4WWWWWWWW3b..','..e4WWWWWWWW3b..','..ed333333332b..','..edccc44cccbb..',
  '..dccccccccccb..','................','................','................',
];
// Upper left: pendulum. Right: a pine cone and the cuckoo. Below: the plinth of the tall clock.
const parts=[
  '.42..23..nnuuuU.','.42..42..oowwuU.','.42.4532.uu.....','.42..32..uu.....','.42......uU.....','.42......UU.....',
  '5443.dc.........','4432.cb.........','4332.dc.........','3221............','................','................',
  '..eddddddddddb..','..ecbbbbbbbbdb..','..ecbbbbbbbbdb..','..cbbbbbbbbbba..',
];
const planks=[
  'eefeeeedeefeeeee','ddedddddcdddeddd','dcdddcddcddcddcd','bbbbbcbbabbbbbbb',
  'eeeedeeefeeeedee','dddccdddddedcddd','dcddcdcdddddcddc','bbbbabbbbcbbabbb',
  'feeeeefeeedeeeee','ddddeddddccdddde','cdddddcddcdcdddd','bbcbbbbbbabbbbbb',
  'eedeeeeeefeedeee','ddcdddddddddcddd','dccddcdddcddcddd','bbabbbbbbbbbabbb',
];
const shingles=[
  'eeddeedceedddeed','ddcdddccddcdddcd','ccbcccbbccbcccbc','bababbabababbaba',
  'dceedceeddceeddc','ccddccddccdddccd','bbccbbccbbccbbcb','babababaababbabb',
];

/** Extrudes the silhouette of a picture, with sides in the colour of its rim. */
function extrude(name,boxes,z,depth){
  return boxes.map(([x,y,w,h])=>{
    const top=16-y-h;
    return cube(x,y,z,w,h,depth,name,{up:[name,x,top],down:[name,x,15-y-(depth-1)],
      west:[name,x,top],east:[name,x+w-depth,top]});
  });
}

function build(){
  const wall=extrude('clock_wall',[[5,14,6,1],[3,13,10,1],[2,11,12,2],[1,5,14,6],[2,3,12,2],[3,2,10,1],[5,1,6,1]],0,2);
  const mantel=[
    cube(2,0,4,12,1,8,'clock_case'),cube(3,1,5,10,8,6,'clock_case',{south:'clock_mantel'}),
    cube(5,9,5,6,1,6,'clock_case',{south:'clock_mantel'}),cube(7,10,7,2,1,2,'gilding'),
  ];
  const cone=(x,y)=>cube(x,y,1,2,3-y,2,'clock_parts',Object.fromEntries(
    ['north','south','east','west','up','down'].map(side=>[side,['clock_parts',5,6]])));
  const roof=(x,y,w=3)=>cube(x,y,0,w,2,6,'clock_shingles');
  const cuckoo=[
    cube(3,3,0,10,6,4,'clock_pine',{south:'clock_cuckoo'}),cube(5,9,0,6,2,4,'clock_pine',{south:'clock_cuckoo'}),
    cube(7,11,0,2,2,4,'clock_pine',{south:'clock_cuckoo'}),
    roof(0,7),roof(2,9),roof(4,11),roof(6,13,4),roof(9,11),roof(11,9),roof(13,7),
    cone(4,0),cone(10,1),
    {from:[6,0,2],to:[10,3,2],faces:{south:{texture:'#clock_parts',uv:[4,1,8,4]},north:{texture:'#clock_parts',uv:[8,1,4,4]}}},
  ];
  const bird=side=>['clock_parts',...side];
  // The doors fold back onto the roof when the cuckoo comes out.
  const cuckooOut=[
    cube(7,11,4,2,2,4,'clock_parts',{north:null,south:bird([9,0]),west:bird([11,0]),east:bird([11,0]),up:bird([9,2]),down:bird([9,2])}),
    cube(5,11,6,2,2,1,'clock_pine'),cube(9,11,6,2,2,1,'clock_pine'),
  ];
  const tall=[
    cube(2,0,0,12,4,10,'clock_panel',{south:['clock_parts',2,12]}),
    cube(3,4,0,10,15,3,'clock_panel'),
    cube(3,4,3,2,15,5,'clock_panel'),cube(11,4,3,2,15,5,'clock_panel'),
    cube(5,4,3,6,2,5,'clock_case'),cube(5,17,3,6,2,5,'clock_case'),
    cube(2,19,0,12,10,9,'clock_panel',{south:'clock_hood'}),
    cube(1,29,0,14,1,10,'clock_case'),cube(4,30,1,8,1,8,'clock_case'),cube(7,31,4,2,1,2,'gilding'),
  ];
  return {cases:{wall_clock:wall,mantel_clock:mantel,cuckoo_clock:cuckoo,grandfather_clock:tall},cuckooOut};
}
/** Hangs from the origin, so it can swing. */
const pendulum=[
  cube(-1,-6,0,2,6,1,'clock_parts',{south:['clock_parts',1,0],north:['clock_parts',1,0],east:['clock_parts',1,0],west:['clock_parts',1,0]}),
  cube(-2,-10,0,4,4,1,'clock_parts',{south:['clock_parts',0,6],north:['clock_parts',0,6],
    up:['clock_parts',0,6],down:['clock_parts',0,9],east:['clock_parts',3,6],west:['clock_parts',0,6]}),
];
const moved=(parts,by)=>parts.map(e=>({...e,from:e.from.map((v,i)=>v+by[i]),to:e.to.map((v,i)=>v+by[i])}));

/**
 * `emit` gets the whole clock at noon for the hand and inventory. `still` gets the case for the
 * chunk mesh and the parts that the renderer adds: every sky, the pendulum and the cuckoo.
 */
export function clockModels(emit,still,skin){
  for(let s=0;s<skies/8;s++){
    const sheet=Array(256).fill(null);
    for(let i=0;i<8;i++)sky(s*8+i).forEach((c,p)=>{sheet[((i>>1)*4+(p>>3))*16+(i%2)*8+p%8]=c;});
    skin(sheetOf(s*8),sheet);
  }
  for(const [name,rows] of Object.entries({clock_wall:wallFace,clock_mantel:mantelFace,clock_cuckoo:cuckooFace,
    clock_parts:parts,clock_case:planks}))skin(name,tile(colours,rows));
  const shade=hex=>({...colours,...ramp('abcdef',hex)});
  const oak=shade('301e0e 3f2914 4d341c 5e4124 70502e 82603a');
  skin('clock_hood',tile(oak,hood));
  skin('clock_panel',tile(oak,planks.map((_,y)=>planks.map(row=>row[y]).join(''))));
  skin('clock_shingles',tile(oak,[...shingles,...shingles]));
  skin('clock_pine',tile(shade('4a3216 5e4524 5e4524 705430 82633a 957448'),planks));
  const {cases,cuckooOut}=build();
  for(const [id,elements] of Object.entries(cases)){
    const {sky:at,pendulum:pivot}=clocks[id];
    still(id+'_case',blockModel(elements));
    emit(id,blockModel([...elements,skyPart(skies/4,at),...(pivot?moved(pendulum,pivot):[])]));
  }
  still('cuckoo',blockModel(cuckooOut));
  for(let i=0;i<skies;i++)still('sky_'+i,blockModel([skyPart(i,[0,0,0])]));
  still('pendulum',blockModel(pendulum));
}
