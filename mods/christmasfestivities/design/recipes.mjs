// One use of a station produces a serving. Dates are the only new crop.
export const stations=[
  {id:'table',name:'Stół kuchenny',size:'1 × 1',action:'Ulep pierogi',
    hint:'Pokrój ziemniaka, nałóż farsz i zlep brzegi ciasta.',
    recipes:[
      {id:'pierogi',ingredients:['2 × pszenica','1 × pieczony ziemniak','1 × jajko'],source:'Zbierz pszenicę i ziemniaki z pola. Upiecz ziemniaka w piecu i dodaj jajko od kury.'},
    ]},
  {id:'oven',name:'Piec chlebowy',size:'1 × 1',action:'Upiecz',
    hint:'Wsuń blachę do pieca. Ciasto wyrośnie i zarumieni się w cieple żaru.',
    recipes:[
      {id:'gingerbread_cookie',ingredients:['2 × pszenica','1 × butelka miodu','1 × cukier'],source:'Zbierz miód z pełnego ula do butelki. Cukier zrób z trzciny cukrowej.'},
      {id:'honeyberry_bun',ingredients:['2 × pszenica','1 × słodkie jagody','1 × butelka miodu'],source:'Zbierz słodkie jagody z krzewu w tajdze. Miód z ula posłuży do glazury.'},
      {id:'bread',ingredients:['3 × pszenica'],source:'Zbierz dojrzałą pszenicę z pola. Chleb nadal możesz zrobić na zwykłym stole rzemieślniczym.'},
    ]},
  {id:'stove',name:'Kuchenka z garnkiem',size:'1 × 1',action:'Ugotuj',
    hint:'Zamieszaj w garnku i nabierz porcję do naczynia.',
    recipes:[
      {id:'borscht',ingredients:['3 × burak','1 × marchew','1 × miska'],source:'Zbierz warzywa na farmie. Miskę zrób z trzech desek.'},
      {id:'hot_cocoa',ingredients:['1 × ziarna kakaowe','1 × wiadro mleka','1 × cukier'],source:'Kakao rośnie na pniach w dżungli. Wydoj krowę i dodaj cukier z trzciny.'},
      {id:'dried_fruit_compote',ingredients:['1 × jabłko','1 × daktyle lub słodkie jagody','1 × butelka wody'],source:'Zbierz jabłko z liści dębu. Do kompotu pasują też słodkie jagody, jeśli nie masz jeszcze palmy.'},
    ]},
  {id:'palm',name:'Palma daktylowa',size:'7 bloków wysokości',action:'Zbierz kiść',
    hint:'Zerwij dojrzałą kiść. Kolejna wyrośnie na tym samym drzewie.',
    recipes:[
      {id:'dates',ingredients:['2–4 daktyle z kiści'],source:'Szukaj palm na piasku przy wodzie na pustyni. Posadź jeden daktyl w takich samych warunkach, żeby wyhodować własną palmę.'},
    ]},
];
