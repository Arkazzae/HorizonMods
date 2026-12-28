import {sweets} from './food/harvest.mjs';
// Each ingredient has a source. Intermediate foods link to their own
// station so a player can follow a recipe all the way back to gathering.
const pantry={
  mint:['Mięta','Zbierz listki dzikiej mięty przy brzegu rzeki.'],
  giant_sunflower:['Olbrzymi słonecznik','Zbierz kwiat z dojrzałego słonecznika na równinie.'],
  barrel_cactus:['Kaktus beczkowaty','Zbierz na pustyni niski kaktus z różowym kwiatem.'],
  glass_bottle:['Szklana butelka','Ułóż trzy bloki szkła w kształcie litery V.'],
  wheat:['Pszenica','Zasiej nasiona pszenicy na polu i zbierz dojrzałe kłosy.'],
  potato:['Pieczony ziemniak','Zbierz ziemniaki z pola i upiecz jeden w piecu.'],
  egg:['Jajko','Zbierz jajko zniesione przez kurę.'],
  honey:['Butelka miodu','Użyj szklanej butelki na pełnym ulu z ogniskiem pod spodem.'],
  sugar:['Cukier','Przerób trzcinę cukrową na cukier.'],
  berries:['Słodkie jagody','Zbierz owoce z krzewu w tajdze.'],
  beet:['Burak','Zasiej nasiona buraka na polu i zbierz plon.'],
  carrot:['Marchew','Zbierz marchew z pola w wiosce. Kolejną możesz zasadzić u siebie.'],
  plate:['Drewniany talerz','Ułóż dwie drewniane półpłytki obok siebie. Po zjedzeniu porcji odzyskasz talerz.'],
  bowl:['Miska','Ułóż trzy deski w kształcie litery V na stole rzemieślniczym.'],
  cocoa:['Ziarna kakaowe','Zbierz dojrzałe kakao z pnia drzewa w dżungli.'],
  milk:['Wiadro mleka','Użyj pustego wiadra na krowie. Po gotowaniu odzyskasz wiadro.'],
  apple:['Jabłko','Zbierz jabłko z rozpadających się liści dębu lub ciemnego dębu.'],
  fruit:['Daktyle lub słodkie jagody','Zerwij kiść z palmy albo użyj jagód z tajgi.','dates'],
  water:['Butelka wody','Wytwórz butelki z trzech bloków szkła. Napełnij jedną wodą.'],
  bread:['Chleb','Upiecz chleb z pszenicy lub zrób go na stole rzemieślniczym.','bread'],
  pork:['Pieczona wieprzowina','Upiecz surowy schab w piecu. Przy krojeniu odłóż tłuszcz na smalec.'],
  cookie:['Piernik','Upiecz piernik z miodem w piecu chlebowym.','gingerbread_cookie'],
  syrup:['Butelka syropu','Zagotuj wodę z cukrem w garnku.','syrup_bottle'],
  fish:['Surowy dorsz lub łosoś','Złów rybę zwykłą wędką. Wystarczą trzy patyki i dwie nici.'],
  poppy:['Mak','Zbierz czerwony mak na równinach. W tej recepturze mod wykorzystuje nasiona kwiatu.'],
  potion:['Mikstura odporności na ogień','W statywie alchemicznym dodaj netherową brodawkę do butelki wody, a potem magmowy krem.'],
};
function recipe(id,needs,source,action){
  const ingredients=Object.entries(needs).map(([key,count])=>{
    const [name,how,link]=pantry[key];
    return {key,count,name,how,link};
  });
  return {id,ingredients,source,action};
}
export const stations=[
  {id:'table',name:'Stół kuchenny',size:'1 × 1',recipes:[
    recipe('pierogi',{wheat:2,potato:1,egg:1,plate:1},'Pokrój ziemniaka, nałóż farsz i zlep brzegi ciasta.','Ulep pierogi'),
    recipe('bread_with_dripping',{bread:1,pork:1},'Odetnij kromkę i rozsmaruj na niej tłuszcz z pieczonej wieprzowiny.','Posmaruj chleb'),
    recipe('gingerbread_piece',{cookie:1},'Odłam nóżkę upieczonego piernikowego ludzika.','Odłam kawałek'),
    recipe('honeyberry',{berries:2,honey:1},'Obtocz słodkie jagody w miodzie.','Polej miodem'),
    ...sweets.filter(([, , , ,ingredient])=>ingredient).map(([id,,,,ingredient])=>({
      ...recipe(id,{sugar:1,[ingredient]:1},'Uformuj cztery landrynki z cukru i dodatku, a potem zawiń je w papierki.','Zawiń cukierki'),count:4,
    })),
  ]},
  {id:'oven',name:'Piec chlebowy',size:'1 × 1',action:'Upiecz',recipes:[
    recipe('gingerbread_cookie',{wheat:2,honey:1,sugar:1},'Wytnij ludzika z ciasta miodowego i piecz do zrumienienia.'),
    recipe('honeyberry_bun',{wheat:2,berries:1,honey:1},'Napełnij bułkę jagodami i posmaruj miodem przed pieczeniem.'),
    recipe('bread',{wheat:3},'Uformuj bochenek. Nadal możesz zrobić chleb na zwykłym stole rzemieślniczym.'),
    recipe('poppy_seed_roll',{wheat:2,poppy:1,sugar:1},'Zawiń słodkie nadzienie makowe w ciasto i upiecz roladę.'),
    recipe('carp_feast',{fish:1,potato:1,carrot:1,plate:1},'Piecz rybę z warzywami i podaj na drewnianym półmisku. Z Anglerem możesz użyć karpia lub pstrąga.'),
    recipe('baked_fish',{fish:1},'Piecz rybę na blasze, aż skórka się zrumieni.'),
  ]},
  {id:'stove',name:'Kuchenka z garnkiem',size:'1 × 1',action:'Ugotuj',recipes:[
    recipe('burbot_soup',{fish:1,carrot:1,milk:1,bowl:1},'Zagotuj rybę z marchewką i mlekiem. Z Anglerem możesz użyć miętusa albo zębacza.'),
    recipe('borscht',{beet:3,carrot:1,bowl:1},'Ugotuj wywar z warzyw i nabierz porcję do miski.'),
    recipe('hot_cocoa',{cocoa:1,milk:1,sugar:1},'Podgrzej mleko, wmieszaj kakao i dosłódź.'),
    recipe('dried_fruit_compote',{apple:1,fruit:1,water:1},'Gotuj owoce w wodzie. Słodkie jagody zastępują daktyle.'),
    recipe('syrup_bottle',{sugar:2,water:1},'Odparuj część wody i przelej gęsty syrop do tej samej butelki.'),
    recipe('gummies',{berries:1,sugar:1,honey:1},'Zagotuj jagody z miodem i cukrem. Przelej do foremek i ostudź.'),
    recipe('sulfur_tea',{potion:1,honey:1},'Wymieszaj miksturę z miodem. Za efekt odpowiada alchemia z Netheru.','Zaparz napar'),
    recipe('syrup_pancakes',{wheat:1,egg:1,milk:1,syrup:1,plate:1},'Usmaż naleśniki na płycie i polej syropem.','Usmaż naleśniki'),
  ]},
  {id:'palm',outdoor:true,name:'Palma daktylowa',size:'8 bloków wysokości',action:'Zbierz kiść',recipes:[
    {id:'dates',ingredients:[],source:'Zerwij kiść z palmy na piasku przy wodzie na pustyni. Daje 2–4 daktyle i z czasem odrasta.'},
  ]},
  {id:'garden',outdoor:true,name:'Uprawy',recipes:[
    {id:'pineapple',name:'Ananas',size:'1 × 1',ingredients:[],action:'Zbierz ananasy',
      source:'Zasadź ananasa na zaoranej ziemi. Dojrzała roślina daje dwa owoce. Zachowaj jeden do ponownego sadzenia.'},
    {...recipe('sunflower_seeds',{giant_sunflower:1},'Z jednego kwiatu uzyskasz cztery pestki. Zasadź pestkę na zaoranej ziemi lub zjedz ją.','Zbierz słonecznik'),
      size:'2 bloki wysokości',count:4,name:'Słonecznik'},
    {...recipe('cactus_juice',{barrel_cactus:1,glass_bottle:1},'Połącz kaktus z butelką na stole rzemieślniczym. Sok daje 30 s odporności na ogień.','Zbierz kaktus'),
      size:'1 × 1',name:'Kaktus'},
  ]},
];
export const gathering={apple:pantry.apple[1],everlasting_candy:'Znajdź w skrzyni w fabryce cukierków. Po zjedzeniu wraca do ręki. Kolejne użycie po 20 s.'};
export const stationFor=id=>stations.find(s=>s.recipes.some(r=>r.id===id));
