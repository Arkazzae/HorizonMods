// Indexed sprites for the glacier. One pixel per model unit. The plants
// share blue shadows with the ice, keeping warm colours for pollen.
import {writeFileSync} from 'node:fs';
import {deflateSync, crc32} from 'node:zlib';

function chunk(name, bytes) {
  const block = Buffer.alloc(bytes.length+12);
  block.writeUInt32BE(bytes.length);
  block.write(name,4);
  bytes.copy(block,8);
  block.writeUInt32BE(crc32(block.subarray(4,-4)),block.length-4);
  return block;
}
function sprite(path, width, height, color) {
  const stride = 1 + width*4;
  const rows = Buffer.alloc(height*stride);
  for (let y=0;y<height;y++) for (let x=0;x<width;x++) {
    const rgba = color(x,y);
    if (rgba != null) rows.write(rgba.length===6 ? rgba+'ff' : rgba,stride*y+1+4*x,'hex');
  }
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width);
  header.writeUInt32BE(height,4);
  header[8]=8;
  header[9]=6;
  writeFileSync(new URL('../mod/assets/deepwild/textures/'+path+'.png',import.meta.url),
    Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),
      chunk('IHDR',header),chunk('IDAT',deflateSync(rows)),chunk('IEND',Buffer.alloc(0))]));
}
function tile(name, palette, pattern) {
  sprite('block/'+name,16,16,(x,y)=>{
    const index = typeof pattern==='function' ? pattern(x,y) : pattern[y]?.[x];
    if (index==null || index==='.') return;
    return palette[parseInt(index,16)];
  });
}
const ice = ['304668','3f5b82','557da3','6d99be','8cb4d3','a4cfe4','c8e9f4','f1ffff'];
const pollen = ['3b5681','688cb4','8fbcd2','c3c6b0','e0cb9a','ffdc98','fff3cf'];
const hash = (x,y) => ((x*37+y*61+x*y*53) ^ (x*111+y*29))>>>0;
const grain = entries => (x,y)=>entries[hash(x,y)%entries.length];
tile('stem',ice,grain([0,1,1,1,2]));
tile('cap',ice,grain([2,3,3,4,5]));
tile('seed',pollen,grain([2,3,4,5]));
// Keep the teal in the middle of the petals, fading to frost at the tips.
const petals = ['203953','28506b','326d81','408698','58a4ac','77c5c6','b1e6e9','e9fcff'];
const amber = ['614044','8f5a48','ba7844','df9845','f5b956','ffd47b','fff0b0'];
tile('echo_gold',amber,['3454','5665','4655','3442']);
tile('echo_filament',amber,['.66.','.45.','.22.','.12.','.11.']);
tile('echo_leaf',petals,[
 '..76667..','.7566657.','655454556','543454345','342343243','.3213123.','..21212..','...101...'
]);
tile('echo_root',petals,[
 '..54..........45','..344........443','.43234......4323','..32223....3222.',
 '..321112..21112.','....211111112...','.....2111112....','.....2111112....',
 '....11111111....','....21111112....','...3221111123...','..432211..1234..',
 '..3223.....234..','.4322.......234.','.34..........34.','.5............5.'
]);
tile('cryo_shell',[...ice,...pollen],[
 '23344332','34322343','43299234','539bc935','43bde933','42aeec23','32cddb24','239bb923','32299223','23233232'
]);
tile('cryo_strand',ice,[
 '...243....342...','...32......23...','....32....23....','....12....21....',
 '...32......23...','...2........2...','..43........34..','..3..........3..',
 '..2..........2..','..63........36..','...4........4...','...3........3...',
 '...54......45...','....6......6....'
]);
const fan = ['393b61','505579','726f91','9289a1','b4a5b1','d6c6c6','c8e5ee','f3ffff'];
tile('fan_top',fan,[
 '4423322121223344','3332211010112233','3233211111123323','2343321111233432',
 '3453233322332354','4532344433443235','5343455544554343','6344556666554436',
 '6534567777664456','7655667777665567','7654432222344567','7765544334455677',
 '7777655555567777','7777776666777777','7777777777777777','7777777777777777'
]);
tile('fan_edge',fan,['6665667765667676','4343433443434343','2321232232221222','1212121121121212']);
tile('fan_base',fan,grain([1,2,2,3]));
tile('mimosa_leaf',['2a3956','42587b','5b6d9d','7e85b2','9c9bcb','b9bfe2','dfdbf2','f6f7ff',...ice.slice(2,5)],[
 '...77...','..6657..','...55...','75.44.57','65433456','..4224..','65.22.56',
 '54422445','.332233.','...11...','a9.88.9a','98811889','...11...','...00...'
]);
tile('winter_leaves',ice,[
 '......77........','.....676........','.....675........','.....565.....7..',
 '.76..563....67..','.65..452...675..','.564.342...564..','..54.231..5653..',
 '..43.221..454...','...321114353..76','76.32212343..665','4653322223..443.',
 '.4333221233433..','..23321222232...','....2221112.....','.....11001......'
]);
tile('rime',ice,[
 '................','.......7....6...','.......5..54....','...65..4.53.....',
 '....432324..57..','..6..32111345...','...54321224.....','.554221212344...',
 '....43221222356.','..5432321224....','..6..43324345...','....54.32...67..',
 '...6...45.......','.......6.6......','................','................'
]);
// Smoky blue glass with short, broken glints along the grain. Leave the
// outer pixels unframed so adjoining blocks read as one vein.
const echo = ['344f85df','3d5d94d8','476ca4cf','537bb4c6','658fc5bd','83addac6','a4c9e8d1'];
const grainLines = [
  '2223333221112232',
  '2233332211123322',
  '2334322111234322',
  '3343221102345222',
  '3332211023563223',
  '2322111235632233',
  '2221112354322332',
  '2211023443223322',
  '2111233322233221',
  '1112232222332211',
  '1123322233422111',
  '1233222335421112',
  '2332223343211122',
  '3322233432111223',
  '3222233221112233',
  '2222332211122332'
];
function solidTile(name, palette, rows) {
  if (rows.length !== 16 || rows.some(row => row.length !== 16 ||
      [...row].some(index => !palette[parseInt(index,16)]))) {
    throw Error(name+' must fill every texel of its 16 × 16 face');
  }
  tile(name, palette, rows);
}
solidTile('echo_ice',echo,grainLines);

// Broad, uneven facets catch the same pale blues as the pendant crystals.
const lamp = ['617fbe','7193d2','82a7e4','94b9ef','a6ccfd','bfddff','daeeff','f1fbff'];
const facets = [
  '1122232211112221',
  '1222334211223322',
  '2223344212344322',
  '2234433233553222',
  '2335432345652223',
  '2334233456532233',
  '2322234565422343',
  '2212345654334532',
  '2134567533245322',
  '1234565433454221',
  '1246544334543221',
  '2235433246532122',
  '2334322355431223',
  '2332123443321223',
  '2221234432212232',
  '1212234322112221'
];
solidTile('ice_crystal_lamp',lamp,facets);

// Pale branching veins at the feet of the four diagonal crystal planes.
const ends = [
  '2332233421122332',
  '3543233322233453',
  '3465434333345643',
  '2346534433456532',
  '2235654444565432',
  '2334565355654332',
  '3345456666543323',
  '3444356765544433',
  '2334456666554332',
  '2234556545653432',
  '2345664544565332',
  '3346543433456432',
  '3456433432346543',
  '3465333322334543',
  '3543322322123453',
  '2332223321122332'
];
solidTile('ice_crystal_lamp_end',lamp,ends);

// A single full-bright face shared by all three shells. The hidden pose omits it.
const eyes = [
  '...110....011...',
  '.01222111122210.',
  '01caa222222aac10',
  '.02bcca22accb20.',
  '..12aa2112aa21..',
  '...0110..0110...',
  '................'
];
const iris = {0:'243f66',1:'102747',2:'05142c',a:'26d9fb',b:'8dfaff',c:'e5ffff'};
sprite('entity/icicle_lurker_eyes',16,16,(x,y)=>iris[eyes[y]?.[x]]);
const packed = ['5575ac','6589c2','789bce','89abdb','9bbce7','b2ceef','cadffb','f1faff'];
const blue = ['4365ad','5779c7','658bde','79a1ef','8bb8f9','a4caff','c3e3ff','ecfaff'];
const dark = [...echo.map(c=>c.slice(0,6)),'b6d6f4'];
const shard = [
  null, ['2212','3232','2343','1232'], null, null,
  ['1223232112223321','2233321122343222','2332211223432212'],
  ['2432','2432','3543','3533','3654','4654','5665','5754','6756'],
  ['465','565','575','676','677','776'],
  ['122332','223432','234322','343323','433234'],
  ['122232122332','233421233432','334312234322'],
  ['21232','32343','23342','23432','34323','43233','32342','23432'],
  ['1322','1432','2432','3422','2533','3542','2433','3543']
];
for (const [suffix,palette] of [['',packed],['_blue',blue],['_echo',dark]]) {
  sprite('entity/icicle_lurker'+suffix,64,48,(u,v)=>{
    const part = (v>>4)*4 + (u>>4);
    const x=u%16, y=v%16;
    if (part===11) return;
    const patch=shard[part];
    if (patch) {
      // Extend the edge into unused texels to keep the narrow spines solid at distance.
      const row=patch[Math.min(y,patch.length-1)];
      return palette[row[Math.min(x,row.length-1)]];
    }
    const tone=Number(grainLines[(y+2)%16][(x+part*5)%16]);
    return palette[tone];
  });
}
