// Christmas baubles: a ball of a few plain boxes like the lamps of the game, with its roundness
// painted in a few hard tones, under a gold cap with a loop.
import {block,cross,drawing,publish} from './paint.mjs';

// Dark rim, three tones of the glass, a light one, the shine and its brightest pixel.
const glass={
  red:'5e0f12 851518 a01f1f b92b27 d03a2f e8705a f9b8a0',
  gold:'8c5a12 b97a1c d39632 f0b52a fed639 fff68d feffbd',
  green:'123a1c 1a5226 236b31 2f843c 45a04f 82c983 c6ecc0',
  blue:'14265e 1c3a86 2450a4 2f66bd 477fd2 86b2ec c9e0fb',
  purple:'331552 4a2374 633296 7a45b0 935fc6 bd95e2 e4d0f7',
  silver:'6c757c 8e979d adb5b9 c4cacd dadedf f2f2f2 ffffff',
};
// The front of the balls with their corners cut off. Every side looks the same.
const large=[
  '..344443..',
  '.35554433.',
  '3566544433',
  '4565444332',
  '4454443332',
  '4444433322',
  '3444333221',
  '3333322211',
  '.22222111.',
  '..111100..',
];
const small=[
  '.3443.',
  '356433',
  '465332',
  '443322',
  '332221',
  '.2110.',
];
// What is painted on the large ones: A and B in the light, a and b in the shade. The first number is the row it starts in.
const patterns={
  teeth:[4,'aA..AA..aa','AAAAAAAAaa','aA..AA..aa'],
  beads:[3,'AAAAAAAAaa','AAAAAAAAaa','.B.BB.BB.b','AAAAAAAAaa'],
  stripes:[4,'AAAAAAAAaa','..........','AAAAAAAAaa'],
  snow:[0,'BBBBBBBBBB','BBBBBBBBBB','BBBBBBBBBB','BBABBBBABA','B..BB.A..A','...A......'],
  star:[3,'....Aa....','...AAAa...','..AABAaa..','...AAaa...','....Aa....'],
  flake:[2,'....AA....','..A.AA.a..','...AAAa...','.AAA..aaa.','...AAAa...','..A.AA.a..','....AA....'],
};
const painted={
  red:['teeth','fee048 d39632'],gold:['stripes','ac2922 851a1a'],green:['stripes','fee048 d39632'],
  blue:['snow','dfe9ea b9cccf f7fbfb dfe9ea'],purple:['star','fee048 d39632 feffbd'],silver:['flake','4a6db4 385593'],
};

/** Rounds a ball: every box shows the part of the drawing that lies in front of it. */
function ball(size,y,boxes,picture,crown){
  const edge=8-size/2;
  return boxes.map(([w,h,d])=>{
    const [x0,y0,z0]=[8-w/2,y+(size-h)/2,8-d/2];
    return block(x0,y0,z0,w,h,d,(side,fw,fh)=>{
      const across=side==='east'||side==='west'?z0-edge:x0-edge;
      if(side==='up'||side==='down')return crown[side](fw,fh);
      const top=y+size-y0-h;
      return Array.from({length:fh},(_,j)=>Array.from({length:fw},(_,i)=>picture[top+j][across+i]??picture[top+j][across+(i?i-1:i+1)]));
    });
  });
}

export function baubles(emit,skin){
  const cap=(side,w,h)=>side==='up'?drawing('b',...['3332','3221','3221','2110'].slice(0,h).map(r=>r.slice(0,w)))():drawing('b','3132'.slice(0,w))();
  const loop=drawing('b','.32.','3..1','2..1'),ring=drawing('b','332','3.1');
  const models={};
  for(const [key,text] of Object.entries(glass)){
    const tone=text.split(' ').map(c=>'#'+c);
    const paint=rows=>rows.map(row=>[...row].map(c=>c==='.'?undefined:tone[c]));
    const [name,colours]=painted[key],[A,a,B=A,b=a]=colours.split(' ').map(c=>'#'+c),ink={A,a,B,b};
    const dressed=paint(large),[from,...rows]=patterns[name];
    rows.forEach((row,j)=>[...row].forEach((c,i)=>{if(ink[c]&&dressed[j+from][i])dressed[j+from][i]=ink[c];}));
    // From above the light falls on the upper left, below is the shade.
    const crown={
      up:(w,h)=>Array.from({length:h},(_,j)=>Array.from({length:w},(_,i)=>tone[i+j<2?5:i+j<w?4:i+j>w+h-4?2:3])),
      down:(w,h)=>Array.from({length:h},(_,j)=>Array.from({length:w},(_,i)=>tone[i&&j&&i<w-1&&j<h-1?1:0])),
    };
    models['bauble_large_'+key]=[
      ...ball(10,2,[[8,8,8],[10,6,8],[8,6,10],[6,10,6]],dressed,name==='snow'?{...crown,up:(w,h)=>crown.up(w,h).map(row=>row.map((_,i)=>i?B:b))}:crown),
      block(6,12,6,4,1,4,cap,{down:null}),...cross(8,13,8,loop),
    ];
    models['bauble_small_'+key]=[
      ...ball(6,7,[[6,4,4],[4,4,6],[4,6,4]],paint(small),crown),
      block(7,13,7,2,1,2,cap,{down:null}),...cross(8,14,8,ring),
    ];
  }
  publish('bauble',models,emit,skin);
}
