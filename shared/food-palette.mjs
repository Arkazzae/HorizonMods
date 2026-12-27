// Pixel cross-sections define the silhouette, surface detail and palette of
// each original sculpture. Deeper layers follow the distance to its edge.
const colors={
  k:'301e24',b:'5d3426',c:'904c2d',d:'ba6c39',e:'d6914e',f:'eeb974',w:'fff1ce',W:'fffbea',
  r:'8c2734',R:'c63a42',s:'e65950',S:'ff8466',p:'f5a19a',P:'ffd2b5',m:'b75661',
  o:'bc5212',O:'ed7716',a:'ff9a29',y:'f7bd33',Y:'ffe46c',z:'fff6a1',
  g:'294b2a',G:'4c842e',l:'79a73c',L:'aad353',h:'b2a147',n:'81713d',N:'594831',
  t:'275353',T:'479288',v:'77bbaa',V:'a9e4dc',u:'455272',U:'7b93b0',i:'b2c6d6',I:'dfebf6',
  j:'4a2653',J:'76357a',q:'a762b1',Q:'d78cd6',x:'fabfee',X:'935df2',B:'4777de',A:'6cd5ff',
};
export const artPalette=Object.fromEntries(Object.entries(colors).map(([k,v])=>[k,'#'+v]));
