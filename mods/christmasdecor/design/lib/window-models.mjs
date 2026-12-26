// One 16px cutout per design, shared by a thin pane and a full block.
const palette={
  '.':null,i:'#75b6ce',s:'#bce9f4',w:'#eeffff',a:'#5185a6',
  b:'#4b2c21',c:'#875031',d:'#b17141',e:'#ecad61',f:'#ffebbe',
  g:'#165338',h:'#328350',j:'#77ad5d',r:'#bd2424',t:'#f04937',
  k:'#40364b',l:'#776487',v:'#8366cb',p:'#d883c7',o:'#e58a38',y:'#ffda66',
};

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
  for(const [style,name] of [
    ['frost','Szronowe szkło'],['spruce','Okno ze szronem'],['gingerbread','Piernikowe okno'],
    ['stained','Witraż'],['holly','Ostrokrzew'],['star','Gwiazda'],
  ]){
    const sheet=paint(style);
    for(const pane of [true,false]){
      const part=box(0,0,pane?7:0,16,16,pane?2:16,[0,0]);
      // Only sample the opaque border on the four narrow edges of a pane.
      if(pane){
        part.faces.east.uv=part.faces.west.uv=[0,0,1,16];
        part.faces.up.uv=part.faces.down.uv=[0,0,16,1];
      }
      emit(style+(pane?'_pane':''),name,sheet,[part],pane ? .13 : .36,palette,'glass_',{style,pane});
    }
  }
}

// A small pixel landscape for the preview only. It never enters a model or its skin.
export function winterView(){
  const pixels=new Uint8Array(64*64*4);
  function rect(x,y,w,h,hex){
    const rgba=[hex>>16,(hex>>8)&255,hex&255,255];
    for(let j=y;j<y+h;j++)for(let i=x;i<x+w;i++){
      if(i>=0&&j>=0&&i<64&&j<64)pixels.set(rgba,4*(j*64+i));
    }
  }
  for(const [i,tone] of [0x142440,0x1b2f50,0x233d61,0x2d4d74,0x42618a,0x6382a2,0x839bb1,0xacc4d1].entries())rect(0,i*8,64,8,tone);
  for(const [x,y] of [[4,15],[9,9],[17,17],[23,6],[24,27],[32,20],[37,10],[44,23],[50,15],[56,5],[59,23]])rect(x,y,1,1,0x8db6cd);
  for(let x=0;x<64;x++){
    const ridge=Math.floor(38+Math.sin(.19*x)*3+Math.sin(.37*x)*2);
    rect(x,ridge,1,20,0x2b4462);
    rect(x,47+Math.floor(Math.cos(.16*x)*2),1,20,0x829eb6);
  }
  for(const [x,y,h] of [[4,49,22],[12,48,13],[25,47,10],[38,47,14],[46,46,9],[56,48,24],[62,50,17]]){
    for(let j=0;j<h;j++){
      const r=Math.floor((j+(j%5))/4);
      rect(x-r,y-h+j,r*2+1,1,j%5===0?0x527598:0x142f42);
    }
    rect(x,y,1,2,0x152939);
  }
  for(let x=0;x<64;x++)rect(x,54+Math.floor(Math.sin(.11*x)*3),1,14,0x57758e);
  return pixels;
}
