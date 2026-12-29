// Fishing outfit.
import {box,outfit,pair,part} from './outfit.mjs';
const ink={k:'24272e',d:'293a44',b:'395461',B:'507783',t:'277374',T:'479793',a:'91ccc2',
  w:'eee6c9',W:'fff6df',y:'db8e23',Y:'f2b638',z:'ffdb62',o:'9c5422',
  l:'67402d',L:'965d33',c:'c4864c',g:'395348',G:'556d53',s:'78916a',r:'992f29',R:'df4935'};
const icons={
  hat:['....kkkkkk....','...kzzzzYYk...','...kzYYYYyk...','...kYYYYyyk...','..kbbbbbdddk..','.kzzYYYYYYyyk.','kzzYYYYYYYyyok','kooyyyyyyyookk','.kkkkkkkkkkk..'],
  scarf:['..kkkkkkkk..','.kTTTTTTTtk.','kTTttttttttk','kwwwwwwwwwwk','kTtTTTTttttk','.kkkTTtkkkk.','...kTttkTtk.','...kTttkttk.','...kwwwkwwwk','...kTttkkkk.','...kkkkk....'],
  sweater:['...kk..kk...','..kzzkkzzk..','.kzYywwyYYk.','kzYYykkyYYYk','kYYYyccyYYyk','kYYkykkykYyk','kYYkYccYkYyk','kYYkYkkYkYyk','kyykoccokyyk','kbbkYkkYkbbk','kkkkykkykkkk','...kkkkkk...'],
  pants:['.kkkkkkkkkk.','.ksGGGGGGgk.','.kLLLLLLLlk.','.kGGGGGGGgk.','.ksGGGGGGgk.','.ksGGkkGGgk.','.kGGgkkGGgk.','.kGGgkkGGgk.','.kGGgkkGGgk.','.kgggkkgggk.','.kkkkkkkkkk.'],
  boots:['.kkkk..kkkk.','.kYYk..kYYk.','.kbbk..kbbk.','.kbdk..kbdk.','.kbdk..kbdk.','kbbdk..kdbbk','kdddk..kdddk','kkkkk..kkkkk'],
  mittens:['..kkkk..kkkk..','..kcck..kcck..','..kTTk..kTTk..','kkkTtk..ktTkkk','kTTTtk..ktTTTk','kTTttk..kttTTk','.ktttk..ktttk.','..kkk....kkk..'],
  ornament:['.kkkkkkkkkkkk.','kLLLLLccLLLLLk','kllkkkYYkkkllk','.kkccckkkkwkkk.','..kLLLk.kRRk..','..klwlk.kwwk..','..kkkkk..kk...'],
};
const tiles=['yYz','oyY','dbB','bBT','tTa','btT','gGs','dgG','kdb','lLc','olL','wWw','rRR','cYz'];
const kit={
  hat:[part('Head',box(0,[-4.5,29,-4.5],[4.5,33.6,4.5]),box(2,[-4.6,29,-4.6],[4.6,30,4.6]),
    box(1,[-5.8,28.25,-5.8],[5.8,29,5.8]),box(0,[-5.6,28,-5.85],[5.6,28.55,5.85]),
    box(13,[-3,29,4.61],[-2,30,4.97]))],
  scarf:[part('Body',box(5,[-5,22,-3.6],[5,24.3,3.6]),box(11,[-5.05,22.55,-3.66],[5.05,23.15,3.66])),
    {...part('Body',box(4,[1,16,3.1],[3,22,3.85]),box(11,[.96,16.75,3.06],[3.04,17.4,3.9])),pivot:[2,22,3.45],sway:'Scarf'}],
  sweater:[part('Body',box(0,[-4,12,-2],[4,24,2],.59),box(1,[-.5,12,2.61],[.5,22,2.95]),
    ...[15,18,21].map(y=>box(13,[-.32,y,2.96],[.32,y+.65,3.23])),
    box(1,[-3.8,16,2.62],[-1.2,18.3,3.03]),box(0,[-3.95,17.9,3.04],[-1,18.7,3.27]),
    box(1,[-3.6,19,-3.53],[3.6,23,-2.61]),box(0,[-3.75,20,-3.7],[3.75,22,-3.54])),
    ...pair('Arm',box(0,[4,15,-2],[8,24,2],.62),box(1,[4,15.2,-2],[8,15.5,2],.66))],
  pants:pair('Leg',box(6,[0,3,-2],[4,12,2],.36),box(7,[.45,5,2.4],[3.55,8,2.72])),
  boots:pair('Leg',box(8,[0,0,-2],[4,1,3.4],.12),box(2,[0,1,-2],[4,4,2],.13),
    box(8,[0,1,2.17],[4,2,3.3],.09),box(0,[0,3.9,-2],[4,4.5,2],.18)),
  mittens:pair('Arm',box(5,[4,12,-2],[8,15,2],.67),box(9,[4,15,-2],[8,15.35,2],.73)),
  ornament:[part('Body',box(10,[-4.8,13,-2.85],[4.8,14.6,2.85]),box(13,[-1,13,2.9],[1,14.6,3.28]),
    box(9,[-4.65,11.9,2.95],[-1.6,14.9,4.1]),box(10,[-4.7,13.8,4.13],[-1.5,14.9,4.5]),box(13,[-3.5,13.4,4.53],[-2.8,14.1,4.78])),
    {...part('Body',box(9,[2.82,13.1,3.22],[3.18,14.6,3.58]),box(12,[2.22,12.1,2.9],[3.78,13.15,4.35]),
      box(11,[2.22,11.1,2.9],[3.78,12.08,4.35]),box(8,[2.78,10.45,3.22],[3.22,11.1,3.66])),pivot:[3,14.6,3.1],sway:'Bell'}],
};
outfit('fisher',{ink,icons,tiles,kit});
