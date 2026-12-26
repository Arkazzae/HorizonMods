// Box coordinates in sixteenths of a block, hanging from [0, 0, 0].
const box = (from, to, texture, more = {}) => ({ from, to, texture, ...more });
const GLASS = 'strung_bulb_a', lit = { tint: true, glow: 1 };
/** Bulbs down a cord, a little to one side and the other. */
const drop = (long, count) => [box([-.25, -long, -.25], [.25, 0, .25], 'strung_cable'), ...Array.from({ length: count }, (_, i) => { const y = Math.round(-(i + .8) * long / count), x = i % 2 ? 0 : -1; return box([x, y, -.5], [x + 1, y + 1, .5], GLASS, lit); })];
/** A star of 9×9 pixels, seen from both sides. */
const STAR = ['....#....', '....#....', '...###...', '#########', '.#######.', '..#####..', '..#####..', '.###.###.', '.#.....#.'];
const star = STAR.flatMap((row, y) => [...row.matchAll(/#+/g)].map(m => box([m.index - 4.5, -3 - y, -1], [m.index + m[0].length - 4.5, -2 - y, 1], 'strung_satin', { tint: true, glow: .45 })));

/** Whole pixels as in the game: a box is as wide as its texture. */
export const SHAPES = {
  hook: [box([-1, -1, -1], [1, 1, 1], 'strung_socket')],
  bulb: [box([-1, -1, -1], [1, .5, 1], 'strung_socket'), box([-1.5, -4, -1.5], [1.5, -1, 1.5], GLASS, lit), box([-.5, -5, -.5], [.5, -4, .5], GLASS, lit)],
  globe: [box([-1, -1, -1], [1, .5, 1], 'strung_socket'), box([-2, -5, -2], [2, -1, 2], 'strung_globe', { tint: true, glow: .8 })],
  drop_short: drop(5, 2), drop: drop(9, 3), drop_long: drop(13, 4),
  star: [box([-.25, -2, -.25], [.25, 0, .25], 'strung_cable'), ...star],
};

export function strandDesigns(shapes){
  const warm = 0xffc670, snow = 0xfff7e4;
  const metal = 'strung_iron', glass = 'strung_globe', cloth = 'strung_satin', paper = 'strung_paper';
  function part(x,y,z,w,h,d,texture,colour,glow=0) {
    return {from:[x,y,z],to:[x+w,y+h,z+d],texture,colour,glow};
  }
  const loop = part(-.5,-2,-.5,1,2,1,metal);
  shapes.lantern = [
    loop, part(-1.5,-3,-1.5,3,1,3,metal), part(-2.5,-4,-2.5,5,1,5,metal),
    part(-2.5,-9,-2.5,5,1,5,metal),
    // Fit the glass between the four corner posts. A full cube would
    // put amber and iron on the same faces and flicker as the camera moves.
    ...[-2,1].flatMap(x=>[-2,1].map(z=>part(x,-8,z,1,4,1,metal))),
    ...[-2,1].map(x=>part(x,-8,-1,1,4,2,glass,0xffb443,1)),
    ...[-8,-5].map(y=>part(-1,y,-2,2,1,4,glass,0xffb443,1)),
    part(-1,-7,-2,2,2,4,glass,0xffef99,1)
  ];
  shapes.house = [
    loop,part(-3.5,-10,-2,7,5,4,paper,0xaa572e),
    part(-2.5,-5,-2,5,1,4,paper,0x854326), part(-1.5,-4,-2,3,1,4,paper,0x854326),
    ...[0,1,2].map(n=>part(-4.5+n*1.5,-5+n,-2.5,9-3*n,1,5,paper,snow)),
    part(-.5,-10,-2.1,1,3,4.2,paper,0x542c26),
    ...[-2.5,1.5].map(x=>part(x,-8,-2.1,1,2,4.2,glass,0xffdd71,1)),
    part(-.5,-6,-2.1,1,1,4.2,glass,0xffdd71,1)
  ];
  shapes.sock = [
    loop,part(-2.5,-4,-1.5,5,2,3,paper,snow), part(-2,-10,-1,4,6,2,cloth,0xe3342d),
    part(2,-10,-1,2,3,2,cloth,0xe3342d),part(4,-10,-1,2,3,2,paper,snow),
    part(-2,-10,-1.05,2,2,2.1,paper,snow)
  ];
  // Show the strands over a six-block span.
  const colours = [0xe8342a,0xffbe28,0x2ebe55,0x3484f0,0xff741c];
  const tiny = ['bulb',warm,.62];
  const ideas = [
    ['Małe latarenki','Między straganami, co półtora bloku.',4,()=>['lantern']],
    ['Zaśnieżone domki','Nad oknem. W każdym domku świecą trzy okienka.',5,()=>['house']],
    ['Skarpety z lampkami','Nad kominkiem, na zmianę z małymi żarówkami.',9,i=>i%2 ? tiny : ['sock']]
  ];
  const village = [
    ['Kolorowe żarówki','',11,i=>['bulb',colours[i%5]]],
    ['Ciepłe kule','',6,()=>['globe',warm]],
    ['Papierowe gwiazdy','',15,i=>i%4===1 ? ['star',i%8===1?0xffc83c:0xeaf4ff] : tiny],
    ['Świetlne sople','',18,i=>[['drop_short','drop','drop_short','drop_long','drop','drop_long'][i%6],i%7===1?0x9ad4ff:0xddf2ff]]
  ];
  return {ideas,village,part,metal};
}
