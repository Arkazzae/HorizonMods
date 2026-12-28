import {crops} from './crops.mjs';
// One block per model. The two sunflower halves stack at the stem.
export function garden(cube,tiles){
  const colors={
    turf:['598032','678f3a','739c41','86ac4e'],soil:['66452f','7c573c','926748','ac7e54'],
    lime:['427626','589130','78ad39','99c649'],
    pollen:['f59512','ffae18','ffcd26','ffe14f'],
    disk:['39271b','583521','784226','9b592d'],cactus:['245a32','387c3d','539444','75ad4f'],
    blossom:['a32145','d63456','fa4668','ff9486'],
  };
  for(const [name,ramp] of Object.entries(colors)){
    tiles[name]=Array.from({length:256},(_,i)=>{
      const x=i%16,y=i>>4,noise=Math.floor(Math.abs(Math.sin(i*17.733)*7381))%29;
      let shade=noise<4?0:noise<16?1:noise<26?2:3;
      if(name==='turf')shade=noise<2?0:noise<9?1:noise<27?2:3;
      if(name==='cactus'){
        if((x+1)%4===0&&(y+x)%5===0)return '#ebd37a';
        shade=[1,2,2,0][x%4];
      }
      if(name==='lime')shade=x%3===0?1:noise<8?3:2;
      return '#'+ramp[shade];
    });
  }
  tiles.farmland=tiles.soil.map((pixel,i)=>{
    const row=(i>>4)%4;
    return row===0?'#512f1b':row===1?(i%3?'#875334':'#a0683f'):pixel;
  });
  const barrel_cactus=[cube(4,0,4,8,11,8,'cactus'),
    cube(5,1,2,6,9,2,'cactus'),cube(5,1,12,6,9,2,'cactus'),
    cube(2,1,5,2,9,6,'cactus'),cube(12,1,5,2,9,6,'cactus'),
    cube(5,11,5,6,1,6,'lime'),cube(7,12,7,2,2,2,'pollen')];
  for(const x of [5,9])barrel_cactus.push(cube(x,12,7,2,2,2,'blossom'),cube(7,12,x,2,2,2,'blossom'));
  return {...crops(tiles),barrel_cactus};
}
