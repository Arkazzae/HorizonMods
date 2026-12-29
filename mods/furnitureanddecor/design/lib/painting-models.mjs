// Paintings one pixel thick, with the frame in the picture. A soft background
// in broken brush strokes sits behind one crisp subject.
import {cube,blockModel,tile,ramp} from './cuboid.mjs';

function hash(x,y,seed){
  let h=Math.imul(x|0,374761393)+Math.imul(y|0,668265263)+Math.imul(seed,2147483647);
  h=Math.imul(h^(h>>>13),1274126177);
  return ((h^(h>>>16))>>>0)/4294967296;
}
// Strokes are three pixels long and start at a different place on each row.
const stroke=(x,y,seed)=>hash(Math.floor((x+Math.floor(hash(0,y,seed+9)*3))/3),y,seed);
const list=text=>text.split(' ').map(hex=>'#'+hex);

class Canvas{
  constructor(cols,rows){
    [this.w,this.h]=[cols*16,rows*16];
    this.pixels=Array(this.w*this.h).fill(null);
  }
  set(x,y,colour){
    [x,y]=[Math.round(x),Math.round(y)];
    if(colour&&x>0&&y>0&&x<this.w-1&&y<this.h-1)this.pixels[y*this.w+x]=colour;
  }
  /** Colours a region with a ramp. `at` gives the place on the ramp from 0 to 1, or null to skip the pixel. */
  paint(tones,seed,rough,at){
    for(let y=1;y<this.h-1;y++)for(let x=1;x<this.w-1;x++){
      const t=at(x,y);
      if(t==null)continue;
      const i=t*(tones.length-1)+(stroke(x,y,seed)-.5)*rough;
      this.set(x,y,tones[Math.max(0,Math.min(tones.length-1,Math.round(i)))]);
    }
  }
  stamp(x,y,rows,palette){
    rows.forEach((row,j)=>[...row].forEach((key,i)=>{
      if(key==='.')return;
      if(!palette[key])throw Error('No colour for '+key);
      this.set(x+i,y+j,palette[key]);
    }));
  }
  /** A spruce in tiers of three rows, with its trunk on row `foot`. */
  spruce(x,foot,height,tones,snow){
    this.set(x,foot,tones[0]);
    for(let j=0;j<height;j++){
      const half=[0,1,1,1,2,2,1,2,3,2,3,4][Math.min(j,11)];
      for(let dx=-half;dx<=half;dx++){
        const tone=dx>0||(half===0&&j)?0:dx===-half?2:1;
        this.set(x+dx,foot-height+j,snow&&j%3===2&&dx<0?snow:tones[Math.min(tone,tones.length-1)]);
      }
    }
  }
  frame(tones){
    for(let y=0;y<this.h;y++)for(let x=0;x<this.w;x++){
      if(x&&y&&x<this.w-1&&y<this.h-1)continue;
      const lit=y===0||x===0?1:0;
      this.pixels[y*this.w+x]=tones[Math.min(tones.length-1,lit+(hash(x,y,3)>.62?1:0))];
    }
  }
}
const oak=list('3a1d0c 4b2810 5e3616'),dark=list('22140a 2f1c0e 3d2614'),warm=list('5d2f12 7a4218 935522');

const scenes={
  // A lit cabin in a snowy valley.
  cabin(c){
    c.paint(list('0c1230 121b42 1a2a58 24406e 34597e 527a92'),1,1.1,(x,y)=>y/19);
    for(const [x,y] of [[4,3],[11,6],[17,2],[25,4],[33,2],[38,7],[44,4],[7,10],[29,8],[42,11]])c.set(x,y,'#cfdcec');
    const glow=list('2c5a78 2f8078 44ab84 7bd69a c2f3bb');
    for(let x=1;x<47;x++){
      const low=9+3.2*Math.sin(x*.17+.4)+1.3*Math.sin(x*.43);
      const tall=4+4*hash(x>>1,0,5);
      for(let i=0;i<tall;i++)if(i<2||hash(x,i,6)>.22)
        c.set(x,low-i,glow[Math.max(0,Math.round(4*(1-i/tall)-(hash(x,i,7)>.6?1:0)))]);
    }
    const peak=x=>17-6*Math.max(0,1-Math.abs(x-9)/9)-8*Math.max(0,1-Math.abs(x-38)/11)-3*Math.max(0,1-Math.abs(x-24)/8);
    c.paint(list('22365c 2d4670 3c5a86 587ca6 9fbfd8 d5e6f0'),11,1,(x,y)=>{
      const top=peak(x);
      if(y<top||y>21)return null;
      const snow=y-top<3.2+hash(x,0,8)*1.6;
      const west=x<9||(x>17&&x<24)||(x>29&&x<38);
      return snow?(west?1:.72):(west?.42:.12);
    });
    c.paint(list('6f94bc 8fb2d2 b0cde2 d0e3ef eef6fa'),21,1.2,(x,y)=>{
      const top=20+Math.sin(x*.13)*1.2;
      return y<top?null:.95-(y-top)/20;
    });
    for(const [x,foot,height] of [[4,24,9],[9,22,7],[41,23,9],[45,26,11],[35,21,5]])
      c.spruce(x,foot,height,list('12281f 1c3c2c 2a5439'),'#c6dcea');
    c.stamp(16,12,[
      '...........g.....',
      '..........kk.....',
      '....wwwwwwkkw....',
      '...wwwwwwwkkww...',
      '..wwwwwwwwwwwww..',
      '.wwwvwwwwvwwwwww.',
      'vvvvvvvvvvvvvvvvv',
      '..ddddddddddddd..',
      '..dbbbbbbbbbbbd..',
      '..dbYyboobbYybd..',
      '..dbyYbddbbyYbd..',
      '..dbbbbdnbbbbbd..',
      '..daaaaddaaaaad..',
      '.vssssssssssssss.',
    ],{...ramp('dabow','2e1a0e 5a3a20 76502c 3c2412 f4fafd'),v:'#a9c6dc',s:'#dfecf4',
      y:'#ffc94a',Y:'#fff1a0',k:'#5b4a48',n:'#f0b53c',g:'#8d9db0'});
    for(const [x,y] of [[20,26],[21,26],[27,26],[28,26],[20,27],[28,27],[24,26],[24,28],[23,29]])c.set(x,y,'#f6d79a');
    for(const [x,y] of [[26,11],[27,10],[27,9],[28,8],[28,7]])c.set(x,y,'#7f93a8');
    c.frame(oak);
  },
  // A lone ship sails into the sunset.
  ship(c){
    c.paint(list('4b2f63 7a4070 b05470 dc7760 f3a35c fbcb78 fde3a0'),2,1.3,(x,y)=>y>19?null:y/18);
    for(const [x,y,w] of [[3,4,8],[5,5,9],[19,7,9],[21,8,6],[2,10,5],[24,12,6]])
      for(let i=0;i<w;i++)if(hash(x+i,y,4)>.12)c.set(x+i,y,y<8?'#8f4a72':'#e08a66');
    for(let y=-4;y<=4;y++)for(let x=-4;x<=4;x++)if(x*x+y*y<=17&&15+y<20)c.set(23+x,16+y,x*x+y*y<=8?'#fffbe0':'#ffeeb0');
    c.paint(list('d4745e a55468 6f4272 45346a 2a2752 1b1c3e'),12,1.4,(x,y)=>y<20?null:(y-20)/10);
    for(let y=20;y<31;y++){
      const half=Math.max(1,3.4-(y-20)*.18);
      for(let x=-4;x<=4;x++)if(Math.abs(x)<=half&&hash(x+9,y,14)>.36)c.set(23+x,y,y<24?'#ffdf92':'#f0a064');
    }
    c.stamp(4,5,[
      '........rrr.......',
      '........m.........',
      '.....wwwmw........',
      '....wwwwmww.......',
      '....Wwwwmwwm......',
      '....WWwwmWwmww....',
      '........m..mwww...',
      '...wwwwwmwwmwww...',
      '..wwwwwwmwwwWww...',
      '..WwwwwwmwwwmWW...',
      '..WWwwwwmWwwm...b.',
      '...WWWWwm...m.bb..',
      'h.......m...mb....',
      'hh......m...m..hh.',
      'hHhhhhhhhhhhhhhhh.',
      '.HyHyHyHyHyHyHHh..',
      '.dHHHHHHHHHHHHh...',
      '..dddddddddddd....',
    ],{r:'#c0302a',m:'#3a2114',w:'#fbeccb',W:'#d5a98c',b:'#4a2c1a',h:'#8a5430',H:'#5f3720',d:'#371d14',y:'#f2b94e'});
    for(const [x,y] of [[4,23],[7,23],[12,23],[18,23],[6,24],[14,24]])c.set(x,y,'#e79a72');
    c.frame(warm);
  },
  // Snowy mountains over a still lake with a red canoe.
  lake(c){
    c.paint(list('4f8fc4 74afd8 9cc9e4 c8e1ea e8efe6'),3,1.1,(x,y)=>y/8);
    const top=x=>9-6.6*Math.max(0,1-Math.abs(x-9)/8)-5*Math.max(0,1-Math.abs(x-21)/7)-2*Math.max(0,1-Math.abs(x-29)/6);
    const hill=(x,depth,flip)=>{
      const west=x<9||(x>15&&x<21)||x>26;
      return depth<2.4?(west?1:.75):(west?.45:.15)-(flip?.1:0);
    };
    const rock=list('3c5270 52708e 7090a8 a8c4d2 eef6f8');
    c.paint(rock,13,.9,(x,y)=>y<top(x)||y>8?null:hill(x,y-top(x)));
    c.paint(list('28506e 3a6c8a 558ba4 7caabb a9cbd2'),14,1.1,(x,y)=>{
      if(y<9)return null;
      const mirror=17-y;
      return mirror>=top(x)?hill(x,mirror-top(x),true)*.75:.62-(y-9)*.05;
    });
    for(let x=1;x<31;x++)if(hash(x,0,15)>.3)c.set(x,9,'#cfe2e0');
    for(const [x,foot,height] of [[2,13,8],[5,14,5],[29,13,7],[26,14,4]])c.spruce(x,foot,height,list('16301f 24482c 35613a'));
    c.stamp(14,11,['..y....','r.o..rr','.rrrrr.','..dddd.'],{y:'#f1c08c',o:'#e8b23a',r:'#c4362a',d:'#23455e'});
    c.frame(oak);
  },
  // A stag in front of a full moon.
  forest(c){
    c.paint(list('141f46 1c2b5a 283d70 3a5a88 5479a0'),4,1,(x,y)=>y/12);
    for(let y=-8;y<=8;y++)for(let x=-8;x<=8;x++){
      const r=Math.hypot(x+.5,y+.5);
      if(r<7.6&&hash(x+20,y+20,16)>.12+r*.06)c.set(16+x,7+y,'#5478a0');
      if(r<5.4)c.set(16+x,7+y,r>4.3?'#e8dcae':'#fbf3d0');
    }
    for(const [x,y] of [[13,4],[14,4],[18,3],[12,7]])c.set(x,y,'#dccd96');
    for(const [x,y] of [[2,3],[5,5],[25,2],[29,5],[23,6],[8,2]])c.set(x,y,'#b9c8dc');
    for(const [x,height] of [[7,5],[10,4],[23,4],[26,6]])c.spruce(x,12,height,list('24406a 2b4a76 34568a'));
    c.paint(list('4a6c94 6f93b6 9ab8d0 c4d8e6'),18,1.1,(x,y)=>y<12-(Math.abs(x-16)<6?1:0)?null:.95-(y-12)/6);
    for(const [x,foot,height] of [[3,14,11],[28,14,12]])c.spruce(x,foot,height,list('0c1630 122040 1a2c54'),'#8fabc8');
    c.stamp(12,2,[
      'a.a..a.a',
      'aa.aa.aa',
      '.aa..aa.',
      '...aa...',
      '..aaaa..',
      '...aa...',
      '...aaaaa',
      '...aaaaa',
      '...aaaaa',
      '...a...a',
      '...a...a',
    ],{a:'#101b38'});
    c.frame(dark);
  },
  // A bullfinch on a rowan twig between birches.
  birches(c){
    c.paint(list('9cb8cc b6cddb d0dfe5 e8e8e0 f3dfcb f0cdb4'),5,1.2,(x,y)=>y/26);
    c.paint(list('8ea6b8 a3b9c6 bccdd4'),15,1.6,(x,y)=>y<21+2*Math.sin(x*.8)||y>26?null:.5);
    c.paint(list('a6c0d4 c6d9e4 e2edf2 f8fbfb'),25,1.1,(x,y)=>y<25+Math.sin(x*.5)?null:.95-(y-25)/9);
    const marks={1:[3,4,9,14,19,20,25],12:[2,7,8,13,18,23]};
    for(const [x,w,foot] of [[1,2,28],[12,3,29]])for(let y=1;y<foot;y++)for(let i=0;i<w;i++){
      const mark=marks[x].includes(y)&&i<w-(y%2);
      c.set(x+i,y,mark?(y%3?'#3a3638':'#6a6460'):i===w-1?'#bdb8ae':'#f4f0e6');
    }
    c.stamp(2,8,[
      '...kkkk....',
      '..kkkkkk...',
      '.KkekkkGg..',
      '..rrrrgGg..',
      '..rrrrrGGg.',
      '..rrrrrGGk.',
      '..RrrrRGkk.',
      '...RRRwkwk.',
      '....wwwk.kk',
      '.....t.t..k',
      'bbbbbbbbbbb',
      '..b...b....',
      '.oo..ooo...',
      '.oO..oOo...',
      '......O....',
    ],{b:'#5a4030',t:'#5a4030',k:'#201e28',K:'#4a4850',e:'#f4f0e6',g:'#8c9aa8',G:'#6a7888',r:'#dc4a34',R:'#ac2e26',w:'#f8f6f0',o:'#d8382c',O:'#a02420'});
    c.frame(oak);
  },
  // A fox looks up from the snow.
  fox(c){
    c.paint(list('274a52 32606a 427880 558d90'),6,1.4,(x,y)=>y/12);
    c.paint(list('b8d0dc d8e6ec f4f8f8'),16,1,(x,y)=>y<13?null:.8);
    c.stamp(2,2,[
      '.o........o.',
      '.oo......oo.',
      '.oDo....oDo.',
      '.oDooooooDo.',
      '.oooOooOooo.',
      'ooooOooOoooo',
      'ookKooooKkoo',
      'oowKooooKwoo',
      '.wwwoOOowww.',
      '..wwwwwwww..',
      '...wwkkww...',
      '....wwww....',
    ],{o:'#e2802c',O:'#c0621e',D:'#3c2420',w:'#f7efe2',k:'#1b1618',K:'#1b1618'});
    for(const [x,y] of [[2,6],[13,2],[8,2],[14,8],[7,3]])c.set(x,y,'#dce9ee');
    c.frame(warm);
  },
  // A cake and a mug on a kitchen table.
  cake(c){
    c.paint(list('38211c 4a2d24 5e3b2c 744c34'),7,1.4,(x,y)=>(x+y)/26);
    c.paint(list('6a4426 84582f 9c6c3c b4824c'),17,1.2,(x,y)=>y<11?null:.9-(y-11)/7);
    c.stamp(1,2,[
      '..s...........',
      '...s..........',
      '..s...........',
      '.s............',
      '.....wrwwwrww.',
      'rrr..wwwrwwww.',
      'wwwr.wWwWwwWw.',
      'rrrr.bWbbWbbW.',
      'RRr..bbbbbbbb.',
      '.....BrBBrBBr.',
      '.....BBBBBBBB.',
    ],{s:'#a08c80',r:'#cc3a30',R:'#962622',w:'#fbf4e8',W:'#dccfc0',b:'#c07a3c',B:'#96562a'});
    c.frame(oak);
  },
  // Two mushrooms on a mossy hill.
  mushrooms(c){
    c.paint(list('d9b870 e6cb88 f0dca4 f5e8c0'),8,1.4,(x,y)=>1-y/14);
    c.paint(list('2f4a24 416230 567c3a 74984a'),18,1.3,(x,y)=>y<11+Math.abs(x-7)*.16?null:.95-(y-11)/6);
    c.stamp(2,3,[
      '...rrrr.....',
      '..rwrrrr....',
      '.rrrrrwrr...',
      '.rwrrrrrr...',
      '.RRRrrRRR...',
      '....ss..bb..',
      '....sS.bbbB.',
      '....sSbbbbBB',
      '....sS..sS..',
      '...ssS..sS..',
    ],{r:'#d0342a',R:'#9a2220',w:'#f6ece0',s:'#efe2c6',S:'#c4b08c',b:'#a5744a',B:'#7c5232'});
    c.frame(warm);
  },
};

export const paintings=[
  {id:'cabin',cols:3,rows:2},{id:'ship',cols:2,rows:2},{id:'lake',cols:2,rows:1},{id:'forest',cols:2,rows:1},
  {id:'birches',cols:1,rows:2},{id:'fox',cols:1,rows:1},{id:'cake',cols:1,rows:1},{id:'mushrooms',cols:1,rows:1},
];
const back=tile(ramp('0123','4a3522 5c442c 6d5236 7e6142'),[
  '0000000000000000','0333333333333330','0322222222222230','0321111221111230','0321222222221230','0321221111221230',
  '0321212222121230','0322212222122230','0322212222122230','0321212222121230','0321221111221230','0321222222221230',
  '0321111221111230','0322222222222230','0333333333333330','0000000000000000',
]);

export function drawPainting({id,cols,rows}){
  const canvas=new Canvas(cols,rows);
  scenes[id](canvas);
  if(canvas.pixels.includes(null))throw Error('Bare canvas in '+id);
  return canvas;
}

/** `left` is the column of the cell that holds the block. */
export function paintingModels(emit,skin){
  skin('painting_back',back);
  for(const painting of paintings){
    const {id,cols,rows}=painting,canvas=drawPainting(painting),elements=[];
    for(let row=0;row<rows;row++)for(let col=0;col<cols;col++){
      const name='painting_'+id+(cols*rows>1?'_'+'abcdef'[row*cols+col]:'');
      skin(name,Array.from({length:256},(_,i)=>canvas.pixels[(row*16+(i>>4))*canvas.w+col*16+i%16]));
      // The edges repeat the outer pixels of the picture, which are the frame.
      elements.push(cube(16*(col-(cols===3?1:0)),16*(rows-1-row),0,16,16,1,name,{
        north:'painting_back',
        west:col?null:[name,0,0],east:col<cols-1?null:[name,15,0],
        up:row?null:[name,0,0],down:row<rows-1?null:[name,0,15],
      }));
    }
    emit('painting_'+id,blockModel(elements));
  }
}
