// One 16px cutout per design, shared by a thin pane and a full block.
const palette={
  '.':null,i:'#75b6ce',s:'#bce9f4',w:'#eeffff',a:'#5185a6',
  b:'#4c341b',c:'#70522e',d:'#886539',e:'#cc8e27',f:'#fff0cc',
  g:'#294a2c',h:'#3f7935',j:'#5b9c51',r:'#ac2922',t:'#ed302c',
  k:'#40364b',l:'#776487',v:'#8366cb',p:'#d883c7',o:'#e58a38',y:'#ffda66',
};

const dough={...palette,b:'#6b3c1a',c:'#9a5f28',d:'#c6813c',e:'#dc9f58'};

function paint(style){
  const grid=Array.from({length:16},()=>Array(16).fill('.'));
  const put=(x,y,k)=>grid[y][x]=k;
  function stamp(x,y,rows){
    rows.forEach((row,j)=>[...row].forEach((k,i)=>{if(k!=='.')put(x+i,y+j,k)}));
  }
  function frame(top,side,bottom){
    for(let i=0;i<16;i++){
      put(i,0,top);put(i,15,bottom);
      if(i>0&&i<15){put(0,i,side);put(15,i,side)}
    }
  }
  function frost(){
    for(const a of [0,15])for(const b of [0,15]){
      const corner=a===b?['wwssi','wsi','si','s','i']:['wssi','si','i'];
      corner.forEach((row,y)=>[...row].forEach((k,x)=>put(Math.abs(a-x),Math.abs(b-y),k)));
    }
  }
  if(style==='frost'){
    frame('s','i','s');
    frost();
    stamp(2,2,['...s','..w','.s..i','...s']);
    stamp(10,9,['..i','.s','w']);
    stamp(2,11,['.i','s.i','swssi']);
  }
  if(style==='spruce'||style==='gingerbread'){
    const iced=style==='gingerbread';
    frame(iced?'e':'d',iced?'d':'c',iced?'c':'b');
    for(let i=1;i<15;i++){
      put(7,i,iced?'d':'c');
      put(i,7,iced?'c':'b');
    }
    for(const [x,y] of [[2,2],[9,9]])stamp(x,y,['..s','.s']);
    if(iced){
      stamp(0,0,['fffefffefefffeff','fc.d...c...d..cf','d..............d']);
      stamp(0,12,['f..............f','df............fd','cdf..f....f..fdc','fffefffefefffeff']);
      for(const [x,y] of [[2,0],[12,0],[2,15],[12,15],[7,7]])put(x,y,'t');
    }else{
      stamp(1,1,['ssii..','s.....','i.....']);
      stamp(12,1,['iss','..s','..i']);
      stamp(1,12,['i............i','sii........iis','wwssi....issww']);
      put(7,7,'e');
    }
  }
  if(style==='stained'){
    frame('l','k','k');
    for(let y=1;y<15;y++)for(let x=1;x<15;x++){
      const d=Math.abs(7.5-x)+Math.abs(7.5-y);
      if(d===7||d===3)put(x,y,'k');
      if(d===6)put(x,y,y<8?(x<8?'i':'v'):(x<8?'g':'r'));
      if(d===2)put(x,y,'o');
      if(d===1)put(x,y,'y');
      if(d>=12)put(x,y,x<8?'a':'v');
    }
  }
  if(style==='holly'){
    frame('s','i','a');
    stamp(1,1,['hjg..gjh','ghhhghg','..gtrg','..rr.t','..g.g','..h..g']);
    stamp(8,9,['...h..g','....ghg','...rtgg','..grtr.','.ghhg..','hgg..jh']);
    stamp(2,10,['..s','.i']);
    stamp(11,2,['..w','.s']);
  }
  if(style==='star'){
    frame('y','d','c');
    stamp(2,2,['.....yy.....','.....ff.....','....oyyo....','....y..y....','..oy....yo..','yfy..ww..yfy','yfy..ww..yfy','..oy....yo..','....y..y....','....oyyo....','.....ff.....','.....yy.....']);
    for(const x of [2,13])for(const y of [2,13])put(x,y,'w');
  }
  return grid.map(row=>row.join('')).join('\n');
}

export function windows(box,emit){
  for(const style of ['frost','spruce','gingerbread','stained','holly','star']){
    const sheet=paint(style);
    for(const pane of [true,false]){
      const part=box(0,0,pane?7:0,16,16,pane?2:16,[0,0]);
      // Only sample the opaque border on the four narrow edges of a pane.
      if(pane){
        part.faces.east.uv=part.faces.west.uv=[0,0,1,16];
        part.faces.up.uv=part.faces.down.uv=[0,0,16,1];
      }
      emit('glass_'+style+(pane?'_pane':''),sheet,[part],style==='gingerbread'?dough:palette);
    }
  }
}
