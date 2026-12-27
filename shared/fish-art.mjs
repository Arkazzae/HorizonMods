// Angler hand models and the bite frames in Better Perspective share these silhouettes.
export function fishDrawings(section,recolor){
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
}
