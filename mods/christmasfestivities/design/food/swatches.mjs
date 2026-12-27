import {artPalette} from './vanilla-art.mjs';
// Darker at the ends of the strip, with a few clusters of two lighter pixels.
const tones={
  plate:['552c1a','794526','995b30','bf8246','e6b270'],
  apple_skin:['ae1c27','c3272a','d9302b','e34231','ff6540'],
  apple_shine:['e44633','ff7849','ff9e61','ffb574','ffc48a'],
  apple_flesh:['e7b85d','f5d686','ffe9a7','fff1bb','fff9d8'],
  leaf:['456925','63802c','85a537','9eb948','bdce54'],
  loaf_gold:['98481b','b36524','ce7e2e','de933d','f4aa48'],
  fish_rose:['a35e8b','c27b99','db9ab3','ecadc0','f6bfc7'],
  fish_pink:['d798af','ecb4c6','f5d0da','ffe0e4','ffefef'],
};
export function swatch(mat){
  if(mat.startsWith('pixel_')){
    const rgb=artPalette[mat.slice(6)].slice(1).match(/../g).map(s=>parseInt(s,16));
    return Array.from({length:256},(_,i)=>{
      const d=[0,-6,3,0,6,0,0,-3][(i*7+(i>>4)*3)%8];
      return '#'+rgb.map(v=>Math.max(0,Math.min(255,v+d)).toString(16).padStart(2,'0')).join('');
    });
  }
  if(!Object.hasOwn(tones,mat))return null;
  if(mat==='plate'){
    const grain=['3333444433332233','2223333322223322','1122222122333221','1222111122222211',
      '2222222223332222','1122233322221112','1112222211122221','0011110111111001'];
    return Array.from({length:256},(_,i)=>'#'+tones.plate[grain[(i>>4)%8][i%16]]);
  }
  let seed=23;
  return Array.from({length:256},(_,i)=>{
    seed=seed*16807%2147483647;
    const row=i>>4,shade=row<2?3:row<9?2:row<14?1:0;
    const accent=seed%11;
    return '#'+tones[mat][Math.max(0,shade+(accent===0?1:accent===2?-1:0))];
  });
}
