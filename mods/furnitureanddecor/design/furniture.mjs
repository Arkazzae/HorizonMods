import {pushChair,slides} from './lib/chair.mjs';
// node design/furniture.mjs — independent block models, 16px textures.
import { writeFileSync, mkdirSync } from 'node:fs';
import { lightModels } from './string-lights.mjs';
import { lounge } from './lib/lounge.mjs';
import { rugs } from './lib/rug.mjs';
import { gifts } from './lib/gift-models.mjs';
import { adventModels } from './lib/advent-models.mjs';
import { hearths } from './lib/hearth-models.mjs';
import { festiveModels } from './lib/festive-models.mjs';
import { householdModels } from './lib/household-models.mjs';
import { broodModels } from './lib/brood-models.mjs';
import { kitchenModels } from './lib/kitchen-models.mjs';
import { windows } from './lib/window-models.mjs';
import { diningTables } from './lib/table-models.mjs';
import { bells } from './lib/bell-models.mjs';
import { stockings } from './lib/stocking-models.mjs';
import { trees } from './lib/tree-models.mjs';
import { curtains } from './lib/curtain-models.mjs';
import { baubles } from './lib/bauble-models.mjs';
import { paintingModels } from './lib/painting-models.mjs';
import { clockModels } from './lib/clock-models.mjs';
import { ornamentModels } from './lib/ornament-models.mjs';
import { bounds, display } from './lib/model.mjs';
import { texturePng } from './lib/png.mjs';

const root = new URL('../mod/',import.meta.url);
const assets = 'assets/furnitureanddecor/';
for (const dir of ['models/block', 'models/hanging', 'textures/block']) mkdirSync(new URL(assets+dir+'/',root),{recursive:true});

const palette = {};
function ramp(keys, hex) {
  hex.split(' ').forEach((v,i)=>palette[keys[i]]='#'+v);
}
// The spruce planks, wool, spruce leaves, iron and copper of the game.
ramp('0123456789','33210f 442d17 4c341b 553a1f 614b2e 70522e 7a5a34 82613a 886539 977247');
ramp('abcd','6b1213 902120 a92b22 bb3932');
ramp('efgh','233d27 315737 38623a 42703f');
ramp('iIjJ','353535 4b4b4b 6e6e6e 8a8a8a');
ramp('+*xo','8a452d c9754f efefef c7d3d3');
// Each face starts at (u,v) in its own sheet. Its dimensions follow the cuboid.
const box = (x,y,z,w,h,d,side,top=side,ends=side,bottom=top) => {
  const faces = {};
  function face(name, origin, width, height) {
    if (!origin) return;
    const [u,v,flip,reverse] = origin;
    if (u<0 || v<0 || u+width>16 || v+height>16) throw Error(name+' outside atlas '+[u,v,width,height]);
    faces[name] = {uv:[flip?u+width:u,reverse?v+height:v,flip?u:u+width,reverse?v:v+height], texture:'#skin'};
  }
  face('up',top,w,d);
  face('down',bottom,w,d);
  face('south',side,w,h);
  face('north',side,w,h);
  face('west',ends,d,h);
  face('east',ends,d,h);
  return {from:[x,y,z],to:[x+w,y+h,z+d],faces};
};
const pair = (a,b,make) => [a,b].flatMap(make);
const feet = (x,z,thickness,height,uv,cap) =>
  pair(x,16-x-thickness,i=>pair(z,16-z-thickness,k=>box(i,0,k,thickness,height,thickness,uv,cap)));
function piece(id, grid, elements, colours=palette, variant={}) {
  const rows = grid.trim().split('\n').map(s=>s.replaceAll(' ',''));
  for (const row of rows) if(row.length!==16 || [...row].some(k=>!(k in colours))) throw Error(id+' '+row);
  if (rows.length!==16) throw Error(id+' missing row');
  const png = texturePng([[...rows.join('')].map(k=>colours[k])]);
  const model = {parent:'minecraft:block/block',textures:{particle:'#skin',skin:'furnitureanddecor:block/'+id},
    display:display(bounds(elements.map(e=>e.from.concat(e.to)))), elements};
  if(id==='spruce_bed'){
    // The bed spans two cells and is anchored at the foot.
    model.elements=structuredClone(elements);
    for(const e of model.elements){e.from[2]-=8;e.to[2]-=8;}
  }
  if(id==='spruce_floor_lamp'){
    model.elements=elements.map(e=>e.from[1]>=18?{...e,light_emission:12}:e);
  }
  const writeModel = (suffix, value) =>
    writeFileSync(new URL(assets+'models/block/'+id+suffix+'.json',root),JSON.stringify(value,null,2)+'\n');
  writeModel('',model);
  writeFileSync(new URL(assets+'textures/block/'+id+'.png',root),png);
  if(variant.opened){
    writeModel('_open',{...model,elements:variant.opened});
  }else if(variant.parcel){
    writeModel('_filled',{...model,elements:[...elements,variant.parcel]});
  }else if(id==='spruce_chair'){
    for(const [pose,distance] of Object.entries(slides)){
      if(distance)writeModel('_'+pose,pushChair(model,distance));
    }
  }
}

// A single wide back slat and a red wool insert flush with the seat.
piece('spruce_chair',`
877888777887 8652
7abbbbbbbba6 6532
6bcccdddccb5 7542
7bccdddcccb5 6532
6bcccccccbb5 7642
6bccccccccb6 7542
7bcddcccccb5 6542
6bcccccbbbb5 6532
6abbbbbbbba5 5321
544455445443 4321
876778877678 5432
66*556676*55 6432
55+444555+44 6532
433343333433 5432
766655666776 4321
332233323332 2211
`,[
  ...feet(3,3,2,7,[12,9],[4,11]),
  ...pair(3,8,z=>box(2,7,z,12,2,5,[0,14],[0,z-3],[z-3,14],[0,10,false,z===3])),
  ...pair(3,11,x=>box(x,9,3,2,7,2,[12,0],[4,10])),
  box(3,16,3,10,4,2,[1,10],[0,14],[12,0]),
]);

// Mirror the four quarters. The runner continues down the front and back.
piece('spruce_table',`
88788ooo 88767678
65566bcc 6j555655
56665bco 3i233343
43344boc 66543211
77776bco 54321332
65556bcc 76543754
56665bco 75463654
34443boo 65453754
87776bcc 65553754
6j655bco 65463654
3i333oxo 65463643
76656655 75453754
55566555 65443654
44334333 54322654
65566655 54322543
44333343 43211332
`,[
  ...feet(1,1,3,13,[13,3],[0,11]),
  ...pair(0,8,x=>pair(0,8,z=>box(x,13,z,8,3,8,[0,8,x>0],[0,0,x>0,z>0],[8,0,z>0],[8,0,x>0,z===0]))),
]);

piece('spruce_stool',`
fggggggggf 753643
gghhhhhggg 754643
ghhhhhhhgg 754643
ghhhggggfg 654643
gghggggffg 654753
gggggggggg 754643
gggggghhgg 754643
gfgggghhhg 654643
gffggggggf 543532
ffffffffff 322321
ggghhhhhhg 754643
eeffffffee 754643
4333343334 654643
7j665666j6 765543
5i454455i4 654432
3223322332 433322
`,[
  ...feet(4,4,2,6,[10,4],[3,13]),
  ...pair(3,8,x=>box(x,6,3,5,2,10,[x-3,13],[x-3,0],[0,13],[10,0,x===8])),
  box(3,8,3,10,2,10,[0,10],[0,0]),
]);

piece('spruce_bench',`
887776678877 7653
6555j5665566 6543
5656i5445555 5432
322333343323 4321
887678876678 7653
6555j5655566 6543
5655i6556655 6432
333233343333 4321
766556677665 7532
433433344343 6532
765567776556 6542
543345566455 7542
533234445433 6432
322222323222 5432
766556655666 4321
433233343334 3211
`,[
  ...pair(-4,8,x=>box(x,7,4,12,2,8,[0,8],[0,0,x>0])),
  ...pair(-1,14,x=>[
    box(x,0,4,3,2,8,[12,0],[12,8],[0,8]),
    box(x,2,5,3,5,6,[12,8],[12,0],[0,9]),
  ]),
  box(2,3,7,12,2,2,[0,14]),
]);

piece('spruce_cabinet',`
87677887766778 74
76566556765566 64
54455544556654 53
43333344333343 53
78776778777667 64
66655565566556 54
55445556554456 64
43334433333443 53
87776667887776 54
66555666665556 43
54455545555654 32
28877667877882 21
27665IjjI56662 *+
26555iiii55562 +3
25554455445552 21
11111111111111 10
`,[
  box(1,0,3,14,2,10,[0,9],[0,0]),
  box(1,2,4,14,10,8,[0,1],[0,0]),
  ...pair(2,7,y=>[
    box(1,y,12,14,5,1,[0,11],[0,0],[14,2]),
    box(7,y+2,13,2,1,1,[14,12],[14,12],[14,12],[14,13]),
  ]),
  box(0,12,3,16,2,10,[0,0],[0,0],[0,0]),
]);

piece('spruce_shelf',`
7887766788777678
6555665544556656
5566555566554455
4333443333334433
8877678776677876
6655666556555655
5665545555666556
3334433333443333
8877678776677876
65j6566656556j56
43i4343333433i34
7543654375436443
6542654375436542
6542754365436542
5432543254325432
3221322132213221
`,[
  box(0,11,0,16,3,8,[0,8],[0,0],[4,8]),
  box(1,8,0,14,3,2,[1,4],[1,0]),
  ...pair(1,12,x=>[
    box(x,3,0,3,5,2,[0,11],[1,0],[4,11]),
    box(x,7,2,3,4,4,[4,11],[0,0],[8,11]),
  ]),
]);

// Keep the drawer pulls and door trim on the front only.
function backed(part, u, v) {
  const [x,y] = part.from, [r,t] = part.to;
  part.faces.north.uv = [u,v,u+r-x,v+t-y];
  return part;
}

ramp('klmn','202b61 2c3b85 3a4da5 455abe');
ramp('pqrt','5f2a18 8a452d b0603f d07c55');
ramp('wz','ffffff c7d3d3');

// Wool, from the deepest seam to the light on a fold.
ramp('ABCDEFGH','5a0f10 6b1213 851a1a 902120 a22722 ac2922 b53129 bf3b33');
ramp('KLMNOP','8f9a9c a8b0b1 c7d3d3 e0e5e5 efefef ffffff');

// Twin drawer banks and a letter with a wax seal.
piece('spruce_desk',`
877667887767 oxxx
655556655566 xozz
556665544555 xzxz
433344333334 xxzz
787768877676 xzxx
655566554556 xzxz
556654455665 xxcb
433433334433 oxxa
887767877667 7554
665566655655 lmlk
556554555566 nmmk
333443333344 lkkk
87766778 87655776
65I**I56 65556665
55i++i45 55544455
33222233 32223323
`,[
  ...pair(-4,8,x=>box(x,13,2,12,2,12,[0,0],[0,0,x===8],[0,2])),
  ...pair(-3,11,x=>backed(box(x,9,3,8,4,10,[0,12],[0,0],[1,0]),0,0)),
  ...[-3,16].flatMap(x=>pair(3,10,z=>box(x,0,z,3,9,3,[9,0],[8,12]))),
  ...pair(4,8,x=>box(x,15,4,4,1,8,[12,7,x===8],[12,0,x===8],[0,12],[0,0])),
  box(14,15,4,3,2,3,[12,10],[12,9],[12,10],[0,0]),
  box(15,17,5,1,1,1,[14,10],[15,11]),
]);

// One door texture, mirrored around the central seam.
piece('spruce_wardrobe',`
8777763 877876675
6555553 665665554
6jI5443 565554555
6543353 433344433
6534453 787767876
6543453 665566555
6544353 556655456
65434*3 433443334
65434t3 887767778
65344+3 655566655
6543353 566555454
6553453 433333433
6jI4453 787767876
6543353 665566555
6555553 655566655
4333332 433344433
`,[
  ...pair(0,8,x=>box(x,0,4,8,2,9,[7,0],[7,0],[7,0])),
  ...pair(1,8,x=>backed(box(x,2,5,7,16,7,[0,0,x===8],[7,0],[7,0]),7,0)),
  ...pair(6,9,x=>box(x,8,12,1,3,1,[5,7],[5,7])),
  ...pair(0,8,x=>box(x,18,4,8,2,9,[7,0],[7,0],[7,0])),
]);

// Stepped lid with two iron straps wrapping down the front.
piece('spruce_trunk',`
87Jj8766 87Jj6778
65jI5566 66jI5665
56Ij6655 55Ij5655
43ii3333 33ii3333
87Jj6778 87Jj6667
66jI5556 56jI5655
55Ij5665 55Ij5554
43ii3343 33ii4433
87Jj8777 87Jj7776
65jI5666 66jI5566
56Ij6556 55Ij5555
43ii3343 33ii4433
32ii2222 32223322
87Jj7766 8*tt+788
66jI6556 6+ii+565
43ii3334 4++++343
`,[
  ...pair(0,8,x=>[
    box(x,0,2,8,9,12,[0,4,x===8],[0,0,x===8],[1,3]),
    box(x,9,2,8,3,12,[0,13,x===8],[0,0,x===8],[1,0]),
    box(x,12,3,8,2,10,[0,0,x===8],[0,1,x===8],[2,0]),
  ]),
  box(6,7,14,4,4,1,[9,12],[9,13],[9,12]),
]);

// Stepped shade with a narrow cranberry border.
piece('spruce_floor_lamp',`
rttttttttttr 8754
tooxoxxxoxot 7654
oxxwxxxxwxxo 6543
oxxxxxwxxxxo 7543
oxwxxxxxxwxo 6543
oxxxxxwxxxxo 6543
oxxwxwxxxwxo 7543
tooxoxxxoxot 6543
cbbccbbccbbc 6543
bxbcbxbcbxbc 7543
cbbccbbccbbc 6543
pttrttrttrtp 5432
877767887767 *tr+
665556665655 +rq+
554455555544 4321
333343333333 3211
`,[
  ...pair(4,8,z=>box(4,0,z,8,2,4,[0,12],[0,12,false,z===8],[0,12])),
  box(6,2,6,4,2,4,[0,13],[0,12],[0,13]),
  box(7,6,7,2,10,2,[12,0],[12,0]),
  ...pair(4,16,y=>box(6,y,6,4,2,4,[12,12],[12,12])),
  box(2,18,2,12,4,12,[0,8],[0,0],[0,8]),
  ...pair(3,8,z=>box(3,22,z,10,5,5,[1,1],[1,0,false,z===8])),
  box(4,27,4,8,2,8,[2,0],[2,0]),
  box(7,29,7,2,1,2,[13,12],[13,12]),
],{...palette,o:'#f2dda6',x:'#fbeec4',w:'#fffbe8',t:'#b0603f',r:'#8a452d'});

// A mortised frame, a separate mattress and a turned-down wool blanket.
piece('spruce_bed',`
FEEEEFFFF NOON 865
EEEFFFFEE OPPO 754
EEFFFEEEE OPPO 654
EFFEEEEFF OPPO 643
DEEEEFFFF OOPO 753
DEEFFFFEE MNNM 654
DEFFFEEEE 7654 654
CCDDDEDDD 5433 643
ABBBBABBB 4332 432
NOOOOPPPPPOOOOON
MNNNNNOOOONNNNNM
LMMMMMMMMMMMMMML
8877677888777678
6555666556555655
5665544555665554
4333433334433333
`,[
  ...pair(0,13,x=>[
    box(x,0,-8,3,7,3,[13,2],[8,12]),
    box(x,7,-8,3,9,3,[13,0],[8,12]),
    box(x,0,21,3,9,3,[13,0],[8,12]),
  ]),
  box(3,3,-8,10,4,3,[0,12],[0,12]),
  box(3,3,21,10,4,3,[0,12],[0,12]),
  ...pair(7,11,y=>box(3,y,-8,10,4,2,[0,12],[0,12])),
  // Each cross plank is one strip of the wood grain on both faces.
  ...[-5,-1,3,7,11,15,19].map(z=>box(0,3,z,16,3,Math.min(4,21-z),[0,13],[0,12],[z+5>12?8:0,13])),
  ...pair(-5,8,z=>box(1,6,z,14,3,13,[0,9],[0,0],[0,9])),
  ...pair(-5,-2,z=>box(1,9,z,14,1,3,[0,9],[0,9])),
  ...[2,6,10].map(x=>box(x,10,-4,4,2,5,[9,4],[9,0,x===10],[0,10])),
  ...pair(0,8,x=>pair(4,13,z=>box(x,9,z,8,2,9,[0,7],[0,0,x===8,z===4],[0,7]))),
  box(0,9,1,16,3,3,[0,9],[0,9]),
]);

gifts(box,piece);
curtains(box,piece);
stockings(box,piece);
windows(box,piece);
lightModels(piece);


const writeModel=dir=>(id,model)=>writeFileSync(new URL(assets+'models/'+dir+'/'+id+'.json',root),JSON.stringify(model,null,2)+'\n');
const writeSkin=(id,pixels)=>writeFileSync(new URL(assets+'textures/block/'+id+'.png',root),texturePng([pixels]));
paintingModels(writeModel('block'),writeSkin);
clockModels(writeModel('block'),writeModel('hanging'),writeSkin);
ornamentModels(writeModel('block'),writeSkin);
lounge(writeModel('block'),writeSkin);
rugs(writeModel('block'),writeSkin);
diningTables(writeModel('block'),writeSkin);
hearths(writeModel('block'),writeSkin);
baubles(writeModel('block'),writeSkin);
bells(writeModel('block'),writeSkin);
trees(writeModel('block'),writeSkin);
adventModels(writeModel('block'),writeSkin);
festiveModels(writeModel('block'),writeSkin);
householdModels(writeModel('block'),writeModel('hanging'),writeSkin);
broodModels(writeModel('block'),writeSkin);
kitchenModels(writeModel('block'),writeModel('hanging'),writeSkin);
