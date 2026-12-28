// Transparent 16 px cutouts. Rows are bottom aligned so the roots stay
// on the same soil pixel as the growth stage changes.
const colors={
  a:'244d24',b:'346428',c:'45842c',d:'649f31',e:'8abd38',f:'b3d951',
  g:'216239',h:'398245',i:'58a34a',j:'84c451',k:'b2db57',
  o:'b65b0c',p:'d77b0e',q:'f6a20e',r:'ffca25',s:'ffe34a',t:'fff38a',
  u:'572816',v:'793c17',w:'99541e',x:'b47323',
};
function sprite(rows){
  const pixels=Array(256).fill(null);
  rows.forEach((row,y)=>{
    if(row.length!==16||rows.length>16)throw Error('Invalid crop row '+row);
    [...row].forEach((code,x)=>{
      if(code==='.')return;
      if(!colors[code])throw Error('Invalid color '+code);
      pixels[(16-rows.length+y)*16+x]='#'+colors[code];
    });
  });
  return pixels;
}
const sprout=[
  '........e.......',
  '....ed..d..ee...',
  '.....ed.c.de....',
  '......dcbdc.....',
  '.......bab......',
];
const young=[
  '.....j....k.....',
  '..k..ji..jj..j..',
  '...ji.ih.ih.ji..',
  '....jiihgi.ih...',
  '.ji..ihgghih.jj.',
  '...jihgghghijh..',
  '....ihggagghh...',
  '......gaagh.....',
];
const leaves=[
  '.k............j.',
  '.ji..........ji.',
  '..jig......hji..',
  'ki.ihg....gih.ik',
  '.jihhig..gihhij.',
  '..ijihihgihjih..',
  '...ih.gigh.ih...',
  '....ih.gghih....',
  '.....hggagh.....',
];
const crown=[
  '.......j........',
  '....ki.ij..k....',
  '.....jiih.ji....',
  '....j.hihih.j...',
  '.....ihghgih....',
];
const fruit=[
  '......qrrq......',
  '.....qrtqsr.....',
  '.....rqpqpr.....',
  '.....pqrqrp.....',
  '.....rqpqpr.....',
  '.....pqrppp.....',
  '......oppo......',
];
const stem=[
  '.......dc.......',
  '.......dc..ffe..',
  '.......dc.feddd.',
  '.......dcedeccc.',
  '.......cdcdcb...',
  '.......dc.......',
  '.......dc.......',
  '...eed.dc.......',
  '..feddcdc.......',
  '.edcedddc.......',
  '.ccb.bbcc.......',
  '.b.....dc.......',
  '.......dc.......',
  '.......cb.......',
  '.......cb.......',
  '.......cb.......',
];
const top=[
  '.......dc.......',
  '.......dc.......',
  '.......dc.......',
  '.......dc.......',
  '.......dc.......',
  '.......dc.......',
  '...ed..dc.......',
  '...ded.dc.......',
  '....cdddc.......',
  '.......dc.......',
];
const petals=[
  '.......ss.......',
  '....s.srrs.s....',
  '...srsrrrrsrs...',
  '...rsrqqqqrsr...',
  '..srqqwvvwqqrs..',
  '...rqwxxwwvqrs..',
  '.strqvwxvwuvqrs.',
  '.srrqvuvwvuvqrr.',
  '...rquvuvuvqrr..',
  '..srqquvvwqqrs..',
  '...rqrqqqqrqr...',
  '...qrqrrrrqrq...',
  '......qrrq......',
  '.......qq.......',
];
const bud=[
  '........e.......',
  '.....eqrree.....',
  '.....deqqec.....',
  '......cdec......',
  '.......dc.......',
  '.......dc.......',
];
function overlay(bottom,upper){
  return sprite(upper).map((pixel,i)=>pixel??bottom[i]);
}
function plane(texture,axis,angle,y=8,back=texture){
  const face=key=>({texture:'#'+key,uv:[0,0,16,16]});
  return {from:[0,0,8],to:[16,16,8],shade:false,
    rotation:{axis,angle,origin:[8,y,8]},
    faces:{south:face(texture),north:face(back)}};
}
function cross(name){
  return [-45,45].map(a=>plane(name,'y',a));
}
export const cropStages={
  pineapple:[['pineapple_sprout'],['pineapple_base'],['pineapple_green'],['pineapple_fruit']],
  sunflower_seeds:[['sunflower_sprout'],['sunflower_young'],['sunflower_stem','sunflower_bud'],['sunflower_stem','giant_sunflower']],
};
export function crops(tiles){
  const ripe=overlay(sprite(leaves),[...crown,...fruit,...Array(4).fill('................')]);
  const green={o:'a',p:'b',q:'d',r:'e',s:'f'};
  const unripe=fruit.map(row=>[...row].map(c=>green[c]??c).join(''));
  const pineapple_green=overlay(sprite(leaves),[...unripe,...Array(4).fill('................')]);
  const back=petals.map(row=>row.replace(/[uvwx]/g,c=>({u:'b',v:'c',w:'d',x:'e'})[c]));
  Object.assign(tiles,{
    pineapple_pick:sprite([...crown,...fruit]),
    pineapple_sprout:sprite(sprout),pineapple_base:sprite(young),pineapple_green,pineapple_fruit:ripe,
    sunflower_sprout:sprite(sprout),sunflower_young:sprite(stem.slice(-10)),
    sunflower_stem:sprite(stem),sunflower_bud:sprite([...bud,...top.slice(-5)]),
    sunflower_top:sprite(top),sunflower_face:sprite([...petals,'................']),
    sunflower_back:sprite([...back,'................']),
  });
  const result={pineapple_pick:cross('pineapple_pick')};
  for(const name of new Set(Object.values(cropStages).flat(2))){
    if(name!=='giant_sunflower')result[name]=cross(name);
  }
  // The head leans out from the stem. Its pivot keeps the leaves behind the seeds.
  result.giant_sunflower=[...cross('sunflower_top'),plane('sunflower_face','x',-22.5,12,'sunflower_back')];
  return result;
}
