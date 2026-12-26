// Inventory sprites use a one-pixel silhouette, a light upper edge and a
// shaded right side. The world, held item and item frames use the real model.
const palette={
  wood:'45271e 734324 995e34 c5884e eab877',
  dark:'2d1e20 432a22 67402c 915d3e b97e53',
  red:'65172a 95212e c23136 e94d40 ff8761',
  green:'11332f 18513e 24724d 47a161 91cd75',
  navy:'1a2543 263c67 365d8b 5785ae 96bdd4',
  cream:'815439 b58b60 dfbd90 f7dfb4 fff6d9',
  gold:'853b19 b45c18 e59526 ffc94d fff39d',
  copper:'652c24 9f4931 cb6845 ed9461 ffd592',
  silver:'37405c 53627d 829ab0 bed6dc f3ffff',
  blue:'162d72 2152a5 2b7cda 5fb9fc bcffff',
  purple:'402054 662884 9a46bc d278f0 f4caff',
  plum:'421e3b 633051 91456e b96491 ecacd0',
  iron:'20202c 333240 49515e 687589 aabaca',
  brick:'502826 783a2d a64f38 cc7351 f59d6c',
  ice:'295273 4f86aa 86c8dd b3eaf1 f4ffff',
};
for(const [key,row] of Object.entries(palette))palette[key]=row.split(' ').map(c=>'#'+c);
const {wood:w,dark:d,red:r,green:g,cream:k,gold:y,silver:s,iron:m,brick:b,ice:f}=palette;
const white='#fffbee',ink='#291b22';

export function icon(id){
  const px=Array(256).fill(null);
  function put(x,z,c){
    if(x<0||x>15||z<0||z>15||!c)throw Error('Invalid pixel in '+id+' at '+[x,z]);
    px[z*16+x]=c;
  }
  function rect(x,z,width,height,c){
    for(let i=0;i<height;i++)for(let j=0;j<width;j++)put(x+j,z+i,c);
  }
  function stamp(x,z,rows,colors){
    for(const [i,row] of rows.entries())for(const [j,key] of [...row].entries()){
      if(key!=='.')put(x+j,z+i,colors[key]);
    }
  }
  function bar(x,z,width,height,p=w){
    rect(x,z,width,height,p[2]);
    rect(x,z,width,1,p[3]);
    if(height>1)rect(x,z+height-1,width,1,p[0]);
    if(width>1)rect(x+width-1,z,1,height,p[1]);
    put(x,z,p[4]);
  }
  function legs(left,right,z,h){
    for(const x of [left,right])bar(x,z,2,h);
  }
  function top(x,z,width,p=w){
    rect(x+2,z,width-2,1,p[3]);
    rect(x+1,z+1,width-1,1,p[2]);
    bar(x,z+2,width-1,2,p);
    put(x+width-1,z+2,p[0]);
  }
  function chair(rock){
    legs(3,10,9,rock?4:6);
    bar(4,1,2,9);bar(12,1,2,10);
    bar(5,2,8,2);
    if(rock){
      for(const x of [6,8,10])bar(x,4,1,3);
      for(const x of [1,9])bar(x,6,2,5);
      stamp(1,12,['3..........3','233333333332','.0000000000.'],w);
    }else bar(5,5,8,2);
    top(2,7,12,r);
    rect(2,10,11,1,w[1]);
  }
  function seat(sofa){
    const x=sofa?1:2, width=sofa?14:12;
    legs(x+1,x+width-3,11,3);
    bar(x+1,sofa?4:2,width-2,sofa?6:8,r);
    for(const j of [x+3,x+width-5])put(j,6,r[1]);
    if(sofa)rect(8,5,1,4,r[1]);
    bar(x,9,width,4,r);
    rect(x+2,8,width-4,1,r[4]);
    if(sofa)for(const j of [5,9])rect(j,8,1,2,r[1]);
    for(const j of [x,x+width-3]){
      bar(j,7,3,5,r);
      put(j+1,10,y[3]);
    }
  }
  function furniture(name){
    switch(name){
      case 'chair':return chair(false);
      case 'armchair':return seat(false);
      case 'sofa':return seat(true);
      case 'stool':
        legs(4,10,8,6);bar(7,8,2,4,d);top(3,4,10);return;
      case 'bench':
        legs(2,11,9,5);bar(3,4,2,6);bar(13,4,2,6);
        bar(3,4,12,2);top(1,7,14);return;
      case 'table':
        legs(2,10,7,7);bar(12,6,2,6,d);top(1,3,14);return;
      case 'shelf':
        bar(3,7,2,5);bar(11,7,2,5);
        put(5,9,w[1]);put(10,9,w[1]);top(1,4,14);return;
      case 'desk':
        legs(1,11,6,8);bar(2,6,11,3,d);bar(8,6,5,8);
        for(const z of [7,10]){bar(8,z,5,3);put(10,z+1,y[4]);}
        top(1,3,14);return;
      case 'wardrobe':case 'cabinet':{
        const tall=name==='wardrobe',z=tall?1:4;
        legs(3,11,11,4);bar(2,z,12,13-z,d);bar(1,z,14,2);
        for(const j of [3,8]){
          bar(j,z+2,5,10-z);
          rect(j+1,z+3,2,7-z,w[1]);
          rect(j+1,z+3,1,6-z,w[2]);
        }
        put(6,8,y[4]);put(8,8,y[4]);
        if(!tall){bar(3,10,10,3);rect(6,11,3,1,y[2]);}
        return;
      }
      case 'trunk':
        bar(1,4,14,9);bar(2,3,12,3);
        rect(1,7,14,1,d[0]);
        for(const j of [3,11])bar(j,3,2,10,d);
        bar(6,6,4,4,y);put(7,8,d[0]);return;
      case 'floor_lamp':
        bar(7,4,2,10,d);bar(4,13,8,2);bar(6,1,4,2,y);
        bar(4,2,8,5,k);bar(3,5,10,3,k);rect(5,3,2,4,white);
        rect(4,7,8,1,y[2]);put(10,8,y[3]);put(10,9,y[1]);return;
      case 'bed':
        legs(1,12,10,4);bar(1,3,2,9);bar(1,10,13,3);
        bar(2,5,6,5,k);bar(6,6,9,5,r);rect(7,6,7,1,r[4]);
        rect(12,8,3,3,r[1]);bar(13,8,2,5);return;
      default:throw Error('Missing furniture icon '+name);
    }
  }
  function table(name){
    if(name==='pedestal'){
      bar(6,7,4,7,d);bar(4,12,8,2);top(3,3,10);return;
    }
    legs(1,12,7,7);
    if(name==='feast'){
      bar(2,2,12,6);bar(1,4,14,6,r);
      rect(1,7,14,1,y[3]);rect(2,5,12,1,r[3]);
      for(const j of [3,7,11]){put(j,4,white);put(j,5,k[3]);put(j,8,k[3]);}
    }else{
      top(1,3,14);bar(6,3,4,6,r);rect(6,7,4,1,y[3]);
    }
  }
  function textile(){
    if(id.startsWith('winter_rug')){
      const h=id.endsWith('_small')?6:id.endsWith('_square')?13:10,z=Math.floor((16-h)/2);
      bar(1,z,14,h,r);
      for(const i of [z+1,z+h-2])rect(2,i,12,1,y[3]);
      for(const j of [2,13])rect(j,z+1,1,h-2,k[3]);
      if(h>=10)stamp(5,z+Math.floor(h/2)-3,
        ['3.33.3','.3443.','344443','344443','.3443.','3.33.3'],k);
      else rect(6,z+2,4,2,k[4]);
    }else{
      const p=palette[id.split('_')[0]];
      bar(2,4,12,8,p);bar(1,6,14,6,p);
      rect(3,4,10,1,p[4]);rect(2,10,12,1,p[1]);rect(3,12,10,1,p[0]);
      for(const j of [4,10]){put(j,7,p[1]);put(j+1,8,p[3]);}
    }
  }
  function gift(name){
    const [p,t]=({cranberry:[r,y],fir:[g,k],frost:[palette.navy,f],vanilla:[k,r],plum:[palette.plum,y],ginger:[w,g]})[name];
    bar(1,4,12,10,p);
    rect(13,3,2,10,p[1]);rect(14,3,1,9,p[0]);
    rect(2,3,11,1,p[3]);rect(3,2,11,1,p[4]);
    rect(3,3,2,1,t[4]);rect(11,2,2,1,t[4]);
    rect(1,8,12,2,t[2]);rect(1,8,12,1,t[3]);rect(13,7,2,2,t[1]);
    rect(6,4,3,10,t[2]);rect(6,4,1,9,t[3]);rect(8,5,1,9,t[1]);
    rect(7,3,3,1,t[3]);rect(8,2,3,1,t[4]);put(6,8,t[4]);
  }
  function tree(size){
    const layers={small:[3,5],medium:[3,5,6],large:[2,4,5,7]}[size];
    bar(6,11,4,4);
    const start=12-3*layers.length;
    for(const [i,n] of layers.entries()){
      const z=start+i*3;
      for(let j=0;j<3;j++){
        const a=Math.max(1,n-2+j);
        rect(8-a,z+j,a*2,1,g[j===2?0:2]);
        rect(8,z+j,a,1,g[j===2?0:1]);
        put(8-a,z+j,g[3]);
        if(a>2)put(9,z+j,g[2]);
      }
      put(7-Math.floor(n/2),z+1,i%2?y[4]:r[3]);
      put(8+Math.floor(n/2),z+2,i%2?r[3]:y[3]);
    }
    const z=Math.max(0,start-1);
    rect(6,z+1,4,1,y[2]);rect(7,z,2,3,y[3]);put(7,z+1,white);
  }
  function bauble(size,p){
    const large=size==='large',top=large?1:3;
    bar(6,top,4,3,y);rect(7,top-1,2,1,y[1]);
    if(large)stamp(2,4,[
      '...344333...','.3444333221.','34W433322221','34W332222221','344332222211',
      '332222222111','322222221111','122222211100','.1122111100.','...111000...'
    ],{...p,W:white});
    else stamp(4,6,['..4333..','.4W3321.','34W32221','33222211','22222111','.121110.','..1000..'],{...p,W:white});
  }
  function bell(p){
    bar(7,1,2,3,d);bar(6,12,4,3,p);
    stamp(2,3,['....4332....','...443322...','..44333221..','..43333221..','..43332221..',
      '.4433322221.','.3322222111.','344444333221','111111111100','..00000000..'],p);
    for(const j of [4,10])bar(j,2,3,2,p===s?palette.blue:p===y?r:g);
  }
  function stocking(name){
    const p={diamond:palette.navy,fir:g,snowflake:r}[name];
    rect(4,1,2,2,d[1]);bar(2,3,9,3,k);bar(3,6,7,7,p);
    rect(6,10,7,4,p[2]);rect(4,13,9,1,p[1]);
    bar(12,10,3,4,k);bar(3,11,3,3,k);
    const pattern={diamond:['..x..','.x.x.','x...x','.x.x.','..x..'],
      fir:['..o..','..x..','.xxx.','xxxxx','..o..'],
      snowflake:['x.x.x','.xxx.','xxxxx','.xxx.','x.x.x']}[name];
    stamp(4,6,pattern,{x:k[4],o:y[3]});
  }
  function curtain(p){
    bar(1,1,14,2,w);
    for(const x of [1,13])bar(x,1,2,2,y);
    for(const side of [0,1]){
      const x=side?9:2;
      for(let i=0;i<5;i++){
        const h=[9,8,7,5,3][side?4-i:i];
        rect(x+i,3,1,h,p[i%2?1:3]);rect(x+i,3+h,1,1,p[0]);
      }
      const j=side?10:2;
      bar(j,10,4,5,p);rect(j+1,11,1,3,p[1]);bar(j,9,4,2,y);
    }
  }
  function glass(name){
    const pane=name.endsWith('_pane'),style=name.replace('_pane','');
    const p=({gingerbread:w,stained:palette.purple,holly:g})[style]??f;
    const x=pane?2:1,z=pane?2:4,h=pane?12:11;
    for(const j of [x,x+11])rect(j,z,1,h,p[j===x?3:1]);
    rect(x,z,12,1,p[3]);rect(x,z+h-1,12,1,p[1]);put(x,z,white);
    if(!pane){
      rect(4,1,11,1,p[4]);rect(14,2,1,11,p[1]);rect(13,3,1,11,p[2]);
      put(2,3,p[4]);put(3,2,p[4]);rect(4,3,9,1,p[2]);put(13,2,p[3]);
    }
    stamp(x+2,z+2,['..w','sw.','w..'],{s:f[2],w:white});
    const pattern={
      frost:['iis....','i......','s......','.......','......w','.....w.','....wii'],
      spruce:['...w...','..ggg..','...g...','..gGg..','.ggGgg.','ggGGggg','...b...'],
      gingerbread:['...w...','..wbw..','.w...w.','w..y..w','.b...b.','.b.b.b.','.bbbbb.'],
      stained:['...m...','..mvm..','.mpppm.','mvyYyvm','.mpppm.','..mvm..','...m...'],
      holly:['g..g...','GggG...','.gGg...','..rr.Gg','..rRggG','...gGg.','...G...'],
      star:['...Y...','...Y...','YYYYYYY','.YyYyY.','..YyY..','.Y...Y.','Y.....Y']
    }[style];
    stamp(x+3,z+2,pattern,{w:white,i:f[3],s:f[2],g:g[2],G:g[3],b:w[2],y:y[2],
      Y:y[4],m:m[2],v:palette.purple[2],p:palette.plum[4],r:r[2],R:r[4]});
  }
  function hearth(name){
    function bricks(x,z,width,h){
      rect(x,z,width,h,b[0]);
      for(let j=0;j<h;j+=3)for(let i=0;i<width;i++){
        if((i+(j%2?2:0))%5===4)continue;
        put(x+i,z+j,b[3]);if(j+1<h)put(x+i,z+j+1,b[1]);
      }
    }
    if(name==='chimney'){
      bricks(4,3,8,11);bar(2,2,12,3,b);bar(3,8,10,2,m);bar(3,13,10,2,b);return;
    }
    const z=name==='hearth'?5:3;
    if(z===5){bricks(5,1,6,5);bar(4,1,8,2,b);}
    bricks(2,z,12,14-z);bar(1,z,14,2,d);rect(4,z+3,8,11-z,m[0]);
    bar(1,13,14,2,m);
    stamp(5,7,['..r...','..yr..','r.yyr.','ryYYyr','ryWWYr','.ryyr.'],{r:r[3],y:y[2],Y:y[4],W:white});
  }
  function wreath(){
    for(const [x,z] of [[5,2],[8,2],[10,4],[11,7],[10,10],[7,11],[4,10],[2,8],[2,5]]){
      bar(x,z,3,3,g);put(x+1,z+1,g[3]);
    }
    for(const [x,z] of [[3,6],[9,3],[11,9]])put(x,z,r[3]);
    bar(4,11,3,3,r);bar(9,11,3,3,r);bar(7,11,2,2,y);
  }
  function advent(){
    bar(1,10,14,4,g);bar(3,12,10,3,g);
    for(const [i,x] of [2,5,8,11].entries()){
      const z=4+i%3;
      bar(x,z,2,12-z,r);put(x,z,y[4]);put(x,z-1,y[2]);put(x,z-2,y[4]);
      put(x,13,i%2?r[3]:y[3]);
    }
  }
  function strand(name){
    stamp(0,2,['00............00','.00..........00.','..000......000..','....00000000....'],m);
    const colors={i:m[2],d:m[0],y:y[3],W:white,w:k[4],o:y[2],r:r[3],R:r[1],b:f[2],g:g[3],s:f[4],a:w[1]};
    if(name==='icicles'){
      for(const [i,x] of [1,4,7,10,13].entries()){
        const z=[4,5,6,6,4][i],h=[5,7,9,6,5][i];
        rect(x,z,1,h,f[1]);
        for(let j=1;j<h;j+=3){put(x,z+j,white);put(x+1,z+j,f[3]);}
      }
    }else if(name==='bulbs'||name==='globe'){
      for(const [i,x] of [1,6,11].entries()){
        const z=i===1?7:5,p=name==='bulbs'?[r,y,g][i]:y;
        bar(x+1,z-1,2,2,m);
        stamp(x,z+1,name==='bulbs'?['.33.','3432','3321','.21.']:['.33.','3432','3322','3221','.11.'],p);
      }
    }else{
      for(const x of [1,12]){
        rect(x+1,4,1,2,m[1]);stamp(x,6,['.y.','yWo','.o.'],colors);
      }
      rect(7,5,2,2,m[1]);
      const shape={
        lantern:['..iiii..','.iddddi.','.iyWWyi.','.iyWWyi.','.ioyyoi.','.iooooi.','.iiiiii.','..dddd..'],
        house:['....w....','...www...','..wwaww..','.wwaaaww.','wwaaaaaww','.ayyyyya.','.ayadaya.','.aaadaaa.'],
        stocking:['wwwww...','wwwww...','.rrrR...','.rrrR...','.rrrR...','.wrrrrww','.wwrrrww','..wRRRww'],
        star:['....W....','...yWy...','yyyyWyyyy','.yWyyWyo.','..yyyyy..','..yyoyy..','.yyo.oyo.','.o.....o.']
      }[name];
      stamp(4,7,shape,colors);
    }
  }
  const [type,...args]=id.split('_'),name=args.join('_');
  switch(type){
    case 'spruce':furniture(name);break;
    case 'rocking':chair(true);break;
    case 'table':table(name);break;
    case 'gift':gift(name);break;
    case 'tree':tree(name);break;
    case 'bauble':bauble(args[0],palette[args[1]]);break;
    case 'bell':bell(name==='brass'?y:palette[name]);break;
    case 'stocking':stocking(name);break;
    case 'curtain':curtain({cranberry:r,midnight:palette.navy,cream:k,spruce:g}[name]);break;
    case 'glass':glass(name);break;
    case 'advent':advent();break;
    case 'simple':wreath();break;
    case 'brick':hearth(name);break;
    case 'strand':strand(name);break;
    default:
      if(id.startsWith('winter_rug')||id.endsWith('_floor_cushion'))textile();
      else throw Error('Missing icon for '+id);
  }
  return px.map((color,i)=>{
    if(color)return color;
    const x=i%16;
    if((x&&px[i-1])||(x<15&&px[i+1])||px[i-16]||px[i+16])return ink;
    return null;
  });
}
