// Wall-mounted stockings. The front follows the pixel grid of the block.
// The remaining space on the 16 x 16 sheet holds the side seams and parcel.
const patterns=[
  ['snowflake','Śnieżynka','681825 96212b c33233 e44639','215742 39855d 5baa69',[
    '1111111',
    '3x2x2x1',
    '32xxx21',
    '3xx2xx1',
    '32xxx21',
    '3x2x2x1',
    '3222221',
  ]],
  ['fir','Choinka','103634 155043 237054 389067','9b232b ce3834 f5593e',[
    '111y111',
    '322x221',
    '322x221',
    '32xxx21',
    '32xxx21',
    '3xxxxx1',
    '322y221',
  ]],
  ['diamond','Norweska','142741 223c60 345780 527da1','984323 d76d2f ee9641',[
    '1111111',
    'x2xxx2x',
    '2x232x2',
    'x23x32x',
    '2x232x2',
    'x2xxx2x',
    '3222221',
  ]],
];

export function stockings(box,emit){
  for(const [key,name,knit,wrap,motif] of patterns){
    const colours={};
    const palette=(knit+' '+wrap+' 95765e c4a986 e1d2b2 f7edcf fff7df d58c32 ffc956 311f22').split(' ');
    [...'0123abcopqxuwyt'].forEach((k,i)=>colours[k]='#'+palette[i]);
    const grid=[
      'ccycb 2222222 3221',
      'wwyww 3332222 3221',
      'aawaa 2322222 3221',
      'uuxuxuxux 221 3211',
      'xxxqxxxqx 212 3221',
      'pqqppqqqp 211 2211',
      ...motif.map((row,i)=>'t11'+row+'22'+['3221','qxxp','pqqp','2210','2210','2210','3221'][i]),
      '221qq3222222qxxp',
      '221pqq222222pqqp',
      '2110pp111111ppop',
    ].join('\n');
    const wool=[0,3], cloth=[5,0];
    const parts=[
      // A folded cuff, open in the middle.
      box(2,10,4,9,3,1,wool,wool),
      box(2,10,0,9,3,1,wool,wool),
      box(2,10,1,1,3,3,wool,wool),
      box(10,10,1,1,3,3,wool,wool),
      // A knitted loop around a small brass peg.
      box(3,13,0,1,2,1,cloth),
      box(5,13,0,1,2,1,cloth),
      box(3,15,0,3,1,1,cloth),
      box(4,14,0,1,1,1,[2,1],[2,0]),
    ];
    // Keep the embroidery continuous around each step in the heel and toe.
    function patch(x,y,w,h,top,side){
      const part=box(x,y,0,w,h,4,[x,16-y-h],cloth,[12,0],cloth);
      part.faces.north.uv=[x+w,16-y-h,x,16-y];
      part.faces.up.uv=top;
      part.faces.down.uv=[x,15,x+w,16];
      if(side)part.faces.east.uv=side;
      if(y===0)part.faces.west.uv=[12,15,16,16];
      parts.push(part);
    }
    patch(3,1,7,9,[0,6,1,7]);
    patch(10,1,1,5,[5,0,6,3]);
    patch(11,1,3,4,[11,12,14,13],[12,12,16,15]);
    patch(14,1,1,3,[12,12,16,13],[12,12,16,15]);
    patch(4,0,10,1,[4,15,14,16],[12,15,16,16]);
    const parcel=box(4,10,1,5,6,3,[0,0]);
    parcel.faces.south.uv=parcel.faces.north.uv=[0,0,5,3];
    parcel.faces.east.uv=parcel.faces.west.uv=[0,0,2,3];
    emit(key,name,grid,parts,.18,colours,'stocking_',{parcel});
  }
}
