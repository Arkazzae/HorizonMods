// The candles of the game. Their flame is a particle that sits on the wick.
const wick=(x,y,z,texture,lit)=>[45,-45].map(angle=>{
  const face={texture,uv:[0,5,1,6]};
  return {from:[x-.5,y,z],to:[x+.5,y+1,z],shade:false,rotation:{origin:[x,y,z],axis:'y',angle},
    ...(lit?{light_emission:15}:{}),faces:{north:face,south:face}};
});
/** A candle around the axis at x and z. The texture is good for eight pixels of wax. */
export function candle(x,y,z,height,kind,lit){
  if(height>8)throw Error('A candle is at most 8 pixels high');
  const texture='minecraft:block/'+kind+(lit?'_lit':'');
  const wax={texture,uv:[0,8,2,8+height]};
  return [
    {from:[x-1,y,z-1],to:[x+1,y+height,z+1],faces:{north:wax,south:wax,east:wax,west:wax,
      up:{texture,uv:[0,6,2,8]},down:{texture,uv:[0,14,2,16]}}},
    ...wick(x,y+height,z,texture,lit),
  ];
}
