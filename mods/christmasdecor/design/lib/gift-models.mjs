// A single full block. All six faces share the same 16px wrapping paper.
// 0–5 shade the paper, 6–B shade the two crossing ribbons.
const wrapping = `
555455 9BA9 554555
543344 9AA8 343344
433433 8998 433334
434333 8998 343333
443343 8A98 333433
433332 8998 233332
A99998 9AA8 89999A
A99A98 9AA8 89AA99
999998 8998 899999
877776 8997 677778
322222 7887 222222
433343 8998 333433
443333 8998 343333
433433 8998 333343
333333 7887 333332
222222 6776 222222
`;

const variants = [
  ['cranberry', 'Żurawinowy', '681520 87202a a5252a b82d30 c93735 e24c3d 86431a ae601f d3892c f3ac38 ffce55 ffe28a'],
  ['fir', 'Świerkowy', '0b2a25 123d30 1b503b 226046 2e7151 458859 836345 ac895d caac7b e7cea2 f9e5bc fff6da'],
  ['frost', 'Lodowy', '15243b 203856 2a4d75 336595 417eab 659bc2 496281 6685a1 90adc7 b7d6e5 dcf1f2 f4ffff'],
  ['vanilla', 'Kremowy', '8e6545 af8761 caa67c dec196 eed6ae ffebc8 691923 8f1e28 ab2830 c93636 e04c42 f17258'],
  ['plum', 'Śliwkowy', '2e1b31 462440 5a2e54 713862 874675 a45d86 84411e a95d25 c48336 e6a74e f7ca70 ffe499'],
  ['ginger', 'Piernikowy', '704023 8d5229 a76837 be7e43 d29251 eba965 102e26 164534 215e41 2e774c 41945d 69af73'],
];

// The lid rests behind the open box. Cut the lining and the folded
// tissue from the paper and ribbon swatches on the same 16px skin.
function openBox(box) {
  function lining(x,y,z,w,h,d,uv){
    const part=box(x,y,z,w,h,d,[0,0]);
    for(const face of Object.values(part.faces))face.uv=uv;
    return part;
  }
  return [
    lining(3,0,5,10,1,10,[0,10,6,16]),
    ...[2,13].map(x=>box(x,0,4,1,8,12,[x,8],[x,2],[2,8])),
    ...[4,15].map(z=>box(3,0,z,10,8,1,[3,8],[3,0],[1,8])),
    lining(3,1,5,10,4,4,[6,0,10,5]),
    lining(5,1,9,8,3,6,[6,10,10,15]),
    lining(8,5,6,4,2,4,[6,0,10,4]),
    box(1,0,1,14,13,2,[1,1],[1,0],[0,1]),
  ];
}

export function gifts(box, emit) {
  const opened=openBox(box);
  for (const [key, name, tones] of variants) {
    const colours = Object.fromEntries(tones.split(' ').map((hex,i)=>['0123456789AB'[i],'#'+hex]));
    emit(key, name, wrapping, [box(0,0,0,16,16,16,[0,0])], .41, colours, 'gift_', {opened});
  }
}
