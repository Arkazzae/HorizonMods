import {artPalette} from './food/vanilla-art.mjs';
import {tiles} from './blocks.mjs';

export const craftIcons={};
function draw(id,art,swap={}){
  const pixels=Array(256).fill(null),rows=art.split('/');
  const w=Math.max(...rows.map(r=>r.length)),x=(16-w)>>1,y=(16-rows.length)>>1;
  if(x<0||y<0)throw Error(id);
  rows.forEach((row,j)=>[...row].forEach((key,i)=>{
    if((swap[key]??key)==='.')return;
    const c=artPalette[swap[key]??key];
    if(!c)throw Error(id+' '+key);
    pixels[(y+j)*16+x+i]=c;
  }));
  craftIcons[id]=pixels;
}
draw('table','bbbbbbbbbbbbbb/bfffffffffffeb/beeeeeeeeedded/bbbbbbbbbbbbbb/.bddeeedddddb/.bcbbbbbbbbcb/.bcbb....bbcb/.bcbb....bbcb/.bcb......bcb/.bcb......bcb/.bcb......bcb/.bbb......bbb');
draw('crafting_table','bbbbbbbbbbbb/bfddeffeddebb/beccbdebdccdb/bbbbbbbbbbbbb/bdeeeeeeedccb/bcbddbbddbbcb/bcbffbbffbbcb/bcbdfbbfdbbcb/bcbddbbddbbcb/bcbbbbbbbbccb/bceeeeeeeedcb/bbbbbbbbbbbbb');
draw('oven','..bbbbbbbb../.bddeeedddcb/bccbcccbcccb/bddddddddddb/bccckkkkcccb/bcckkkkkkccb/bckkkkkkkkcb/bckkOkkOkkcb/bckOyOOyOkcb/bkkYYYYYYkkb/bddddddddddb/bcccbcccbccb/bbbbbbbbbbbb');
draw('furnace','kkkkkkkkkkkk/kUiiiUUUUiUk/kuuuuuuuuuuk/kuukkkkkkuuk/kUuuuuuuuuUk/kUUiiUUUiUuk/kuukkkkkkuuk/kukkkkkkkkuk/kkkkuuuukkkk/kUUUUiiUUUuk/kuuuuuuuuuuk/kkkkkkkkkkkk');
const plate='kuuuuuuuuuuk/kUiUUUiUUiuk/kkkkkkkkkkkk/kuukkkkkkuuk/kukkkOkkkkuk/kukOaYaOkkuk/kuuOOOOOuuuk/kkkkkkkkkkkk';
draw('hotplate','kUiiiiiiiiUk/'+plate);
draw('stove','.........db/........bd/........cb/..beeffedb../kubrRsRrbduk/.bfeeeeeedb/.bdddccddcb/..bbbbbbbb../'+plate);
const cover=['.kkkkkkkkkkk','kecdddddddek','kdcffffffffk','kdcffffblLfk','kfcfffrrgrfk','kecffrSsRRrk','kdcffrsRRRrk','kdcfffRRRrfk','kfcffffrrffk','kecdddddddek','kbkkkkkkkkkk','kwWWWWWWwRwk','kfffffffeRek','.kkkkkkkkRkk'];
draw('food_journal',cover.join('/'));
draw('book',cover.map(row=>row.replace(/[blLrgsSR]/g,'f')).join('/'));
draw('wooden_plate','..bbbbbbbbbb/.beffffffffeb/bfecccccccceeb/bebddddddddbdb/.bcffffffffcb/..bbbbbbbbbb');
draw('bowl','..bbbbbbbb/.beccccccdb/bfbbbbbbbceb/beeeeeeedddb/.bddddddccb/..bcccccbb/...bbbbbb');
draw('wheat','...........n/.........nyY/.......ynyYn/.......YyYyy/.....ynyyynn/....nYyyYyy/....nyyynnn/..LnYyyYyy/...Lyyynn/...ngyy...l/..gGyn.llG/.gglGlGG/..glg/.lg/g');
draw('egg','...NNNN/..NwWWfN/.NWwwwwfN/.NWWwwwfN/NwWwwwwffN/NwwwwwwffN/NwwwwwfffN/NwwwwfffeN/.NfffffeN/..NeeeeN/...NNNN');
draw('sugar','.........I/....I..U/..U..iIi/...uiWWIi/..uiWWWIIiu/.uiWIWiiWIiu/uiIIIiIIIIiiu/.uiiiiiiUUuu/..uuuuuuuu');
draw('cocoa_beans','.....bbb/.bb.bddcb/bdcbefecb/bfdbeecbb/bedbcccbb/bccbkbddcb/.bbkbfdecb/...beddcb/...bcccb/....bbb');
draw('poppy','..rr..rr/.rSsrRsRr/rSssRRRRRr/rRsRRRRrrr/.rRRRrrr/..rrrrr/....G/....G..ll/.ll.G.lG/..lGglG/...ggG/....g/....g');
const bottle='...bbbb/...beeb/..iIIIIi/...uiiu/...i..i/..iI..ii/.iI....Ui/iIWBBBBBBu/iIAABBBBBu/iABBBBBBuu/iBBBBBBUuu/.uUUUUUUu/..uuuuuu';
draw('glass_bottle',bottle,{B:'.',A:'.'});
draw('water_bottle',bottle);
draw('fire_resistance',bottle,{B:'O',A:'Y',U:'o'});
draw('bucket','uuuuuuuuuuuu/uiUUuuuuUUiu/uIiiiiiiiiiu/uIiuuuuuuUuu/.uiiiiiiUUu/.uIiiiiUUuu/.uIiiiiUUuu/.uIiiiiUUuu/..uiiiUUuu/..uUUUUuuu/...uuuuuu');
draw('glass','iiiiiiiiiiii/i.I......iIi/iI......iI.i/i......iI..i/i.....iI...i/i....iI....i/i...iI.....i/i..iI......i/i.iI.......i/iiI......I.i/iI......I..i/iiiiiiiiiiii');
const ingot='.....uuuuuuu/....uIIiiiiiu/..uuIiiiiiIIu/.uWIIiiIIIiUu/uWIIIIIIiUUuu/uiiiiiiiUuuu/uUUUUUUuuu/.uuuuuuu';
const ore='....uuuuu/...uiWWUiu/..uiiUiiUu/.uuUiiUuuuu/uiiuUUuiIIiu/uWIiuuiIiiUu/uiiUuuiiUUu/.uuu.uuuuu';
const gold={u:'b',I:'Y',i:'y',U:'O',W:'z'},copper={u:'b',I:'f',i:'d',U:'c',W:'w'};
for(const [kind,colors] of Object.entries({gold,copper,iron:{}})){
  draw(kind+'_ingot',ingot,colors);
  draw('raw_'+kind,ore,colors);
}
draw('gold_nugget','..bbb/.bYYyb/bYzYyob/bYYyyob/.byyob/..bbb');
draw('brick',ingot,{u:'b',i:'d',I:'e',U:'c',W:'f'});
draw('coal','....kkkkk/..kkuuukk/.kuUuukuuk/.kuuukkuukk/kuukkuukkkk/kkkuukkkkkk/.kkkkkuukk/..kkkkkkk');
draw('clay_ball','...uuuuu/..uiiIIiu/.uiIiiiiiUu/uiiiiiiiUUu/uiiiiiUUUUu/.uUUUUUUUu/..uuuuuuu');
const mushroom='...bbbbb/..bSdRRRb/.bRdsRRSRb/brRsRRRRsrb/bRRrrRRrrRb/bbbbbwbbbbb/....bwfb/....bwfb/....bffb/....bbbb';
draw('red_mushroom',mushroom.replaceAll('S','W'));
draw('brown_mushroom',mushroom,{S:'e',R:'d',s:'e',r:'c'});
draw('kelp','..gG...gl/..Gl..glg/...G.gG/...lGg...G/..gGg...gl/.gGl..ggG/.GlGgGGl/..ggGg/g..gG/...Gg/.gGgg/..gg');
draw('pumpkin','....ggl/.....g/bboooooooobb/bYaOayOayOob/baOOayOayOob/baOOaaOaaOob/baOOaaOaaOob/baOOaaOaaOob/baOOaaOaaOob/boOOooOooOob/bbbbbbbbbbbb');
draw('sugar_cane','.....gL/..Gl.gL/..Gl.gl.gL/..gg.Gg.gL/..Gl.gL.gg/..Gl.gL.Gl/..Gl.gl.Gl/..gg.Gg.gl/..Gl.gL.gg/..Gl.gL.gL/..Gl.gl.gL/..gg.gg.gg');
draw('cobblestone','kkkkkkkkkkkk/kUUUkUiUUukk/kuuukuuuuukk/kkkkkkkkkkkk/kiUUkUukUUuk/kuUukuukuuuk/kkkkkkkkkkkk/kUUiUUkUiUUk/kuuuUukuuUuk/kkkkkkkkkkkk');
for(const [id,tile,y] of [['bricks','brick',2],['spruce_planks','spruce',2],['spruce_slab','spruce',5],['spruce_log','bark',2],['sand','sand',2]]){
  craftIcons[id]=tiles[tile].map((c,i)=>i%16<2||i%16>=14||i<16*y||i>=16*(16-y)?null:c);
}
draw('giant_sunflower','....YYY../..yYyyyYy/.YybcccbYy/.YbcddccbY/YYbccdccbYY/.YybcccbYy/..yYyyyYy/....yYy/.....G/..lL.G/..gGlG.ll/....gGGg/.....G/.....g');
draw('barrel_cactus','.....RR/....sYRs/..gGlggGgg/.gLlgLggGlg/gGlGglGgGlGg/gGlGglGgGlGg/gwlgwlGgwlGg/gGlGglGgGlGg/gGlGglGgGlGg/.glGglGgGlg/..gggggggg');
draw('mint','......gGGll/.....gGLLlg/.....GLLlGg/.g...GlgGg/.GLlgGggg/.gLllgg/..gGllg/....gGg/.....g/.....g');
