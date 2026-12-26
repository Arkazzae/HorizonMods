// All eight sections sample the same continuous ring. Small groups of
// berries are painted on it. The last three boxes form a removable bow.
const branches=`
2333433333343332
2333443333443332
2322333423232232
233bc22222344332
233ab21111223432
2233233444323bc2
233322ddcc222ab2
234321cbbd223332
233221aabb224332
232321aabb222332
2233212222123332
23bc3222222bc332
23ab2233322ab332
2233443223443322
2222332323232222
1111111111111111
`;
const palette={
  1:'#143e2c',2:'#1a5236',3:'#266843',4:'#388050',
  a:'#821b20',b:'#b92828',c:'#dc3930',d:'#f25540',
};
export function wreath(box,emit){
  function sprig(x,y,w,h){
    const block=box(x,y,0,w,h,3,[x,16-y-h],[0,0],[0,0],[0,13]);
    block.faces.west.uv=block.faces.east.uv=[0,13,3,16];
    return block;
  }
  emit('wreath','Prosty wieniec',branches,[
    sprig(4,1,8,2),sprig(4,13,8,2),
    sprig(1,5,3,6),sprig(12,5,3,6),
    ...[2,10].flatMap(x=>[sprig(x,3,4,2),sprig(x,11,4,2)]),
    box(5,1,3,2,3,1,[6,6],[6,6],[6,6]),
    box(9,1,3,2,3,1,[6,6,true],[6,6],[6,6]),
    box(7,1.5,3,2,2,2,[6,7],[6,6],[6,7]),
  ],.13,palette,'simple_');
}
