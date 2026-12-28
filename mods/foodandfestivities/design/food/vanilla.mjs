// Item IDs correspond to the 26.4.1 consumables. Cake is eaten in place.
export const vanillaGroups=['Owoce','Warzywa','Mięso','Pieczone','Ryby','Posiłki','Napoje'];
const groups=[
  [
    ['apple','Jabłko','Zbierz jabłko z liści dębu lub ciemnego dębu.'],
    ['golden_apple','Złote jabłko','Otocz jabłko ośmioma sztabkami złota.'],
    ['enchanted_golden_apple','Zaklęte złote jabłko','Szukaj w skrzyniach ze skarbami, np. w pradawnym mieście.'],
    ['melon_slice','Kawałek arbuza','Rozbij dojrzałego arbuza.'],
    ['sweet_berries','Słodkie jagody','Zbierz dojrzałe owoce z krzewu w tajdze.'],
    ['glow_berries','Świecące jagody','Zerwij owoce z pnączy w bujnej jaskini.'],
    ['chorus_fruit','Owoc refrenusu','Zbierz owoce z roślin refrenusu na zewnętrznych wyspach Endu.'],
  ],[
    ['carrot','Marchew','Zbierz marchew z pola w wiosce.'],
    ['golden_carrot','Złota marchew','Otocz marchew ośmioma samorodkami złota.'],
    ['potato','Ziemniak','Zbierz ziemniaki z pola.'],
    ['baked_potato','Pieczony ziemniak','Upiecz ziemniaka w piecu lub na ognisku.'],
    ['poisonous_potato','Trujący ziemniak','Czasem wypada przy zbiorze ziemniaków. Może zatruć postać.'],
    ['beetroot','Burak','Zasiej nasiona buraka na polu i zbierz plon.'],
    ['dried_kelp','Suszone wodorosty','Wysusz wodorosty w piecu.'],
  ],[
    ['beef','Surowa wołowina','Zdobądź surową wołowinę z krowy.'],
    ['porkchop','Surowy schab','Zdobądź surowy schab ze świni.'],
    ['mutton','Surowa baranina','Zdobądź surową baraninę z owcy.'],
    ['chicken','Surowy kurczak','Mięso z kury. Zjedzone na surowo może wywołać głód.'],
    ['rabbit','Surowy królik','Zdobądź mięso z królika.'],
    ['rotten_flesh','Zgniłe mięso','Wypada z zombie. Może wywołać głód.'],
    ['spider_eye','Oko pająka','Wypada z pająków. Zatruwa postać.'],
  ],[
    ['cooked_beef','Stek','Upiecz surową wołowinę.'],
    ['cooked_porkchop','Pieczony schab','Upiecz surowy schab.'],
    ['cooked_mutton','Pieczona baranina','Upiecz surową baraninę.'],
    ['cooked_chicken','Pieczony kurczak','Upiecz surowego kurczaka.'],
    ['cooked_rabbit','Pieczony królik','Upiecz surowe mięso królika.'],
  ],[
    ['cod','Surowy dorsz','Złów dorsza zwykłą wędką.'],
    ['cooked_cod','Pieczony dorsz','Upiecz złowionego dorsza.'],
    ['salmon','Surowy łosoś','Złów łososia zwykłą wędką.'],
    ['cooked_salmon','Pieczony łosoś','Upiecz złowionego łososia.'],
    ['tropical_fish','Tropikalna ryba','Złów tropikalną rybę wędką.'],
    ['pufferfish','Rozdymka','Złów rozdymkę wędką. Zjedzenie jej zatruwa postać.'],
  ],[
    ['bread','Chleb','Ułóż trzy porcje pszenicy w jednym rzędzie.'],
    ['cookie','Ciastko','Umieść ziarna kakaowe między dwiema porcjami pszenicy.'],
    ['pumpkin_pie','Ciasto dyniowe','Połącz dynię, cukier i jajko.'],
    ['cake','Tort','Trzy wiadra mleka, dwa cukry, jajko i trzy porcje pszenicy. Postaw tort i zjedz go w siedmiu kawałkach.','cake'],
    ['mushroom_stew','Zupa grzybowa','Połącz czerwony i brązowy grzyb z miską.','bowl'],
    ['beetroot_soup','Zupa buraczkowa','Połącz sześć buraków z miską.','bowl'],
    ['rabbit_stew','Potrawka z królika','Do miski dodaj pieczone mięso królika, marchew, pieczonego ziemniaka i grzyb.','bowl'],
    ['suspicious_stew','Podejrzana potrawka','Dodaj kwiat do składników zupy grzybowej. Od kwiatu zależy efekt.','bowl'],
  ],[
    ['honey_bottle','Butelka miodu','Napełnij butelkę przy pełnym ulu.','bottle'],
    ['milk_bucket','Wiadro mleka','Użyj pustego wiadra na krowie.','bucket'],
    ['potion','Mikstura','Napełnij butelkę wodą i użyj statywu alchemicznego. Wspólna animacja mikstur do picia.','bottle'],
    ['ominous_bottle','Złowieszcza butelka','Pokonaj kapitana patrolu poza najazdem lub poszukaj nagrody w skarbcu.','bottle'],
  ],
];
export const vanilla=groups.flatMap((entries,section)=>entries.map(([id,name,source,style='snack'])=>({
  id,name,source,style,section,part:'mc_'+id,vanilla:true,
  kind:['bowl','bottle','bucket'].includes(style)?'drink':'eat',
  seconds:id==='cake'?4.9:id==='honey_bottle'?2:id==='dried_kelp'?.8:1.6,
})));
