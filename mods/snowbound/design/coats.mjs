// One pixel per model unit. Each 16px tile uses the same slot on every coat.
import {readFileSync,writeFileSync} from 'node:fs';
import {decodePng,encodePng} from '../../furnitureanddecor/design/lib/png.mjs';

const tack = decodePng(readFileSync(new URL('tack.png',import.meta.url)));
const gear = i => (x,y) => tack.at(i%5*16+x, Math.floor(i/5)*16+y)?.slice(1);
function atlas(name, columns, rows, tiles) {
  const width=columns*16, bytes=Buffer.alloc(width*rows*16*4);
  tiles.forEach((tile,i)=>{
    for(let y=0;y<16;y++) for(let x=0;x<16;x++){
      const colour=tile(x,y);
      if(colour) bytes.write(colour+'ff',4*((Math.floor(i/columns)*16+y)*width+i%columns*16+x),'hex');
    }
  });
  writeFileSync(new URL('../mod/assets/snowbound/textures/entity/'+name+'.png',import.meta.url),
    encodePng(width,rows*16,bytes));
}
const shades = (dark,mid,light) => (x,y) => {
  const n=(x*71+y*127+13*x*y+Math.floor(x/3)*53)%43;
  return n<3 ? dark : n>37 ? light : mid;
};
const cream=shades('d8caba','ebdfce','f8efe2'), ink=shades('16151c','25232a','33303a');
const eye='16161e', glint='b0e6f4', chalk='fff7e6', inner='ba8078';
function pixels(palette, ...rows) {
  const w=rows[0].length;
  if(rows.some(row=>row.length!==w || [...row].some(k=>!palette[k])))throw Error(rows.join('/'));
  return (x,y)=>palette[rows[y%rows.length][x%w]];
}
const dogs={
  husky:            ['21232d','303343','444757','696c78'],
  husky_grey:       ['3f4351','5c6371','76808b','989fa1'],
  husky_red:        ['683628','934e32','b36a3c','cf9162'],
  husky_white:      ['93979d','c4c7c7','d6d9d5','e5e6db'],
  husky_cream:      ['9e7555','c09b74','d5b68f','e2c99e'],
  husky_chocolate:  ['432a27','603e32','7c5240','a47355'],
  husky_silver:     ['565f73','788599','9aa9b9','c5cdd1'],
};
for(const [name,[d,m,l,h]] of Object.entries(dogs)){
  const fur=shades(d,m,l), white=shades('dad9d5','eeeae4','fffaf1');
  const p={d,m,l,h,w:'f7f3ea',s:'dedbd7',i:inner,k:eye,b:glint};
  const mask=pixels(p,'mmlmmlmm','mldmmdlm','dswddwsd','bkshhskb','swwsswws','wwwwwwww','swwwwwws');
  const cheeks=pixels(p,'mmmmmlm','mlmmmmd','mmlmmdh','lmmlmhs','mlhhssw','hsswwww','swwwwws');
  const flank=pixels(p,'mmlmmmmlmmmmml','mdmmmmmmmmmlmm','mmmmlmmmdmmmmm','lmmmmlmmlmmmlh',
    'hllmmllhlmlhhs','shhhllshhhswww','wwsshswwswwwww','wwwwwwwwwwwwss');
  // Only the inside of the open jaw shows the tongue.
  const mouth=pixels({k:'29212a',t:'974e55',s:'753a45'},'kkkk','kssk','kttk','kkkk');
  atlas(name,4,4,[fur,white,gear(0),mask,ink,mouth,
    pixels(p,'ddd','did','mim'),gear(1),gear(2),gear(3),gear(4),cheeks,flank,
    pixels(p,'mlhl','lhll','hssw','ssww','wwww'),shades('84817f','b3aeab','d5d1cc')]);
}
const deer={
  reindeer:       ['493127','6e4935','8b6042','ab7952','c8a07a'],
  reindeer_umber: ['342723','503a30','684a38','855c45','ae8864'],
  reindeer_frost: ['69594d','897966','a9967d','c5b69d','dfcfb8'],
};
for(const [name,[d,m,l,h,a]] of Object.entries(deer)){
  const p={d,m,l,h,a,k:eye,w:chalk,s:'ded0ba',i:'956353',g:'95715a'};
  const fur=shades(m,l,h);
  const brow=pixels(p,'mllhllm','lllhlll','ahlllha','kdlmldk','hlmmmlh','aahmhaa','sssssss');
  const cheek=pixels(p,'mlllmllh','lllhllaa','llmlaswh','hllldkkd','llmldgkk','ahllmmla','ssahhaas');
  const side=pixels(p,'mmlmmmlmmmmlmmmm','lmmlmmlmmmmmmlmm','lmllmllmlmmlmlll','allhlllllhllllla',
    'shllllllllmlhlha','sahlhllhllllllaa','sahllllllllhllas','ahhlllllhllllhas','hllhlhlllhhlhaas','llhaahaahaaahhss','lhasssssssaaaass');
  const sock=pixels(p,'llhl','hlmm','lmml','hmmd','dmdd','dadd','asaa','ssss');
  // Side UVs run from nape to throat, then down toward the shoulder.
  const nape={...p,t:({reindeer:'916b50',reindeer_umber:'6e5140',reindeer_frost:'b29f85'})[name]};
  const neck=pixels(nape,'mlllttha','lmllttha','lltttlha','llttttha','ltttltas','llttthas',
    'lttthhas','lltlthas','mllthhas','mllltlha','mlltltha','mlllhhha');
  const ruff=pixels(p,'haassss','haassws','aaswsww','asswwww','hasswsw','aasswww','haswsww','aaswsws','aasswww','haassww');
  atlas(name,6,5,[fur,cream,shades('251d1c','342a28','453732'),ink,()=>chalk,
    ...Array.from({length:14},(_,i)=>gear(i+5)),shades('86603d','ac8057','c59a6a'),
    cheek,brow,side,ruff,sock,pixels(p,'mmmm','hiia','liia'),shades('ba9569','dfc398','f1d8ae'),
    shades(d,m,l),shades('ad987d','ccaf8d','dec7ad'),neck]);
}
atlas('reindeer_glow',1,1,[gear(19)]);
