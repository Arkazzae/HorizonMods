// node design/furniture.mjs — independent block models, one 16px skin each.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { lightScript, lightModels } from './string-lights.mjs';
import { ideas, rewards } from './lib/furniture-ideas.mjs';
import { playerSkins } from './lib/player-skins.mjs';
import { gifts } from './lib/gift-models.mjs';
import { adventCandles, pixels, hotChocolate } from './lib/props.mjs';
import { wreath } from './lib/advent-models.mjs';
import { hearthModels } from './lib/hearth-models.mjs';
import { windows, winterView } from './lib/window-models.mjs';
import { diningTables } from './lib/table-models.mjs';
import { bells } from './lib/bell-models.mjs';
import { stockings } from './lib/stocking-models.mjs';
import { trees } from './lib/tree-models.mjs';
import { curtains } from './lib/curtain-models.mjs';
import { baubles } from './lib/bauble-models.mjs';
import { bounds, display } from './lib/model.mjs';
import { texturePng, encodePng } from './lib/png.mjs';
import { cornersOf } from './lib/preview.mjs';

const root = new URL('../mod/',import.meta.url);
const assets = 'assets/christmasdecor/';
for (const dir of ['models', 'textures']) mkdirSync(new URL(assets+dir+'/block/',root),{recursive:true});

const palette = {};
function ramp(keys, hex) {
  hex.split(' ').forEach((v,i)=>palette[keys[i]]='#'+v);
}
ramp('0123456789','291b13 392516 48311c 573a22 674829 765431 835e37 906b41 a37b4c b68b58');
ramp('abcd','601c1b 8b2422 ab302a c54031');
ramp('efgh','17382d 285139 396a43 508048');
ramp('iIjJ','29272a 464246 716861 938575');
ramp('+*xo','b87427 f3b849 fbe8bc d6b581');
const series = [[]];
const ornaments = {};
const firs = [];
const hearths = [];
const socks = [];
const chimes = [];
const tables = [];
const glazing = {};
const advent = [];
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
function piece(key, name, grid, elements, pitch=.39, colours=palette, prefix='spruce_', variant) {
  const id = prefix+key;
  const rows = grid.trim().split('\n').map(s=>s.replaceAll(' ',''));
  for (const row of rows) if(row.length!==16 || [...row].some(k=>!(k in colours))) throw Error(key+' '+row);
  if (rows.length!==16) throw Error(key+' missing row');
  const png = texturePng([[...rows.join('')].map(k=>colours[k])]);
  const model = {parent:'minecraft:block/block',textures:{particle:'#skin',skin:'christmasdecor:block/'+id},
    display:display(bounds(elements.map(e=>e.from.concat(e.to)))), elements};
  const json = JSON.stringify(model,null,2)+'\n';
  writeFileSync(new URL(assets+'models/block/'+id+'.json',root),json);
  writeFileSync(new URL(assets+'textures/block/'+id+'.png',root),png);
  const facesOf = elements=>elements.flatMap(e=>Object.entries(e.faces).map(([side,f])=>{
    const [p,q,,r] = cornersOf(e,side);
    return [[...p,...q,...r],e.light_emission?1:0,[f.texture==='#glass'?'minecraft:block/glass':0,...f.uv]];
  }));
  const quads=facesOf(elements);
  if(prefix==="strand_")return;
  if(prefix==='glass_'){
    const entry=glazing[variant.style]??={name,png:png.toString('base64')};
    entry[variant.pane?'pane':'block']={id,model,quads,pitch};
    return;
  }
  if(prefix==='table_'){
    const laid={...model,elements:[...elements,...variant.dishes]};
    writeFileSync(new URL(assets+'models/block/'+id+'_set.json',root),JSON.stringify(laid,null,2)+'\n');
    const {size,frame,top}=variant;
    const dining={laid,settings:facesOf(variant.dishes),size,frame,top};
    tables.push({id,name,model,png:png.toString('base64'),quads,pitch,dining});
    return;
  }
  if(prefix==='bell_'){
    chimes.push({id,name,model,png:png.toString('base64'),quads,pitch,bell:variant});
    return;
  }
  if(prefix==='stocking_'){
    const filled={...model,elements:[...elements,variant.parcel]};
    writeFileSync(new URL(assets+'models/block/'+id+'_filled.json',root),JSON.stringify(filled,null,2)+'\n');
    const stocking={filled,parcel:facesOf([variant.parcel])};
    socks.push({id,name,model,png:png.toString('base64'),quads,pitch,stocking});
    return;
  }
  if(prefix==='brick_'){
    const hearth={...variant};
    if(hearth.fire){
      hearth.cold={...model,elements:elements.filter(e=>!e.light_emission)};
      writeFileSync(new URL(assets+'models/block/'+id+'_unlit.json',root),JSON.stringify(hearth.cold,null,2)+'\n');
    }
    hearths.push({id,name,model,png:png.toString('base64'),quads,pitch,hearth});
    return;
  }
  if(id==='simple_wreath'){
    advent.push({id,name,model,png:png.toString('base64'),quads,pitch});
    return;
  }
  if(prefix==='tree_'){
    firs.push({id,name,model,png:png.toString('base64'),quads,pitch,tree:variant});
    return;
  }
  if(variant){
    const {size,colour,swatch}=variant;
    const group=ornaments[size] ??= {name,model,quads,pitch,variants:[]};
    if(variant.opened){
      const opened={...model,elements:variant.opened};
      writeFileSync(new URL(assets+'models/block/'+id+'_open.json',root),JSON.stringify(opened,null,2)+'\n');
      group.opened ??= {model:opened,quads:facesOf(variant.opened)};
      group.glass ??= {elements:variant.window,quads:facesOf(variant.window)};
      for(const [suffix,pose] of [['',model],['_open',opened]]){
        const glazed={...pose,textures:{...pose.textures,glass:'minecraft:block/glass'},elements:[...pose.elements,...variant.window]};
        writeFileSync(new URL(assets+'models/block/'+id+suffix+'_glass.json',root),JSON.stringify(glazed,null,2)+'\n');
      }
    }
    group.variants.push({id,colour,swatch,png:png.toString('base64'),skin:model.textures.skin});
    return;
  }
  if (prefix!=='gift_' && !ideas[id]) throw Error('Missing interaction for '+id);
  series.at(-1).push({id,name,model,png:png.toString('base64'),quads,pitch,idea:ideas[id]});
}

// A single wide back slat and a red wool insert flush with the seat.
piece('chair','Krzesło',`
877888777887 8652
7abbbbbbbba6 6532
6bddccddcdb5 7542
7bccccbcccb5 6532
6bccbccccdb5 7642
6bdccccbccb6 7542
7bccbcccccb5 6542
6bcccccbccb5 6532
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
],.34);

// Mirror the four quarters. The runner continues down the front and back.
piece('table','Stół',`
88788bco 88767678
65566cdb 6j555655
56665bco 3i233343
43344boc 66543211
77776bco 54321332
65556cob 76543754
56665bxo 75463654
34443bcb 65453754
87776bcb 65553754
6j655cdb 65463654
3i333abo 65463643
76656655 75453754
55566555 65443654
44334333 54322654
65566655 54322543
44333343 43211332
`,[
  ...feet(1,1,3,13,[13,3],[0,11]),
  ...pair(0,8,x=>pair(0,8,z=>box(x,13,z,8,3,8,[0,8,x>0],[0,0,x>0,z>0],[8,0,z>0],[8,0,x>0,z===0]))),
],.51);

piece('stool','Stołek',`
effffffffe 753643
fhhhggghgf 754643
fhggggghgf 754643
fggfgghggf 654643
fggggggfgf 654753
fhghgggggf 754643
fggggfgghf 754643
fggghggggf 654643
fggggggggf 543532
effffffffe 322321
ghggghhggg 754643
fggggggggf 754643
4333343334 654643
7j665666j6 765543
5i454455i4 654432
3223322332 433322
`,[
  ...feet(4,4,2,6,[10,4],[3,13]),
  ...pair(3,8,x=>box(x,6,3,5,2,10,[x-3,13],[x-3,0],[0,13],[10,0,x===8])),
  box(3,8,3,10,2,10,[0,10],[0,0]),
],.46);

piece('bench','Ławka',`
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
],.39);

piece('cabinet','Szafka',`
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
],.35);

piece('shelf','Półka',`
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
],.32);

// Series 2
series.push([]);

// Keep the books, drawer pulls and door trim on the front only.
function backed(part, u, v) {
  const [x,y] = part.from, [r,t] = part.to;
  part.faces.north.uv = [u,v,u+r-x,v+t-y];
  return part;
}

ramp('klmn','1b303a 294452 406173 658d96');
ramp('pqrt','8c5a30 b77c40 d39c54 e6bb78');
ramp('wz','fff7df d4caaf');

// Wool, from the deepest seam to the light catching the piping.
ramp('ABCDEFGH','52141c 6b1821 832128 97232b ab2f33 bd3d3b cd5044 d9634c');
ramp('UVWXYZ','112e27 143f33 1b503f 24624b 317458 438461');
ramp('KLMNOP','9c7753 b69670 d0b592 e0cdae f0e2c7 fff5dd');

// The seat is recessed between two open spruce arms. A rolled headrest
// caps the tufted back, with short wings above the rear posts.
piece('armchair','Fotel',`
CDDDCDDCDDDC 8754
DEFFDEEDFFED 7653
DEEDDEEDDEED 7543
DFEDEFFEDEFD 6543
DEEDDEEDDEED 7643
DEEDFEEFDEED 7653
CDEECEECEEDC 6543
BCDDCDDCDDCB 7653
ABBBBBBBBBBA 7653
CDDEEEEEDDDC 6543
DEEEFEEFEEED 7543
DEEFEEEEFEED 6432
DEEEEEEEEEED 5432
EGGFFGGFFGGE 4321
876676678767 7*64
433343333443 4+21
`,[
  ...pair(0,14,x=>[
    box(x,0,1,2,11,3,[12,3],[12,0],[12,3]),
    box(x,0,12,2,11,2,[12,3],[12,0]),
    box(x===0?-1:14,11,1,3,2,14,[12,14],[12,0],[0,14]),
    box(x,13,1,2,4,4,[0,9],[0,9],[0,9]),
  ]),
  box(2,3,1,12,2,13,[0,14],[0,0],[0,14]),
  box(2,5,1,12,3,4,[0,10],[0,9],[0,10]),
  ...pair(5,10,z=>box(2,5,z,12,3,5,[0,11,false,true],[0,9,false,z===5],[1,11,false,true])),
  box(2,8,1,12,9,4,[0,0],[0,9],[0,0]),
  box(2,17,1,12,2,4,[0,12,false,true],[0,10,false,true],[0,12,false,true]),
],.35);

// Colour groups on the spines recur in a different order on each shelf.
piece('bookcase','Regał',`
dcng hkqk nmca qgml
cdmf otqm nldc qhxo
cdmf gfql oocd rhnk
oolf gfpn mldb rgnk
bclo gftn mlco qomo
aake fepl klba pfkk
8877677888776678
6555666556655566
5544555655665545
3334433334433343
7877677877766787
6556655566656556
5455554455545555
4333443333433343
876667I**I667778
433343i++i343333
`,[
  ...pair(0,8,x=>box(x,0,4,8,2,8,[0,6],[x,6],[0,6])),
  ...pair(0,14,x=>pair(2,12,y=>box(x,y,5,2,10,6,[0,6],[0,6],[0,6]))),
  backed(box(2,2,5,12,4,6,[2,10],[2,6],[0,6]),0,6),
  box(6,3,11,4,2,1,[6,14],[6,14],[6,14]),
  ...pair(6,14,y=>[
    box(2,y,5,12,2,6,[0,6],[0,6],[0,6]),
    ...(y===6?[0,12,8]:[4,8,0]).map((u,i)=>
      backed(box(2+i*4,y+2,5,4,6,5,[u,0,y===14],[0,6],[0,6]),0,6)),
  ]),
  ...pair(0,8,x=>box(x,22,4,8,2,8,[0,6],[x,6],[0,6])),
],.25);

// Twin drawer banks and a letter with a wax seal.
piece('desk','Biurko',`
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
],.48);

// One door texture, mirrored around the central seam.
piece('wardrobe','Szafa',`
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
],.28);

// Green upholstery, square pillows and a low plinth.
piece('sofa','Sofa',`
WYYYYZZYYYYW CEEF
XYXXYXXYXXYX EEEO
WXXXXXXXXXXW EEOE
WXXWXXXXWXXW EEOE
WXXXXXXXXXXW DDDO
WXXXYXXYXXXW BCCD
WXXXXXXXXXXW DEEF
WXXXXYYXXXXW 6555
VWWWWWWWWWWV 5544
UVVVVVVVVVVU 4333
WXXYXXXXYXXW 8777
WYYYYZZYYYYW 6566
776678877667 8777
665566655565 6544
544455445444 5544
322333233223 3322
`,[
  ...pair(-5,17,x=>box(x,0,3,4,3,10,[0,13],[12,6],[0,13])),
  ...[-7,3,13].map(x=>box(x,3,2,10,2,12,[0,12],[0,0],[0,12])),
  ...pair(-4,8,x=>[
    box(x,5,4,12,3,10,[0,7],[0,0,false,true],[0,7]),
    box(x,5,2,12,10,2,[0,0],[0,0],[0,0]),
  ]),
  ...pair(-7,20,x=>box(x,5,2,3,6,12,[0,4],[0,0],[0,4])),
  ...pair(-3,11,x=>pair(0,4,dx=>box(x+dx,8,4,4,6,2,[12,0,dx>0],[12,5,false,true],[12,0]))),
],.32);

// Stepped lid with two iron straps wrapping down the front.
piece('trunk','Kufer',`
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
],.41);

// Stepped shade with a narrow cranberry border.
piece('floor_lamp','Lampa stojąca',`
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
],.24);

// A mortised frame, a separate mattress and a turned-down wool blanket.
piece('bed','Łóżko',`
DFEEEFFEF NNNN 865
EFFFFEEFF OPPO 754
DEEFEEEFE NOPP 654
DEEEFFEEE NOOO 643
DEFEFEEEE OOOP 753
DEEEEEFFE MNNN 654
CEEDDEEED 7654 654
BDDDDEDDD 5433 643
ABBBCBBBB 4332 432
NOOOOPPOOPOOONON
MNNNONNNNNOONNNM
LMMMLMMMMMMLMMML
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
],.44);

series.push([]);
gifts(box,piece);
baubles(box,piece);
curtains(box,piece);
trees(piece);
hearthModels(piece);
stockings(box,piece);
bells(box,piece);
diningTables(piece);
windows(box,piece);
lightModels(piece);

const names=['Pierniczek','Gorące kakao','Żelki','Czerwony szalik w paski','Czerwone rękawiczki','Czapka z pomponem','Nauszniki'];
const loot=rewards.map((id,i)=>({
  name:names[i],png:readFileSync(new URL('materials/'+id+'.png',import.meta.url),'base64'),
}));
const materials={'minecraft:block/glass':pixels('clear_glass')};
advent.push(adventCandles(new URL(assets,root),materials));
wreath(box,piece);
for(const item of advent){
  const candles=item.id==='advent_candles';
  const elements=candles?item.model.elements.filter(e=>!e.light_emission):item.model.elements.slice(0,-3);
  item.alternate={id:item.id+(candles?'_unlit':'_plain'),model:{...item.model,elements}};
  writeFileSync(new URL(assets+'models/block/'+item.alternate.id+'.json',root),JSON.stringify(item.alternate.model,null,2)+'\n');
}
const mugFaces=hotChocolate(materials);
const skins = playerSkins();
const cube = ['up','down','south','north','west','east'].map(side=>{
  const [a,b,,d] = cornersOf({from:[0,0,0],to:[1,1,1]},side);
  return [...a,...b,...d];
});
const page = readFileSync(new URL('furniture.html.in',import.meta.url),'utf8')
  .replace('/*RENDER*/',()=>readFileSync(new URL('render-model.js',import.meta.url),'utf8'))
  .replace('/*LIGHTS*/',()=>lightScript)
  .replace('/*MOTION*/',()=>readFileSync(new URL('furniture-motion.js',import.meta.url),'utf8'))
  .replace('/*MUG*/',()=>JSON.stringify(mugFaces))
  .replace('/*MATERIALS*/',()=>JSON.stringify(materials))
  .replace('/*PLAYER*/',()=>JSON.stringify({parts:skins[0].parts,skins:skins.map(({name,png})=>({name,png}))}))
  .replace('/*CUBE*/',()=>JSON.stringify(cube))
  .replace('/*INVENTORY*/',()=>readFileSync(new URL('furniture-inventory.js',import.meta.url),'utf8'))
  .replace('/*LOOT*/',()=>JSON.stringify(loot))
  .replace('/*HEARTHS*/',()=>JSON.stringify(hearths))
  .replace('/*GLAZING*/',()=>JSON.stringify(Object.values(glazing)))
  .replace('/*WINTER_VIEW*/',()=>encodePng(64,64,winterView()).toString('base64'))
  .replace('/*TABLES*/',()=>JSON.stringify(tables))
  .replace('/*BELLS*/',()=>JSON.stringify(chimes))
  .replace('/*STOCKINGS*/',()=>JSON.stringify(socks))
  .replace('/*ADVENT*/',()=>JSON.stringify(advent))
  .replace('/*TREES*/',()=>JSON.stringify(firs))
  .replace('/*ORNAMENTS*/',()=>JSON.stringify(ornaments))
  .replace('/*ITEMS*/',()=>JSON.stringify(series));
mkdirSync(new URL('target/',root),{recursive:true});
writeFileSync(new URL('target/christmasdecor.html',root),page);
