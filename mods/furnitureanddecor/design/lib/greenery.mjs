// Fir greenery put together from hand-drawn sprigs. The gaps between their needles show the
// darker greenery below.
import {clamp,grid,hash} from './paint.mjs';

// Pointing up, and up to the right. The others are these two turned by quarters.
const long=[['..4..','3.3.3','.323.','3.2.3','.313.','..1..'],['...34','.3.23','3.32.','.31.3','.133.','1....']];
const short=[['.4.','323','.1.'],['.34','.23','1..']];
const quarter=rows=>rows[0].map((_,x)=>rows.map(row=>row[x]).reverse());
const turned=set=>[0,1,2,3].flatMap(n=>set.map(rows=>{
  let out=rows.map(row=>[...row]);
  for(let i=0;i<n;i++)out=quarter(out);
  return out;
}));
const sprigs={long:turned(long),short:turned(short)};

/** One layer of a wreath: a dark band from `inner` to `outer`, and rows of sprigs around it as
 * [kind, count, radius of their middle, turn against the outward direction in eighths, light]. */
export function ring(size,scale,[inner,outer,tone],rows,seed){
  const mid=size/2,out=grid(size,size,(x,y)=>{
    const r=Math.hypot(x+.5-mid,y+.5-mid)/scale+(hash(x,y,seed)-.5)*.7;
    return r>=inner&&r<=outer?'f'+tone:null;
  });
  for(const [n,[kind,count,radius,turn,light]] of rows.entries())for(let i=0;i<count;i++){
    const at=(i+(n%2)/2)/count*Math.PI*2,r=(radius+(hash(i,n,seed)-.5)*.8)*scale;
    // Up is the first direction, a quarter turn before the angle 0.
    const shape=sprigs[kind][((Math.round(at/Math.PI*4)+2+turn)%8+8)%8],h=shape.length,w=shape[0].length;
    const x0=Math.round(mid+Math.cos(at)*r-w/2),y0=Math.round(mid+Math.sin(at)*r-h/2);
    shape.forEach((row,j)=>row.forEach((p,k)=>{
      if(p!=='.'&&out[y0+j]?.[x0+k]!==undefined)out[y0+j][x0+k]='f'+clamp(+p+light,0,4);
    }));
  }
  return out;
}
/** Darkens a layer where the one in front of it keeps the light from the upper left away. */
export const shadow=(under,over)=>under.map((row,y)=>row.map((p,x)=>
  p&&(over[y-1]?.[x-1]||over[y-1]?.[x])&&!over[y][x]?'f'+Math.max(0,p[1]-1):p));
/** Lays drawings on the first one, each given as [picture, x, y]. */
export const overlay=(under,...pictures)=>{
  const out=under.map(row=>[...row]);
  for(const [picture,x0=0,y0=0] of pictures)
    picture.forEach((row,y)=>row.forEach((p,x)=>{if(p&&out[y+y0]?.[x+x0]!==undefined)out[y+y0][x+x0]=p;}));
  return out;
};
/** A length of garland that repeats every `size` pixels. It hangs along `line`, the row of its middle
 * in every column. Rows of sprigs are given as [kind, count, offset from the line, eighths, light]. */
export function swag(size,height,line,[thick,tone],rows,seed){
  const out=grid(size,height,(x,y)=>Math.abs(y+.5-line(x+.5))+(hash(x,y,seed)-.5)*.9<=thick?'f'+tone:null);
  for(const [n,[kind,count,offset,way,light]] of rows.entries())for(let i=0;i<count;i++){
    const x=(i+(n%2)/2+.25)/count*size,shape=sprigs[kind][((way+Math.floor(hash(i,n,seed)*3)-1)%8+8)%8],h=shape.length,w=shape[0].length;
    const x0=Math.round(x-w/2),y0=Math.round(line(x)+offset+(hash(n,i,seed)-.5)*1.2-h/2);
    shape.forEach((row,j)=>row.forEach((p,k)=>{
      const column=((x0+k)%size+size)%size;
      if(p!=='.'&&out[y0+j])out[y0+j][column]='f'+clamp(+p+light,0,4);
    }));
  }
  return out;
}
