// One block per model. The two sunflower halves stack at the stem.
export function garden(cube,tiles){
  const colors={
    turf:['598032','678f3a','739c41','86ac4e'],soil:['66452f','7c573c','926748','ac7e54'],
    sprout:['285624','35712e','458a39','61a641'],lime:['427626','589130','78ad39','99c649'],
    husk:['a8580f','d57e17','eca126','ffce43'],pollen:['f59512','ffae18','ffcd26','ffe14f'],
    disk:['39271b','583521','784226','9b592d'],cactus:['245a32','387c3d','539444','75ad4f'],
    blossom:['a32145','d63456','fa4668','ff9486'],
  };
  for(const [name,ramp] of Object.entries(colors)){
    tiles[name]=Array.from({length:256},(_,i)=>{
      const x=i%16,y=i>>4,noise=Math.floor(Math.abs(Math.sin(i*17.733)*7381))%29;
      let shade=noise<4?0:noise<16?1:noise<26?2:3;
      if(name==='turf')shade=noise<2?0:noise<9?1:noise<27?2:3;
      if(name==='husk')shade=[3,2,1,2,2,1,2,3,1,2,3,2,2,3,2,1][(x%4)+4*(y%4)];
      if(name==='cactus'){
        if((x+1)%4===0&&(y+x)%5===0)return '#ebd37a';
        shade=[1,2,2,0][x%4];
      }
      if(name==='sprout'||name==='lime')shade=x%3===0?1:noise<8?3:2;
      return '#'+ramp[shade];
    });
  }
  const rosette=(y,span)=>[0,1,2,3].flatMap(n=>{
    const out=[];
    for(let i=0;i<span;i++){
      const length=span-i;
      const coords=[[10+i,6,1,4],[5-i,6,1,4],[6,10+i,4,1],[6,5-i,4,1]][n];
      const [x,z,w,d]=coords;
      out.push(cube(x,y+i,z,w,Math.min(2,length),d,i%2?'sprout':'lime'));
    }
    return out;
  });
  const pineapple_base=[cube(6,0,6,4,4,4,'sprout'),...rosette(0,6)];
  const pineapple_fruit=[
    cube(5,4,5,6,7,6,'husk'),cube(7,11,7,2,5,2,'sprout'),
    cube(5,11,7,2,2,2,'lime'),cube(4,13,7,2,1,2,'sprout'),
    cube(9,11,7,2,2,2,'lime'),cube(10,13,7,2,1,2,'sprout'),
    cube(7,11,5,2,2,2,'lime'),cube(7,13,4,2,1,2,'sprout'),
    cube(7,11,9,2,2,2,'lime'),cube(7,13,10,2,1,2,'sprout'),
  ];
  const sunflower_stem=[cube(7,0,7,2,16,2,'sprout'),
    cube(4,4,6,3,1,4,'lime'),cube(2,5,6,3,1,4,'sprout'),cube(1,6,7,2,1,2,'lime'),
    cube(9,9,6,3,1,4,'sprout'),cube(11,10,6,3,1,4,'lime'),cube(13,11,7,2,1,2,'lime')];
  const giant_sunflower=[
    cube(7,0,7,2,8,2,'sprout'),cube(5,5,9,6,6,2,'disk'),
    cube(4,4,9,8,1,1,'husk'),cube(4,11,9,8,1,1,'husk'),
    cube(4,5,9,1,6,1,'husk'),cube(11,5,9,1,6,1,'husk'),
  ];
  for(const a of [1,12]){
    giant_sunflower.push(cube(a,6,9,3,4,1,'pollen'),cube(6,a,9,4,3,1,'pollen'));
  }
  for(const x of [2,12])for(const y of [2,12]){
    giant_sunflower.push(cube(x,y,9,2,2,1,'pollen'),cube(x===2?3:11,y===2?3:11,8,2,2,1,'pollen'));
  }
  const barrel_cactus=[cube(4,0,4,8,11,8,'cactus'),
    cube(5,1,2,6,9,2,'cactus'),cube(5,1,12,6,9,2,'cactus'),
    cube(2,1,5,2,9,6,'cactus'),cube(12,1,5,2,9,6,'cactus'),
    cube(5,11,5,6,1,6,'lime'),cube(7,12,7,2,2,2,'pollen')];
  for(const x of [5,9])barrel_cactus.push(cube(x,12,7,2,2,2,'blossom'),cube(7,12,x,2,2,2,'blossom'));
  return {pineapple_base,pineapple_fruit,sunflower_stem,giant_sunflower,barrel_cactus};
}
