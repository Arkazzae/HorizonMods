// Small things for shelves and walls, and the table that makes them.
import {candle} from './candle.mjs';
import {cube,blockModel,tile,ramp} from './cuboid.mjs';

const gold=ramp('0123456','7a3a0c a85a12 d08a1c eab02a fad54a fdec78 fff8c4');
const wood=ramp('abcdef','22140a 301e0e 3f2914 4d341c 5e4124 70502e');
const pine=ramp('ghijkl','4a3216 5e4524 705430 82633a 957448 a88656');
const iron=ramp('mnopqr','3a3c42 5c5f66 85888e adb0b4 d2d4d6 f2f3f3');
const base={Z:'#d98a5b',X:'#8f4b2d',...gold,...wood,...pine,...iron};
const repeat=rows=>Array.from({length:16},(_,y)=>rows[y%rows.length].repeat(16/rows[y%rows.length].length));
const every=(name,u,v)=>Object.fromEntries(['north','south','east','west','up','down'].map(side=>[side,[name,u,v]]));

const mirror=[
  '....00000000....','..000555544000..','..054444443320..','..04tstuuuut30..','..05tstuuuts30..','..05stuuutst30..',
  '..04tuuutstt30..','..04uuutsttt20..','..04uutstttu20..','..04utstttuu20..','..04tstttuut20..','..03stttuuts20..',
  '..03tttuutst20..','..033333322220..','..000222211000..','..000000000000..',
];
// The belly of the vase, its neck and rim, and the opening from above.
const vase=[
  'wBwwBx..BBBB....','BbBBbB..wwwwwx..','wBwwBx..wwwwww..','wwwwwx..waaaax..','BBBBBB..waaaax..','wwwwww..waaaax..',
  'wwwwww..waaaax..','wwwwww..wxxxxx..','wwwwww..........','wwwwww..........','wwwwww..........','................',
  '................','................','................','................',
];
// A poppy, a cornflower and two dandelions, tied at the neck of the vase.
const flowers=[
  '................','.......B.bB.....','......BbbBb.....','...rr..aab..y...','..rrkrr.g..YyY..','..RkkrR.g..oYo..','...RrR.g...Go...','.....g.g.g.g....',
  '..yy..gG.gGg.g..','.YyYy..gGgg.g...','..oY.g.gGg.gG...','...g..gGgGgg....','....ggGgaGg.....','......gaGa......','.......GG.......','................',
];
// Three books of a stack: the spine, then the edge of the pages between two covers.
const books=[
  'rrRrrrrRrr......','r4R4444R4r......','rrRrrrrRrr......','rrrrrrrrrr......','WwwWwwwWww......','RRRRRRRRRR......',
  'uuUuuuUuu.......','uuU44uUuu.......','uuuuuuuuu.......','UwwWwwwWU.......','vVvvvvVv........','vV4444Vv........',
  'vVvvvvVv........','vvvvvvvv........','wwWwwwWw........','VVVVVVVV........',
];
const cover=[
  'VVVVVVVV........','Vvvvvvvv........','Vv4444vv........','Vv4vv4vv........','Vv4444vv........','Vvvvvvvv........','VVVVVVVV........',
  ...Array(9).fill('................'),
];
// The red and the blue cover under the other books.
const cloths=['r','u'].flatMap(k=>{
  const K=k.toUpperCase();
  return [K.repeat(16),...Array.from({length:6},(_,y)=>K+Array.from({length:15},(_,x)=>(x*5+y*3)%11?k:K).join('')),K.repeat(16)];
});
const flakes=[
  'sttttttS........','t......s........','t.t....s........','tt.....s........','t......s........','t....t.s........','t...t..s........','Ssssssss........',
  ...Array(8).fill('................'),
];
const tableTop=[
  'jkkkkkkkkkkkkkkj','kllllllllllllllk','kllllkkkllllllkk','kkkkllllllkkkllk','jjjjjjjjjjjjjjjj','kllllllllllllllk',
  'kkkllllllllkkllk','klllllkkkkllllkk','jjjjjjjjjjjjjjjj','kllllllllllllllk','klllkkklllllllkk','kkkllllllkkklllk','jjjjjjjjjjjjjjjj',
  'klllllllllllllkk','kllllllkkkkllllk','jiiiiiiiiiiiiiij',
];
// The first three rows are the edge of the table top, the five below them two drawers.
const tableFront=[
  'lllkkllllllkklll','kjjjkkjjjjjjkkjk','iiiiihhiiiiiihhi','...kkkkjkkkkj...','...kjjjikjjji...','...kjZjikjZji...',
  '...kjXjikjXji...','...jiiihjiiih...','................','................','................','................',
  '................','................','................','................',
];
const tools=[
  'oqqqqqqq........','npqpqpqp........','n.o.o.o.........','................','cddc....rrRr....','c..d....rRRr....',
  'cddc....RRRR....','........nnnn....','pqqp....uuUu....','onno....uUUu....','onno....UUUU....','pqqp....nnnn....',
  'kljkj...........','jijih...........','hghgh...........','................',
];
const log=[
  'kjikjjikjikjjkji','kjikjjikjikjjkji','kjijjjijjikjijji','jjikjjikjjkjjkji','kjikjiikjikjjkji','kjikjjikjijjjkji','kiikjjjkjikjjkii','kjikjjikjikjikji',
];
const planks=[
  'kkkkkkkkkjjkkkkk','jjjjjjjjjjjjjjjj','jjjiiiijjjjjjjij','hhhhhhhhhhhhhhhh','kkkjjkkkkkkkkkkk','jjjjjjjjjjjjjjjj',
  'jijjjjjjiiiijjjj','hhhhhhhhhhhhhhhh','kkkkkkkkkkkjjkkk','jjjjjjjjjjjjjjjj','jjjjjiiijjjjjjjj','hhhhhhhhhhhhhhhh',
  'kkkkkjjkkkkkkkkk','jjjjjjjjjjjjjjjj','iiijjjjjjjjiiijj','hhhhhhhhhhhhhhhh',
];

// Europe and Africa, Asia, the Pacific with Australia, and the Americas.
const map=[
  'wwowwwwwwwwwwwow','oogGGgGGGGGGGgGs','osgggbgggbbggGgo','osoosodddbwbgggs','osdddddodsggsgso','oosgGgsooosgosgs',
  'ooosggooooooosos','OOOsooOOOOOOOOOO','oowooooowwwwowwo','oooooooGGGgGgsgo','OooooooosbgggsoO','OOOoosooosdgsoOO',
  'oOOOOooooosgssoo','sdssOOOoooogGGgo','gddgsoOOOoobgGso','OssoOOOOOOOsgoOO',
];

const taper=(x,y,z,height,lit)=>candle(x,y,z,height,'candle',lit);
const cup=(x,y,z)=>cube(x,y,z,4,1,4,'gilding');

function build(){
  const candelabra=lit=>[
    cube(5,0,5,6,1,6,'gilding'),cube(7,1,7,2,6,2,'gilding'),cube(2,5,7,5,1,2,'gilding'),cube(9,5,7,5,1,2,'gilding'),
    cup(1,6,6),cup(11,6,6),cup(6,7,6),
    ...taper(3,7,8,5,lit),...taper(8,8,8,6,lit),...taper(13,7,8,5,lit),
  ];
  const sconce=lit=>[
    cube(6,3,0,4,7,1,'gilding'),cube(7,4,1,2,1,3,'gilding'),cup(6,5,3),...taper(8,6,5,5,lit),
  ];
  const side=v=>['folk_vase',0,v];
  const pot=[
    cube(5,0,5,6,5,6,'folk_vase',{north:side(0),south:side(0),east:side(0),west:side(0),up:side(5),down:side(5)}),
    cube(6,5,6,4,1,4,'folk_vase',{north:['folk_vase',8,0],south:['folk_vase',8,0],east:['folk_vase',8,0],west:['folk_vase',8,0],up:null,down:null}),
    cube(5,6,5,6,1,6,'folk_vase',{north:['folk_vase',8,1],south:['folk_vase',8,1],east:['folk_vase',8,1],west:['folk_vase',8,1],up:['folk_vase',8,2],down:side(5)}),
  ];
  const stem=angle=>({from:[2,5,8],to:[14,19,8],shade:false,rotation:{origin:[8,8,8],axis:'y',angle},
    faces:{north:{texture:'#folk_flowers',uv:[14,1,2,15]},south:{texture:'#folk_flowers',uv:[2,1,14,15]}}});
  const book=(x,y,z,w,h,d,v,top)=>{
    const pages=['books',0,v+h];
    return cube(x,y,z,w,h,d,'books',{south:['books',0,v],north:pages,east:pages,west:pages,up:top,down:top});
  };
  const glass=every('snow_globe_glass',0,0);
  // A little fir, flat like a sapling.
  const tree=angle=>({from:[4.5,3,8],to:[11.5,9,8],shade:false,rotation:{origin:[8,3,8],axis:'y',angle},
    faces:{north:{texture:'#globe_fir',uv:[7,0,0,6]},south:{texture:'#globe_fir',uv:[0,0,7,6]}}});
  const legs=[0,13].flatMap(x=>[0,13].map(z=>cube(x,0,z,3,13,3,'table_leg',{up:null})));
  const paint=(x,z,v)=>cube(x,16,z,3,3,3,'carpentry_tools',{...every('carpentry_tools',8,v+1),up:['carpentry_tools',8,v],down:null});
  return {
    mirror:[
      ...[[2,0,12,15],[4,15,8,1]].map(([x,y,w,h])=>cube(x,y,0,w,h,1,'mirror',{north:'painting_back',up:['mirror',x,16-y-h]})),
    ],
    snow_globe:[
      cube(5,0,5,6,2,6,'clock_case'),cube(5,2,5,6,1,6,'globe_snow'),
      ...[45,-45].map(tree),
      cube(4,2,4,8,8,8,'snow_globe_glass',glass),
    ],
    folk_vase:[...pot,stem(45),stem(-45)],
    folk_vase_empty:pot,
    book_stack:[
      book(3,0,4,10,3,8,0,['book_cloth',0,0]),book(4,3,4,9,2,8,6,['book_cloth',0,8]),book(3,5,5,8,3,7,10,['book_cover',0,0]),
    ],
    desk_globe:[
      cube(5,0,5,6,1,6,'clock_case'),cube(7,1,7,2,1,2,'gilding'),
      // A brass arc holds the globe at both poles.
      cube(7,2,7,5,1,2,'gilding'),cube(12,2,7,1,10,2,'gilding'),cube(7,11,7,5,1,2,'gilding'),
      cube(4,3,4,8,8,8,'globe_map',{south:['globe_map',0,0],east:['globe_map',8,0],north:['globe_map',0,8],west:['globe_map',8,8],up:'globe_snow',down:'globe_snow'}),
    ],
    candelabra:candelabra(true),candelabra_unlit:candelabra(false),
    wall_sconce:sconce(true),wall_sconce_unlit:sconce(false),
    carpentry_table:[
      cube(0,13,0,16,3,16,'carpentry_front',{up:'carpentry_top',down:'table_planks',
        ...Object.fromEntries(['north','south','east','west'].map(s=>[s,['carpentry_front',0,0]]))}),
      ...legs,
      cube(3,8,2,10,5,12,'table_planks',{south:['carpentry_front',3,3],up:null}),
      cube(1,2,1,14,1,14,'table_planks'),
      cube(4,3,3,8,2,10,'table_planks'),cube(5,5,4,5,1,8,'carpentry_top'),
      // An iron vise on the front edge.
      cube(10,12,16,4,3,1,'gilding_iron'),cube(11,13,17,2,1,1,'gilding_iron'),cube(10,12,18,4,3,1,'gilding_iron'),
      // A saw, a plane and two pots of paint.
      cube(2,16,2,8,1,3,'carpentry_tools',{up:['carpentry_tools',0,0],down:null,...Object.fromEntries(['north','south','east','west'].map(s=>[s,['carpentry_tools',0,0]]))}),
      cube(10,16,2,4,1,3,'carpentry_tools',{up:['carpentry_tools',0,4],down:null,...Object.fromEntries(['north','south','east','west'].map(s=>[s,['carpentry_tools',0,4]]))}),
      cube(9,16,9,5,2,3,'carpentry_tools',{...every('carpentry_tools',0,12),down:null}),cube(10,18,10,1,1,1,'clock_case'),
      paint(2,10,4),paint(5,11,8),
    ],
  };
}

export function ornamentModels(emit,skin){
  const glass={s:'#a9cbd4',t:'#c0dfe6',u:'#dff1f4'};
  skin('mirror',tile({...base,...glass,0:'#7a3a0c'},mirror));
  skin('gilding',tile(base,repeat(['4444','3444','4454','4543','3433','4344','4443','2322'])));
  skin('gilding_iron',tile(base,repeat(['pppq','oppp','ppop','nono'])));
  skin('folk_vase',tile({w:'#f4f1e8',x:'#d4d0c6',b:'#5a86cc',B:'#2c50a0',a:'#2a2420'},vase));
  skin('folk_flowers',tile({r:'#ed302c',R:'#bf2529',k:'#3a1a18',b:'#466aeb',B:'#728ff1',a:'#2a4cc7',y:'#ffec4f',Y:'#fed639',o:'#f19d25',g:'#4a8f28',G:'#2b702a'},flowers).map((p,i)=>i>=12*16&&p==='#2a4cc7'?'#204626':p));
  const cloth={r:'#b03028',R:'#7c1e1c',u:'#355f9c',U:'#23426f',v:'#3d7a3a',V:'#285428',w:'#f0e6cc',W:'#d4c6a4'};
  skin('books',tile({...base,...cloth},books));
  skin('book_cover',tile({...base,...cloth},cover));
  skin('book_cloth',tile({...base,...cloth},cloths));
  skin('snow_globe_glass',tile({s:'#a9cbd4',S:'#8db6c2',t:'#e6f6f8'},flakes));
  skin('globe_snow',tile({a:'#f6fafb',b:'#e2edf2'},repeat(['aaab','abaa','aaaa','baaa'])));
  skin('globe_fir',tile({a:'#1c3020',b:'#294a2c',c:'#4d7d4b',w:'#efefef',t:'#4c341b',y:'#fed639'},[
    '...y............','..wcb...........','...ba...........','.wccbb..........','wccbbba.........','...t............',
    ...Array(10).fill('................')]));
  skin('globe_map',tile({w:'#eef4f6',O:'#28529c',o:'#3468b8',s:'#4a86d0',g:'#64a046',G:'#4a8436',d:'#d6bf78',b:'#8a7a52'},map));
  skin('table_leg',tile(base,repeat(log)));
  skin('table_planks',tile(base,planks));
  skin('carpentry_top',tile(base,tableTop));
  skin('carpentry_front',tile(base,tableFront));
  skin('carpentry_tools',tile({...base,r:'#d0402e',R:'#a02c22',u:'#4478c4',U:'#2f5698'},tools));
  for(const [id,elements] of Object.entries(build()))emit(id,blockModel(elements));
}
