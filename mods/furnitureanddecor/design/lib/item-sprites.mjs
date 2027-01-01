// A wire one pixel wide becomes hard to see in a scaled block model.
// Draw the hanging section at inventory resolution with a sample in the middle.
const colors={
  k:'#18181e',d:'#30303c',m:'#52596d',i:'#848d9d',s:'#c4d6db',
  a:'#85371d',b:'#b95416',o:'#ed8e20',y:'#ffca46',w:'#fff4bb',W:'#fffef2',
  R:'#711a22',r:'#bd252e',l:'#fc5243',g:'#239754',G:'#03443c',h:'#7be06f',
  f:'#d0b390',u:'#825338',c:'#62b5cd',B:'#346198',t:'#a6e6f4',
};
function stamp(pixels,x,y,rows){
  for(const [j,row] of rows.entries())for(const [i,key] of [...row].entries()){
    if(key==='.')continue;
    if(!colors[key]||x+i>=16||y+j>=16)throw Error('Invalid pendant pixel '+key);
    pixels[x+i+16*(y+j)]=colors[key];
  }
}

const pendants={
  lantern:['..md..','.diimd','kmmmdk','doyyod','dyWwym','dowwom','daoobd','kmmmdk','.dddd.'],
  stocking:['sWWWWs..','fwwwwf..','.RllrR..','.rlrrR..','.rrrR...','.rrrRRs.','.srrrlws','.fRrrrwf','..RRRRf.'],
  house:['....W....','...WwW...','..WwuwW..','.WwuuuwW.','WwfoyoufW','.uauuuau.','.uyyayyu.','.uowawou.','.auaRaua.'],
  star:['....y....','...ywy...','...yWy...','ywwwwyyyo','.oywyyyo.','..yyyyy..','..yyooy..','.oyy.oyo.','.yo...oo.'],
};

export function strandSprite(kind){
  const px=Array(256).fill(null);
  stamp(px,0,1,['k..............k','.kd..........dk.','...kk......kk...','.....kkkkkk.....']);
  if(kind==='icicles'){
    for(const [i,h] of [5,8,6,9,5].entries()){
      const x=1+i*3,y=[3,4,5,4,3][i];
      for(let j=0;j<h;j++)px[x+(y+j)*16]=colors.d;
      for(let j=1;j<h;j+=3)stamp(px,x,y+j,['Wt','cB']);
    }
  }else if(kind==='bulbs'||kind==='globe'){
    const bulbs=[['.dd.','RllR','lwlr','lrrR','.rR.'],['.dd.','oyyo','yWwy','oyyo','.oa.'],['.dd.','GhgG','hwhg','gggG','.gG.']];
    for(const [i,x] of [0,6,12].entries()){
      const y=i===1?6:4;
      stamp(px,x,y-1,['.kk.']);
      stamp(px,x,y,kind==='bulbs'?bulbs[i]:['.md.','.oo.','ywwy','yWwy','oyyo','.ob.']);
    }
  }else{
    for(const x of [0,13])stamp(px,x,3,['.d.','.m.','oyo','ywo','.o.']);
    stamp(px,7,5,['dm']);
    const shape=pendants[kind];
    stamp(px,Math.floor((16-shape[0].length)/2),6,shape);
  }
  return px;
}

// Keep the weave and the copper fittings from the actual curtain texture.
const copper={a:'#6e3521',b:'#8a452d',o:'#b0603f',y:'#c9754f',w:'#e3946f'};
export function curtainSprite(texture){
  const px=Array(256).fill(null);
  for(let x=0;x<16;x++){
    px[x+16]=texture.at(x%14,14);
    px[x+32]=texture.at(x%14,15);
  }
  for(const flip of [false,true]){
    const put=(x,y,c)=>px[(flip?15-x:x)+16*y]=c;
    for(let i=0;i<6;i++){
      const u=[0,2,4,6,9,12][i];
      for(let j=3;j<15;j++){
        if(i>=[6,6,6,6,5,5,4,4,4,5,5,5][j-3])continue;
        put(i+1,j,texture.at(u,j-3));
      }
    }
    for(const x of [1,3,6]){
      put(x,0,copper.y);put(x,1,copper.o);put(x,2,copper.a);
    }
    for(let x=1;x<5;x++)put(x,9,x===2?copper.w:copper.o);
    put(5,10,copper.b);put(5,11,copper.y);
  }
  return px;
}
