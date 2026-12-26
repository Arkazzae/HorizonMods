// Quarter of the weave, mirrored around the central star.
const grid=`
1111111111111111
2333333333333333
2344444444444444
2342222222222222
2342666666666666
2342655655556555
2342656556555655
2342655565555554
2342656555555544
2342655564555454
2342665554444554
2342654545444554
2342655455444444
2342654545544442
2342655564444422
2342665444444224`;
const colours={1:'#621827',2:'#87202d',3:'#da9341',4:'#ffdf9a',5:'#af3039',6:'#a02933'};

export function rugs(emit){
  for(const [suffix,wide,deep] of [['_small',2,1],['',3,2],['_square',3,3]]){
    const elements=[],w=wide*8,d=deep*8;
    const face=uv=>({texture:'#skin',uv});
    const edge=face([0,0,16,1]);
    for(const left of [true,false])for(const back of [true,false]){
      const z=back?8-d:8;
      // Give the motif the same width and depth even on the runner.
      const border=Math.min(5,d/3),field=Math.min(w,d)-border;
      const xs=[0,field,w-border,w];
      for(let j=0;j<3;j++){
        if(xs[j]===xs[j+1])continue;
        const a=left?8-xs[j+1]:8+xs[j],b=left?8-xs[j]:8+xs[j+1];
        const [u,U]=[[4,16],[4,6],[0,4]][j];
        const top=face([left?u:U,back?0:16,left?U:u,back?16:0]);
        const faces={up:top,down:edge,[back?'north':'south']:edge};
        if(j===2)faces[left?'west':'east']=edge;
        elements.push({from:[a,.02,z],to:[b,1,z+d],faces});
      }
    }
    emit('winter_rug'+suffix,'Zimowy dywan · '+wide+' × '+deep,grid,elements,.72,colours,'');
  }
}
