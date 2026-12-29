// The wreath and the Advent ring: flat drawings of fir, like vines and ladders in the game.
import {overlay,ring as circle,shadow} from './greenery.mjs';
import {block,cross,drawing,flat,mat,plain,publish,sheet} from './paint.mjs';
import {candle} from './candle.mjs';

/** Three layers of sprigs, from the wall to the front. `scale` fits the ring to its canvas. */
function layers(size,scale){
  const top=circle(size,scale,[9,0,1],[['long',9,5.9,2,1]],5);
  const middle=shadow(circle(size,scale,[4.6,6.6,0],[['long',12,6.6,1,0],['short',9,4.6,5,0]],2),top);
  return [shadow(circle(size,scale,[4,7.4,0],[['long',16,7.4,1,-1],['short',10,3.9,4,-1]],1),middle),middle,top];
}
const red=drawing('r','43.','332','.21'),gold=drawing('b','32.','221','.10'),berries=drawing('r','4.','34','.3'),cone=drawing('j','.43.','3241','2312','1210','.10.');
const bow=drawing('r','.333....333.','334432234433','322143341223','.3221331223.','..32233223..','..321..123..','.332....233.','.21......12.');
const small={
  red:drawing('r','43','21'),gold:drawing('b','32','10'),
  bow:drawing('r','.33..33.','32433423','31244213','.32..23.','.21..12.','32....23'),
};

// The ring lies flat. Its sprigs stand up like small flowers.
const ring=drawing('f',
  '.....3.4.3......','...3.32323.33...','..23321232321.3.','.33212.12.21233.','..312......2132.','.321........1233',
  '4323........213.','.321.........123','332..........324','.312........123.','.3213.......2123','..3213.....3213.',
  '.33.2123.321233.','...33212321233..','....33.3323.3...','......3..4......');
const shade=()=>ring().map(row=>row.map(p=>p&&'f'+Math.max(0,p[1]-2)));
const sprig=drawing('f','..3..3..','3.24.2.3','.32323T.','.T21232.','..1212..','...01...');
const twig=drawing('f','...4..','.3.3.3','.2322.','3.1213','.2012.');

export function adventModels(emit,skin){
  // The wreath is a little wider than its block, and every layer is cut to fit the textures.
  const hang=(picture,x,y,z)=>[0,16].flatMap(j=>[0,16].flatMap(i=>{
    const part=picture.slice(j,j+16).map(row=>row.slice(i,i+16));
    return part[0]?.length&&part.flat().some(Boolean)?[sheet(x+i,y-j-part.length,z,()=>part)]:[];
  }));
  const [back,middle,top]=layers(20,1),blank=back.map(row=>row.map(()=>null));
  const wreath=[
    ...hang(back,-2,18,.3),...hang(middle,-2,18,1.4),...hang(top,-2,18,2.5),
    ...hang(overlay(blank,[red(),3,4],[gold(),13,3],[cone(),1,10],[cone(),15,9],[berries(),8,2],[berries(),16,6]),-2,18,3.1),
  ];
  const tapers=lit=>[[5,5,8],[11,5,6],[5,11,4],[11,11,5]].flatMap(([x,z,height])=>candle(x,3,z,height,'red_candle',lit));
  const holder=[
    mat(0,.3,0,shade),mat(0,1.3,0,ring),
    ...[[5,5],[11,5],[5,11],[11,11]].flatMap(([x,z])=>[
      block(x-1,0,z-1,2,2,2,flat('b0'),{up:null}),block(x-2,2,z-2,4,1,4,(side,w,h)=>side==='up'?drawing('b','3222','2112','2112','2221')():flat('b1')(side,w,h),{down:flat('b0')}),
    ]),
    ...[[2.5,8],[13.5,8],[8,13.5],[8,2.5]].flatMap(([x,z])=>cross(x,0,z,sprig)),
    ...[[3,3],[13,3],[3,13],[13,13]].flatMap(([x,z])=>cross(x,0,z,twig)),
  ];
  publish('fir',{
    simple_wreath:[...wreath,...hang(bow(),2,6,3.7)],simple_wreath_plain:wreath,
    advent_candles:[...holder,...tapers(true)],advent_candles_unlit:[...holder,...tapers(false)],
  },emit,skin);
}

/** The wreath with its bow as one picture for the inventory. */
export function wreathSprite(){
  const [back,middle,top]=layers(16,.8);
  const picture=overlay(back,[middle],[top],[small.red(),2,3],[small.gold(),11,2],[small.red(),12,7],[small.gold(),1,8],[small.bow(),4,10]);
  return picture.flat().map(p=>plain(p??null));
}
