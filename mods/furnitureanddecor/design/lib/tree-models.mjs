// Fir trees of flat, ragged boughs. In each whorl eight sheets slope down from the trunk, like the
// petals of a spore blossom. The lamps and baubles hang along the hems.
import {block,clamp,cross,drawing,flat,grid,hash,mat,publish,sheet,timber} from './paint.mjs';

// Three hanging twigs. They overlap like shingles, and the tips catch the light.
const twigs=[
  ['...11...','..1221..','.123321.','12323432','23.34.32','3..4..3.'],
  ['...11...','..1231..','.123221.','23432321','32.43.43','.3..3..4'],
  ['...11...','..2321..','.232332.','13423231','24.32.43','3..3..4.'],
];
/** One of the eight sides of a whorl. It starts where the next whorl stops covering it, and that
 * whorl throws a shadow below its hem. */
function side(radius,open,seed){
  const from=Math.max(0,Math.floor((radius-open)*Math.SQRT2)-3),h=Math.round(radius*Math.SQRT2)-from;
  const half=y=>(y+from+1)*Math.SQRT1_2*Math.tan(Math.PI/8)+.6,w=2*Math.ceil(half(h-1)),out=grid(w,h,()=>null);
  // From the hem up, so that the upper twigs lie on the lower ones.
  for(let row=0;row<Math.ceil(h/4)+1;row++){
    const top=h-6-row*4,shift=row%2*4+(w>>1)%4+Math.floor(hash(radius,seed)*3);
    for(let i=-2;i<w/8+1;i++){
      const twig=twigs[Math.floor(hash(i,row,seed)*3)];
      twig.forEach((line,j)=>[...line].forEach((p,k)=>{
        const x=i*8+shift+k,y=top+j;
        if(p==='.'||!out[y]||x<0||x>=w||Math.abs(x+.5-w/2)>half(y))return;
        out[y][x]='f'+clamp(p-(y<3?2:y<5?1:0),0,4);
      }));
    }
  }
  // Only the hem is ragged. Further up the gaps are deep shade.
  for(let y=0;y<h-4;y++)for(let x=0;x<w;x++)if(!out[y][x]&&Math.abs(x+.5-w/2)<=half(y))out[y][x]='f0';
  return {picture:out,from};
}
/** Eight sides that meet edge to edge, so the tree looks the same from everywhere, and a dark
 * floor that closes the whorl from below. */
function whorl(apex,radius,open,seed){
  const out=[],sides=[side(radius,open,seed),side(radius,open,seed+1)];
  for(let n=0;n<8;n++){
    const {picture,from}=sides[n%2],w=picture[0].length;
    out.push(sheet(8-w/2,apex-from-picture.length,8,()=>picture,{rotation:{x:-45,y:45*n,z:0,origin:[8,apex,8]}}));
  }
  const reach=radius-2,size=2*reach,cut=size>16?reach:size;
  const floor=grid(size,size,(x,y)=>{
    const [a,b]=[Math.abs(x+.5-reach),Math.abs(y+.5-reach)];
    return Math.max(a,b,(a+b)*Math.SQRT1_2)<reach?'f'+(hash(x,y)<.3?1:0):null;
  });
  if(reach>1)for(let x=0;x<size;x+=cut)for(let z=0;z<size;z+=cut)
    out.push(mat(8-reach+x,apex-radius+1.3,8-reach+z,()=>floor.slice(z,z+cut).map(row=>row.slice(x,x+cut))));
  return out;
}

const ball=key=>(face,w,h)=>grid(w,h,(x,y)=>key+(face==='down'?0:x+y===0?(key==='r'?4:3):face!=='up'&&y===h-1?1:2));
// A tub of staves with two iron hoops, or a flower pot for the smallest tree.
const tub=(face,w,h)=>{
  const staves=timber('w',{down:face!=='up'&&face!=='down'})(face,w,h);
  if(face==='up'||face==='down')return staves.map((row,y)=>row.map((p,x)=>x*y===0||x===w-1||y===h-1?p:'s'+(hash(x,y)<.4?2:1)));
  return staves.map((row,y)=>y===1||y===h-2?row.map((_,x)=>'i'+(x===w-1?0:x%5===1?3:2)):row);
};
const clay=(face,w,h)=>grid(w,h,(x,y)=>face==='up'?(x*y===0||x===w-1||y===h-1?'q3':'s1'):'q'+(face==='down'?0:y===0?3:x===w-1||y===h-1?1:2));

const stars={
  3:drawing('y','.3.','232','.1.'),
  5:drawing('y','..3..','..3..','22322','.232.','.1.1.'),
  7:drawing('y','...3...','...3...','..232..','2233322','.12321.','..222..','.11.11.'),
};
const sizes=[
  // Total height, pot, star, then the height of the hem and the radius of each whorl.
  ['small',16,[5,3],3,[[3,6],[7,4],[10,3]]],
  ['medium',32,[8,5],5,[[6,10],[12,8],[17,6],[21,4],[24,3]]],
  ['large',48,[10,6],7,[[8,14],[16,12],[23,9],[29,7],[34,5],[38,3]]],
];
/** What stands in the way, since the sloping sheets have no thickness. */
export const solids={};

export function trees(emit,skin){
  const models={};
  for(const [key,height,[w,rim],star,whorls] of sizes){
    const base=height===48?-16:0,parts=[],id='tree_'+key;
    const pot=[8-w/2,base,8-w/2,w,rim,w],top=base+height-star;
    parts.push(block(...pot,w<6?clay:tub));
    const trunk=height===16?2:4;
    parts.push(block(8-trunk/2,base+rim,8-trunk/2,trunk,whorls[0][0]-rim+4,trunk,timber('d',{down:true}),{up:null,down:null}));
    solids[id]=[[pot[0],base,pot[2],pot[0]+w,base+rim,pot[2]+w]];
    for(const [i,[hem,r]] of whorls.entries()){
      const apex=base+hem+r,next=whorls[i+1]?.[0]??height-star,inner=r-1;
      parts.push(...whorl(apex,r,i+1<whorls.length?next-hem:r,i*7));
      solids[id].push([8-inner,base+hem,8-inner,8+inner,base+next,8+inner]);
      // `at` goes once around the tree, `up` climbs the slope from the hem.
      const hang=(at,up,n,paint,lit)=>{
        const turn=at*Math.PI*2,edge=(r-up+.5)/Math.cos((turn+Math.PI/8)%(Math.PI/4)-Math.PI/8);
        const [x,z]=[Math.sin(turn)*edge,Math.cos(turn)*edge].map(v=>Math.round(v*4)/4);
        parts.push(block(8+x-n/2,base+hem+up-n/2+(lit?.5:0),8+z-n/2,n,n,n,paint,{},lit?{light_emission:15,shade:false}:{}));
      };
      const small=height===16,balls=small?[3,2,0][i]:r>10?6:r>7?5:r>4?4:r>3?3:0,lamps=small?[3,2,0][i]:r>10?8:r>7?6:r>4?5:r>3?3:0;
      for(let k=0;k<balls;k++)hang((k+i*.4)/balls,small?.6:.4,small?1:2,ball((k+i)%3===1?'b':'r'));
      for(let k=0;k<lamps;k++)hang((k+.5+i*.4)/lamps,k%2&&r>5?3.7:1.7,1,flat('y3'),true);
    }
    parts.push(...cross(8,top,8,stars[star]).map(e=>({...e,light_emission:15})));
    models[id]=parts;
  }
  publish('tree',models,emit,skin);
}
