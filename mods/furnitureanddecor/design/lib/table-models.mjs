// Three tables with a woven runner. Everything is drawn pixel for pixel.
import {block,covered,dark,dyed,fringed,publish,strip,timber,wood,wool} from './paint.mjs';

const runner=down=>dyed(wool.red,strip('dinner',down)),upright=timber('w',{down:true});
/** Timber along the table, cut wherever it is longer than a block. */
function beam(x,y,z,w,h,d,paint){
  const n=Math.ceil(w/16),length=w/n;
  return Array.from({length:n},(_,i)=>block(x+i*length,y,z,length,h,d,paint,{...i?{west:null}:{},...i<n-1?{east:null}:{}}));
}

function table(width,depth){
  const parts=[],left=8-width/2,back=8-depth/2;
  const add=(...list)=>parts.push(...list);
  for(let x=left;x<left+width;x+=16)for(let z=back;z<back+depth;z+=16){
    const first=x===left,last=x===left+width-16,near=z===back,far=z===back+depth-16;
    // The runner passes over the boards and folds down at both ends.
    const at=[Math.max(0,5-z),Math.min(16,11-z)],lip=covered(wood,runner(true),[at[0],0,at[1],3]);
    const flip=covered(wood,runner(true),[16-at[1],0,16-at[0],3]);
    add(block(x,13,z,16,3,16,wood,{up:covered(timber('w',{down:false}),runner(),[0,at[0],16,at[1]]),
      north:near?wood:null,south:far?wood:null,west:first?lip:null,east:last?flip:null}));
  }
  for(const x of [left,left+width-1])add(block(x,8,5,1,5,6,fringed(runner(true)),{up:null,north:null,south:null,down:null}));
  if(width===16)add(
    // A compact pedestal with a stepped foot.
    block(2,0,2,12,2,12,dark),block(4,2,4,8,2,8,wood),block(5,4,5,6,7,6,upright),block(4,11,4,8,2,8,dark),
  );else if(depth===16){
    for(const x of [left+2,left+width-5])for(const z of [2,11])add(block(x,0,z,3,13,3,upright));
    for(const z of [2,12])add(...beam(left+5,10,z,width-10,3,2,dark));
    for(const x of [left+2,left+width-4])add(block(x,10,5,2,3,6,dark));
  }else{
    // Two trestles joined by a low stretcher leave both long sides open.
    for(const x of [left+5,left+width-10]){
      add(block(x,0,back+3,5,2,13,dark,{south:null}),block(x,0,back+16,5,2,13,dark,{north:null}));
      add(block(x,2,back+6,5,2,10,wood,{south:null}),block(x,2,back+16,5,2,10,wood,{north:null}));
      for(const z of [back+8,back+depth-13])add(block(x,4,z,5,7,5,upright));
      add(block(x,11,back+4,5,2,12,dark,{south:null}),block(x,11,back+16,5,2,12,dark,{north:null}));
    }
    add(...beam(left+10,2,6,width-20,3,4,wood));
    for(const z of [back+2,back+depth-4])add(...beam(left+2,10,z,width-4,3,2,dark));
  }
  return parts;
}

export function diningTables(emit,skin){
  const models={};
  for(const [key,w,d] of [['pedestal',1,1],['dining',2,1],['feast',3,2]])models['table_'+key]=table(w*16,d*16);
  publish('table',models,emit,skin);
}
