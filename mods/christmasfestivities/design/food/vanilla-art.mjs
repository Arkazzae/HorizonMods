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
export const drawings={};
const section=(id,radius,inside,rows)=>{
  const width=Math.max(...rows.map(r=>r.length));
  drawings[id]={radius,inside,rows:rows.map(r=>r.padEnd(width,'.'))};
};
const recolor=(rows,key)=>rows.map(row=>[...row].map(c=>key[c]??c).join(''));
const goldApple=[
  '.....bb..LLL','......b.Llg','..ooo.bgoo','.oyYYooyyyo','oyzzYyyyyayo',
  'oYzyyyyyyayc','oyyyyyyaayac','oyyyyyaaaaoc','.oyyaaaaaoo','.oaaaaaoooc','..occoocco',
];
section('golden_apple',5,'z',goldApple);
section('enchanted_golden_apple',5,'z',recolor(goldApple,{c:'J',o:'q',a:'O',L:'x',g:'X'}));
section('melon_slice',2,'S',[
  '.....ssss','...ssSSSSss','..sSSRssRRRs','.sRkRssRkRsRs','sRsRRkRsRRRkRs',
  'wssRRRRRRRRRsw','LwwssRRRRsswwL','.glwwwwwwwwlg','..gglLLLllgg','....gggggg',
]);
section('sweet_berries',3,'S',[
  '......g...gl','..LLlg..gllG','...glGggGG','..rRRrrgRRr','.rsSRRrrsRRr','.rRRRrrRRRrr',
  '..rrrsSRrrr','...rRRRRr','...rRRRrr','....rrrr',
]);
section('glow_berries',3,'Y',[
  '...ll..G','..lgGggGll','....ggG..l','..ggG.g','..oya.ggg','..Yza..oyy','..yao..Yza',
  '....go.yao','...ayyo','...Yzza','...yaao','....oo',
]);
section('chorus_fruit',4,'x',[
  '....Ww','....wi..ji','...jJJjjJi','..jqqqJqjj','ijqQQqJQqJj','ijQQqJJqqJj',
  '.jqqJjJqJJj','..jJjqQqJj','..jjqQQqjj','...jqqqJj','....jJJj','.....jj',
]);
const carrot=[
  '...l..LL..G','..lG..lG.Gl','...lG.GGgG','....gGggg','...oaaaaao','..oaYaOOaOo',
  '..oaaOoOOOo','..oaaOOOOoo','...oaooOOo','...oaOOOoo','....oaOOo','....oOoo','.....oOo','.....oo',
];
section('carrot',4,'a',carrot);
section('golden_carrot',4,'z',recolor(carrot,{o:'d',O:'y',a:'Y',Y:'z',G:'h',l:'y',L:'z',g:'o'}));
section('beetroot',4,'s',[
  '.lL..g..ll','..lG.G.Gl','...gGGg','....rrr','..rRsssRr','.rRspsRRRr','rRssRRRRRrr',
  'rRRRRRrsrrr','.rRRRRrrrr','..rrrrrrr','....rrr','.....rr','....rr',
]);
const potato=[
  '....ccccc','..cceeeffc','.cefffeeeec','ceffedeeceec','ceecdeeeeedc','ceeeeededddc','.cddeeddddc','..ccddddcc','....cccc',
];
section('potato',4,'f',potato);
section('poisonous_potato',4,'h',[
  '....nnncc','..nnhLLhfc','.nhLLllheec','nLllGGheceec','nllGheeeehhc','nhhehedehlln','.nddeedhGln','..ccddhhnn','....ccnn',
]);
section('baked_potato',4,'w',[
  '...ccbbbbb','..cdffwwwcb','.cdfwwfffwdb','cdffwYYfffdb','cdfffYYffedb','cdefeffedccb','.cddddddcbb','..cccccbbb','....bbbb',
]);
section('dried_kelp',1,'G',[
  'ggggg..gggg','gGlGlgggGng','gGgGnGGlGGg','gngglGGgGng','ggGgGglgnGg','gnGlggGgggg',
  'gGGnGGGglGg','gggGlgGnGng','glGggGgggGg','gGgnGgGlgGg','gglGggnGggg','gggg..ggggg',
]);
function meat(id,rows,depth){
  section(id,depth,'p',recolor(rows,{a:'r',v:'m',h:'R',f:'s',l:'p',W:'P'}));
  section('cooked_'+id,depth,'e',recolor(rows,{a:'b',v:'c',h:'d',f:'e',l:'f',P:'w',w:'f'}));
}
meat('beef',[
  '.....aaaaaa','...aallfhhha','..alffvhfhvha','.alffvhfhvhhva','.ahfvhfhvhhhha','aahvhhhvhlhhha',
  'ahvhhhvhlhhhva','afhhhvhllhhva','ahhhvhlhhvaa','.avhhllvaa','..aaaaaa',
],3);
meat('porkchop',[
  '...aaaaa','..aWWPWWaa','.aWlffflPWa','.aWfhvhhfPWa','aWlfvhvhhlPWa','aPfhvhhvhhfWa',
  'aPhhvhvhhhlWa','aPfhvhhhlPWaa','.aPfhhlPWaa','..aaWWaaa','....aa',
],3);
meat('mutton',[
  '....aaaaa','..aallllfa','.alfhhvhfla','alfhhvhhfla','afhhWWWhhfa','afhvWlWhfva','avhhWWWhva',
  '.avhhhvaa','..avhva','..aPla','.aWPa','.aaa',
],3);
meat('chicken',[
  '.....aaaaa','...aaffllla','..alffhhhffa','.alffhhvhhhla','.afhvhvhvhhfa','ahfhvhhvhhvva',
  'afhhvhhhvvaa','ahhhvhvvaa','.avhhvaa','..avva','..aWWa','aaWWa','aWPPa','.aaa',
],4);
meat('rabbit',[
  '.aa......aa','aWWa....aWWa','.aWaaaaaaWa','..alfllflfa','..afhhvhhfa','.afhhvhvhfva',
  '.avhfhhfhvva','..avhhhhhva','...avvhvva','..aWaaawWa','.aWWa..aWWa','..aa....aa',
],3);
section('rotten_flesh',2,'n',[
  '......bb..bb','....bbcdbbcb','...bnhnddcb','..bcndcgdcb','..bchdngcb','.bcdnhhbcb',
  'bnhdncbbcb','bhdcgb..b','bdccnb','bcbbb','.b',
]);
section('spider_eye',4,'s',[
  '....kkk','..kkrrRkk','.krRsssRrk','krRswwskkrk','kRsswsrkkRk',
  'kRsssRrkkRk','krRRRrrkrkk','.krRrrrrkk','..kkrrrkk','....kkk',
]);
function fish(id,rows,inside){
  section(id,2,inside,rows);
  section('cooked_'+id,2,inside,recolor(rows,{t:'b',T:'c',u:'c',v:'d',V:'f',s:'e',R:'d',r:'c',p:'f',i:'w',n:'c',h:'d',f:'e',N:'b'}));
}
fish('cod',[
  '.....nnn','....nhnhn....n','..nnhhhhnnn.nn','.nhhhhhfhfhnhn',
  'nhkfhfnhhhhfhn','nffhhnnhfffnhn','.nffwwwwffn.nn','..nnnnnnnn...n','......nn',
],'w');
fish('salmon',[
  '......ttT','....rrRtrr....t','..ttRRRsRRrr.tt','.tTTssrssRsrtTt',
  'tVksRsrrssRRtTt','tTpsprssppsrttt','.ttippppwirr.tt','...tttrrtt....t','......tt',
],'p');
section('tropical_fish',2,'a',[
  '.....oooa','....oaaaoo','..ooaWkoWao..o','.oaaoWkoWao.oo','oaaoWWkoWaaoao',
  'oakaoWkoWWoaao','oaaaoWkoWao.oo','.ooaWWkoWo...o','...oooooo','.....oo',
]);
section('pufferfish',4,'y',[
  '...o..o..o','...ooyyooo','..oaYYyyyao','ooayyyoyyaoo','.oykYyyykyyoo',
  '.oaoyyYyyoao','ooaawwwwaaao','.owwVTTwwwwo','..owwwwwwwo','..oaooaooao','..o...o..o',
]);
section('cookie',1,'e',[
  '...ccccc','..ceeffec','.cebbfeefc','ceefeeebbec','ceeeeeeeeec',
  'cfebbebeedc','cdeeeeebbdc','cdebbeeeedc','.cdeedbeddc','..ccdddcc','....ccc',
]);
section('pumpkin_pie',3,'a',[
  '....cccccc','..ccffeeefcc','.cefaaOOaaefc','cfeaaOaOOOaefc','ceaaaOOOaOOaec',
  'cfaaOOaaaOOOfc','cdeeeffffeeedc','.cdccddddccdc','..cddddddddc','...cccccccc',
]);
section('cake',7,'w',[
  '...wwrwwwRww','..wRwwwrwwwwW','.wwwrwwwwwrwwW','wwwwwwwwwwwwww','wWwwwwwwwWwwwW',
  'wwddwwwddwwwdd','dddddwwdddwwdd','ddcdddddddddcd','wwwwwwwwwwwwww','cccccccccccccc',
]);
const bowls={
  mushroom_stew:['c','d','w'],beetroot_soup:['r','R','p'],rabbit_stew:['d','e','O'],suspicious_stew:['g','G','q'],
};
for(const [id,[dark,soup,bit]] of Object.entries(bowls)){
  section(id,5,'w',recolor([
    '...eeeeeeee','..efddddddfe','.eyyyQyyyQyye','eyyQyyllyyyQye','ceyyyyyyyyyyec',
    'cceeeeeeeeeecc','.bcccdddddccb','..bbccccccbb','...bbbbbbbb',
  ],{d:dark,y:soup,Q:bit}));
}
for(const [id,drink] of Object.entries({honey_bottle:'a',potion:'B',ominous_bottle:'J'})){
  section(id,4,'w',recolor([
    '....cccc','...iIiiUi','....ViVU','....ViVU','...VIViVU','..VIWBBBiU','.VIBBBBBBBU','VIWBBBBBBBBU',
    'VIBBBBBBBBBU','VIBBBBBBBBBU','.ViBBBBBBBU','..ViBBBBiU','...UUUUUU',
  ],{B:drink,V:id==='ominous_bottle'?'u':'V'}));
}
section('milk_bucket',5,'W',[
  '..uuuuuuuuuu','.uiIWWWWWWIiu','uiWWWWWWWWWWiu','uiiIIIIIIIIiiu','uUuiiiiiiiuUUu',
  '.uUuuuuuuuuUu','.uUIUUUiiUUUu','.uUIiUUUiUUUu','..uIiUUUUUUu','..uUiUUUUUUu','...uuuuuuuu',
]);
