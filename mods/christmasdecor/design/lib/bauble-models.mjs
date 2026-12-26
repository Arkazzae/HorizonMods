// The glass follows the two diameters already used in the village.
// A single atlas holds the front, the top, the bottom and the brass fitting.
const colours = [
  ['red', 'Czerwona', '5c1221 891827 b3212b d82b2c f44132 ff7551 ffa07a fff0cd'],
  ['gold', 'Złota', '8a3816 b85a12 df7c13 f49f1e ffc137 ffda62 ffe999 fffbe1'],
  ['green', 'Zielona', '073436 095142 0e704b 159952 2bb962 65da85 a0f1a0 efffd8'],
  ['blue', 'Niebieska', '12265f 193989 2055b6 2c77de 4399f6 76c7ff a4e5ff efffff'],
  ['purple', 'Fioletowa', '35154e 542174 76309b 9843c0 b65be1 d28ef2 edb7ff fff3ff'],
  ['silver', 'Srebrna', '465571 617493 8394af a5b6cc c4d4e5 dceaf8 ecf8ff ffffff'],
];
const large = `
1234444321 344443
2345555442 455544
3457754443 454444
4576543333 444434
4564433332 433333
3443333322 333232
3333322221 111111
2322222111 112211
1211111121 122211
0110001110 111111
aabbaa9888 111011
bcccba9998 110011
cabaa98888 bccbaa
acba998888 abba99
9988888888 988888
8888888888 888888
`;
const small = `
234442 3443 1121 ba
347543 4544 1221 cb
375433 4433 1110 ab
443322 3332 1011 99
232212 2111 1110 98
111011 1101 1110 88
bcaa9988 34443321
ab998888 45444332
99888888 34433222
88888888 23332211
23444221 12321111
34754332 23444221
37543322 34754332
44332221 37543322
23221211 44332221
11101110 23221211
`;

// Stepped shoulders and clipped corners. UVs continue around each step.
function glass(box, diameter, bottom, steps) {
  const edge=8-diameter/2;
  return steps.flatMap(([offset,height,width,cut])=>{
    const margin=(diameter-width)/2, middle=width-2*cut;
    const v=diameter-offset-height;
    function slice(x,z,w,d){
      const top=offset+height===diameter ? [diameter,0] : [x,z];
      const under=offset===0 ? (diameter===10?[10,6]:[10,0]) : [x,z];
      return box(edge+x,bottom+offset,edge+z,w,height,d,[x,v],top,[z,v],under);
    }
    const parts=[slice(margin,margin+cut,width,middle)];
    if(cut) for(const z of [margin,margin+width-cut]) parts.push(slice(margin+cut,z,middle,cut));
    return parts;
  });
}
export function baubles(box, emit) {
  const big=[
    ...glass(box,10,2,[[0,1,6,0],[1,1,8,1],[2,6,10,2],[8,1,8,1],[9,1,6,0]]),
    box(6,12,6,4,1,4,[0,12],[0,10]),
    ...[6.5,8.5].map(x=>box(x,13,7.5,1,2,1,[1,11])),
    box(6.5,15,7.5,3,1,1,[0,10]),
  ];
  const little=[
    ...glass(box,6,7,[[0,1,4,0],[1,4,6,1],[5,1,4,0]]),
    box(7,13,7,2,1,2,[0,7],[0,6]),
    ...[7,8.5].map(x=>box(x,14,7.75,.5,1.5,.5,[14,0])),
    box(7,15.5,7.75,2,.5,.5,[0,6]),
  ];
  for(const [key,name,tones] of colours) {
    const ramp=tones+' 613516 9d591c d38721 f7bc3e ffe28a';
    const palette=Object.fromEntries(ramp.split(' ').map((hex,i)=>[i.toString(16),'#'+hex]));
    for(const [size,title,grid,parts] of [['large','Duża',large,big],['small','Mała',small,little]]) {
      emit(size+'_'+key,title+' bombka',grid,parts,.23,palette,'bauble_',{colour:name,swatch:palette[4],size});
    }
  }
}
