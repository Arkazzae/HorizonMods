// The first twelve columns follow the stepped shell from the crown to the lip.
// The right strip and lower rows hold the loop, clapper, and ribbon.
const sheet=`
111135431111 3452
111356543111 2531
113454443211 1521
113564443211 1420
113554443211 1420
113443332211 1420
123565444321 1420
112333332211 1420
345665554443 3542
122333333221 2331
345555544433 abdc
234444443332 bcba
122333332221 9aba
011222222110 8988
dccba89abccd dcba
ab9988899baa 9889
`;

const metals=[
  ['brass','Mosiężny',932,'532613 864015 ae6018 d58a21 f5b932 ffdb61 fff2ab','671722 8e1c28 b3222b d33736 f55242 ff8462'],
  ['silver','Srebrny',1180,'293349 42536b 657891 889fb5 b4cee1 e1f4ff ffffff','192853 203779 2a519e 3d70c6 5a96e3 8bbef6'],
  ['copper','Miedziany',746,'4a211c 773525 9b452e bf603a e38654 ffaa72 ffdfac','102e2a 154435 1c6241 2b8553 50aa68 85cf86'],
];

export function bells(box,emit){
  const parts=[];
  // Open underside. Four separate walls leave clearance for the striker.
  for(const [y,height,width,cut] of [[2,2,12,2],[4,2,10,2],[6,4,8,1]]){
    const edge=(16-width)/2, mid=width-2*cut;
    const v=12-y-height;
    for(const z of [edge,16-edge-2]){
      const wall=box(edge+cut,y,z,mid,height,2,[edge+cut-2,v],[cut,10],[0,v],[0,12]);
      wall.faces[z===edge?'south':'north'].uv=[0,12,mid,14];
      parts.push(wall);
    }
    for(const x of [edge,16-edge-2]){
      const wall=box(x,y,edge+2,2,height,width-4,[0,v],[4,2],[edge,v],[0,2]);
      wall.faces[x===edge?'east':'west'].uv=[0,12,width-4,14];
      parts.push(wall);
    }
    if(cut===1)for(const x of [edge,15-edge])for(const z of [edge+1,14-edge]){
      parts.push(box(x,y,z,1,height,1,[2,v],[0,10]));
    }
  }
  parts.push(
    box(5,10,5,6,1,6,[3,1],[2,2],[3,1],[2,4]),
    box(6,11,6,4,1,4,[4,0],[4,2]),
    // A metal loop reaches the underside of the block above.
    box(6,12,7,1,3,2,[12,0],[12,0]),
    box(9,12,7,1,3,2,[14,0],[14,0]),
    box(6,15,7,4,1,2,[12,0],[12,0]),
    box(7,11,10,2,2,2,[13,10],[12,10]),
  );
  for(const x of [4,9]){
    const flip=x>8;
    parts.push(
      box(x,11,10,3,3,1,[12,10,flip],[12,10],[12,10]),
      box(flip?9:5,10,11,2,1,1,[12,11,flip]),
      box(flip?9:5,9,12,2,2,1,[12,11,flip],[12,10]),
    );
  }
  const strikerStart=parts.length*6;
  parts.push(
    box(7.5,2,7.5,1,8,1,[15,0]),
    box(6.5,0,6.5,3,2,3,[12,8],[12,6]),
  );
  for(const [key,name,hz,metal,ribbon] of metals){
    const tones=(metal+' '+ribbon).split(' ');
    const palette=Object.fromEntries([...'012345689abcd'].map((k,i)=>[k,'#'+tones[i]]));
    emit(key,name,sheet,parts,.14,palette,'bell_',{strikerStart,hz});
  }
}
