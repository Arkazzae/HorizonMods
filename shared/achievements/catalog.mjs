// Every achievement of HorizonMods. One tree in the game, one branch per mod.
//
// a(id, parent, frame, icon, [title pl, title en], [text pl, text en], more)
//   parent  '' hangs the achievement on the branch itself
//   frame   task, goal or challenge, as the game has them
// more:
//   n       earned in n steps, the criteria "1" to "n"
//   each    earned by collecting these items, one criterion per item ID
//   when    criteria for the game's own triggers, so that the mod needs no code
//   needs   other mods that must be installed as well
//   hidden  a secret until earned
//   waits   left out of the build, the content is not on main yet
const a = (id, parent, frame, icon, title, text, more = {}) => ({ id, parent, frame, icon, title, text, ...more });

const on = (trigger, conditions) => ({ trigger: `minecraft:${trigger}`, conditions });
// What the player is: `is({ equipment: … })`.
const is = (predicate) => ({ type: 'minecraft:entity_properties', entity: 'this', predicate });
// One criterion for each item that has to be in the inventory at some time.
const holds = (...items) => Object.fromEntries(items.map((id) => [id, on('inventory_changed', { items: [{ items: id }] })]));

// The album of Angler without the fish that only Deepwild brings, not everyone can catch those.
// A test in Angler compares this list with the species.
const fish = [
  ...['rainbow_trout', 'polar_grayling', 'vendace', 'ice_pike', 'burbot', 'christmas_carp', 'mossback', 'lanternling',
    'vine_catfish', 'gummy_fish', 'iced_crucian', 'silver_herring', 'lightkeeper', 'glass_ray', 'deep_sea_shark',
    'magma_carp', 'scalder', 'sulfur_roach', 'precooked_trout', 'soul_ray', 'void_koi', 'gingerbread_eel',
    'phantom_tuna', 'the_fish_that_remembers', 'greenland_shark', 'wolffish', 'anglerfish', 'glow_fish', 'blind_fish',
  ].map((x) => `angler:${x}`),
  ...['cod', 'salmon', 'tropical_fish', 'pufferfish'].map((x) => `minecraft:${x}`),
];

export const root = a('root', '', 'task', 'minecraft:spruce_sapling',
  ['HorizonMods', 'HorizonMods'],
  ['Świat jest większy, niż go pamiętasz', 'The world is bigger than you remember']);

// `zone` is where the branch grows: high in the crown, low on the trunk or among the roots.
export const mods = [
  {
    id: 'angler', name: 'Angler', zone: 'trunk', list: [
      a('first_catch', '', 'task', 'angler:vendace', ['Bierze!', 'Fish On!'], ['Złów pierwszą rybę do albumu', 'Catch the first fish for your album']),
      a('workbench', 'first_catch', 'task', 'angler:reel', ['Majsterkowicz', 'Tackle Tinkerer'], ['Zamontuj część na stole wędkarskim', 'Fit a part at the Fishing Workbench']),
      a('lava', 'workbench', 'task', 'angler:precooked_trout', ['Od razu usmażona', 'Pre-Cooked'], ['Złów rybę w lawie Netheru', 'Catch a fish in Nether lava']),
      a('void', 'lava', 'goal', 'angler:void_koi', ['Zarzuć w nicość', 'Cast into Nothing'], ['Złów rybę w pustce pod Endem', 'Catch a fish in the void below the End']),
      a('album', 'void', 'challenge', 'angler:album', ['Ichtiolog', 'Ichthyologist'], [`Złów wszystkie ${fish.length} podstawowe gatunki z albumu`, `Catch all ${fish.length} basic species in the album`], { each: fish }),
      a('snapped', 'first_catch', 'task', 'minecraft:string', ['Była ogromna, przysięgam', 'The One That Got Away'], ['Zerwij żyłkę podczas holu', 'Snap your line while reeling']),
      a('record', 'snapped', 'goal', 'angler:board', ['O, taka!', 'This Big'], ['Pobij rekord świata na tablicy rekordów', 'Set a world record on the Fishing Records board']),
      a('full_rod', 'record', 'goal', 'angler:void_rod', ['Wędka marzeń', 'Dream Rod'], ['Zapełnij wszystkie sześć miejsc na części', 'Fill all six upgrade slots of a rod']),
    ],
  },
  {
    id: 'foodandfestivities', name: 'Food & Festivities', zone: 'trunk', list: [
      a('cook', '', 'task', 'foodandfestivities:table', ['Do garów!', 'Kitchen Duty'], ['Przygotuj danie w dowolnej stacji kuchennej', 'Prepare a dish at any kitchen station']),
      a('heart', 'cook', 'task', 'foodandfestivities:honeyberry_bun', ['Rośnie serce', 'Heart-Healthy'], ['Spróbuj 5 różnych potraw i zyskaj serce', 'Try 5 different foods and earn a heart'], { n: 5 }),
      a('borscht', 'heart', 'task', 'foodandfestivities:borscht', ['Jak u babci', 'Just Like Grandma’s'], ['Ugotuj barszcz w garnku', 'Cook borscht in the pot']),
      a('everything', 'borscht', 'challenge', 'foodandfestivities:carp_feast', ['Wszystkiego po trochu', 'One of Everything'], ['Spróbuj 50 różnych potraw', 'Try 50 different foods'], { n: 50 }),
      a('dates', 'cook', 'task', 'foodandfestivities:dates', ['Cierpliwość popłaca', 'Worth the Wait'], ['Zerwij daktyle z palmy', 'Pick dates from a palm'], { when: holds('foodandfestivities:dates') }),
      a('flask', 'dates', 'task', 'foodandfestivities:expedition_flask', ['Na drogę', 'One for the Road'], ['Napełnij termos wyprawowy zupą lub kakao', 'Fill an Expedition Flask with soup or cocoa']),
      a('polar', 'flask', 'goal', 'foodandfestivities:glacier_chowder', ['Kuchnia polarna', 'Polar Cuisine'], ['Zjedz sześć dań z darów lodowych jaskiń', 'Eat six dishes made from ice cave plants'], {
        needs: ['deepwild'],
        each: ['glacier_chowder', 'polar_pierogi', 'echo_blossom_tea', 'frost_bun', 'ice_pancakes', 'polar_sorbet'].map((x) => `foodandfestivities:${x}`),
      }),
    ],
  },
  {
    id: 'furnitureanddecor', name: 'Furniture & Decor', zone: 'trunk', list: [
      a('sit', '', 'task', 'furnitureanddecor:spruce_armchair', ['Nareszcie usiąść', 'Take a Seat'], ['Usiądź na dowolnym meblu', 'Sit down on any piece of furniture']),
      a('fire', 'sit', 'task', 'furnitureanddecor:brick_fireplace', ['Ciepło domowe', 'Hearth and Home'], ['Rozpal kominek', 'Light a fireplace']),
      a('feast', 'fire', 'goal', 'furnitureanddecor:table_feast', ['Siadajcie, bo stygnie', 'Dinner Is Served'], ['Połóż 12 dań na stole wigilijnym', 'Lay 12 dishes on a Christmas dinner table']),
      a('advent', 'feast', 'challenge', 'furnitureanddecor:advent_calendar', ['Do pierwszej gwiazdki', 'Counting the Days'], ['Otwórz wszystkie 24 okienka kalendarza', 'Open all 24 windows of an Advent calendar'], { n: 24 }),
      a('present', 'sit', 'task', 'furnitureanddecor:gift_frost', ['Ktoś tu był przed nami', 'Early Christmas'], ['Znajdź i otwórz prezent ukryty w świecie', 'Find and open a present hidden in the world']),
      a('strand', 'present', 'task', 'furnitureanddecor:strand_bulbs', ['Zawieszone na włosku', 'Hanging by a Thread'], ['Rozwieś lampki na odległość 32 bloków', 'Hang a light strand 32 blocks long']),
      a('trophy', 'strand', 'goal', 'furnitureanddecor:trophy_board', ['Lepiej wisieć niż pływać', 'Off the Hook'], ['Powieś na tablicy rybę złowioną wędką', 'Mount a fish you caught on a trophy board'], { needs: ['angler'] }),
    ],
  },
  {
    id: 'wardrobe', name: 'Wardrobe', zone: 'trunk', list: [
      a('dress', '', 'task', 'wardrobe:bobble_hat', ['Metka jeszcze wisi', 'Fresh Threads'], ['Załóż dowolną część garderoby', 'Put on any piece of clothing']),
      a('seven', 'dress', 'task', 'wardrobe:nordic_sweater', ['Od stóp do głów', 'Head to Toe'], ['Załóż nakrycie głowy i kompletny strój', 'Wear headwear and a complete outfit']),
      a('set', 'seven', 'goal', 'wardrobe:captain_hat', ['Od kompletu', 'Matching Set'], ['Dopasuj nakrycie głowy do stroju', 'Wear matching headwear and an outfit']),
      a('careers', 'set', 'challenge', 'wardrobe:mage_hat', ['Osiem zawodów', 'Eight Careers'], ['Skompletuj stroje ośmiu zawodów', 'Complete the outfits of eight careers'], {
        each: ['fisher', 'forager', 'captain', 'gardener', 'mage', 'mechanic', 'miner', 'ranger'].map((x) => `wardrobe:${x}_hat`),
      }),
      a('disaster', 'dress', 'task', 'wardrobe:reindeer_antlers', ['Kto cię tak ubrał?', 'Fashion Disaster'], ['Połącz strój z nakryciem głowy z innego zestawu', 'Wear an outfit with mismatched headwear']),
      a('fisher', 'disaster', 'goal', 'wardrobe:fisher_hat', ['Wędkarz z żurnala', 'Catch of the Day'], ['Złów rybę w pełnym stroju rybaka', 'Catch a fish in the full fishing outfit'], { needs: ['angler'] }),
    ],
  },
  {
    id: 'trailbound', name: 'Trailbound', zone: 'trunk', list: [
      a('chalk', '', 'task', 'trailbound:white_chalk', ['Tu byłem', 'Was Here'], ['Narysuj coś kredą', 'Draw something with chalk']),
      a('pack', 'chalk', 'task', 'trailbound:traveler_backpack', ['Cały dom na plecach', 'Everything I Own'], ['Załóż plecak', 'Put on a backpack']),
      a('sleep', 'pack', 'task', 'trailbound:fur_sleeping_bag', ['Pod gwiazdami', 'Under the Stars'], ['Prześpij noc w śpiworze', 'Sleep through the night in a sleeping bag']),
      a('return', 'sleep', 'goal', 'trailbound:return_crystal', ['Tam i z powrotem', 'There and Back Again'], ['Wróć do drogowskazu Kryształem Powrotu', 'Return to a signpost with a Return Crystal']),
      a('ten', 'return', 'challenge', 'trailbound:trail_sign_village', ['Wszystkie drogi', 'All Roads'], ['Zapisz 10 drogowskazów w jednym krysztale', 'Save 10 signposts in one crystal'], { n: 10 }),
      a('together', 'chalk', 'task', 'trailbound:red_chalk', ['Praca zbiorowa', 'Group Project'], ['Dorysuj coś do cudzego rysunku', 'Add to someone else’s drawing']),
      a('visit', 'together', 'task', 'trailbound:meeting_crystal', ['Wpadnę na chwilę', 'Dropping By'], ['Odwiedź kogoś dzięki Kryształowi Spotkania', 'Visit someone with a Meeting Crystal']),
    ],
  },
  {
    id: 'voxtrail', name: 'Voxtrail', zone: 'trunk', list: [
      a('talk', '', 'task', 'minecraft:note_block', ['Halo, słychać mnie?', 'Can You Hear Me?'], ['Porozmawiaj z kimś na czacie głosowym', 'Talk to someone over voice chat']),
      a('whisper', 'talk', 'task', 'minecraft:feather', ['Tylko nikomu nie mów', 'Just Between Us'], ['Zaszepcz komuś coś do ucha', 'Whisper to someone close by']),
      a('shout', 'whisper', 'goal', 'minecraft:goat_horn', ['Nie musisz krzyczeć', 'No Need to Shout'], ['Dokrzycz się do kogoś z 60 bloków', 'Make someone hear you from 60 blocks away']),
    ],
  },
  {
    id: 'friendsandfoes', name: 'Friends & Foes', zone: 'crown', list: [
      a('feed', '', 'task', 'friendsandfoes:penguin_spawn_egg', ['Nowi sąsiedzi', 'New Neighbours'], ['Nakarm dowolne nowe zwierzę', 'Feed any of the new animals']),
      a('captain', 'feed', 'task', 'minecraft:spruce_boat', ['Kapitan Pingwin', 'Captain Penguin'], ['Posadź pingwina na dziobie łodzi', 'Seat a penguin on the bow of your boat']),
      a('narwhal', 'captain', 'task', 'friendsandfoes:narwhal_spawn_egg', ['Morski jednorożec', 'Unicorn of the Sea'], ['Przepłyń się na narwalu', 'Ride a narwhal']),
      a('raptor', 'narwhal', 'goal', 'friendsandfoes:raptor_saddle', ['Sprytna bestia', 'Clever Girl'], ['Wychowaj raptora i przejedź się na nim', 'Raise a raptor and ride it']),
      a('pairs', 'raptor', 'challenge', 'friendsandfoes:raptor_egg', ['Arka', 'The Ark'], ['Rozmnóż każdą z dziewięciu par zwierząt', 'Breed all nine kinds of animals'], {
        each: ['penguin', 'seal', 'muskox', 'ptarmigan', 'candle_bee', 'capybara', 'fennec', 'thieving_monkey', 'feathered_raptor'].map((x) => `friendsandfoes:${x}_spawn_egg`),
      }),
      a('monkey', 'feed', 'task', 'minecraft:cocoa_beans', ['Oddawaj!', 'Give It Back'], ['Odkup od małpki skradziony przedmiot', 'Trade a monkey for the item it stole']),
      a('sting', 'monkey', 'task', 'friendsandfoes:scorpion_sting', ['Żądło na pamiątkę', 'Taking the Sting Out'], ['Zablokuj skorpiona i odetnij mu żądło', 'Block a scorpion and shear off its stinger']),
      a('climb', 'sting', 'goal', 'friendsandfoes:centipede_boots', ['Chodzenie po ścianach', 'Up the Wall'], ['Wejdź po ścianie w butach skolopendry', 'Climb a wall in centipede boots']),
    ],
  },
  {
    id: 'snowbound', name: 'Snowbound', zone: 'crown', list: [
      a('sled', '', 'task', 'snowbound:sled', ['Z górki na pazurki', 'All Downhill from Here'], ['Zjedź na sankach 15 bloków w dół', 'Ride a sled 15 blocks downhill']),
      a('husky', 'sled', 'task', 'snowbound:dog_food', ['Dobry piesek', 'Good Dog'], ['Oswój husky', 'Tame a husky']),
      a('team', 'husky', 'goal', 'snowbound:dog_sled', ['Pełny zaprzęg', 'Full Team'], ['Zaprzęgnij cztery husky do sań', 'Hitch four huskies to a dog sled'], { n: 4 }),
      a('coats', 'team', 'challenge', 'snowbound:dog_harness', ['Psia tęcza', 'Every Shade of Husky'], ['Oswój lub wyhoduj husky w siedmiu maściach', 'Raise huskies in all seven coats'], { n: 7 }),
      a('reindeer', 'sled', 'task', 'snowbound:festive_saddle', ['Rudolf na zastępstwie', 'Substitute Rudolph'], ['Osiodłaj renifera', 'Saddle a reindeer']),
      a('whistle', 'reindeer', 'task', 'snowbound:dog_whistle', ['Kierunek: dom', 'Take Me Home'], ['Wróć saniami na gwizdek do miejsca startu', 'Whistle your team back to where you set off']),
    ],
  },
  {
    id: 'toysandgadgets', name: 'Toys & Gadgets', zone: 'crown', list: [
      a('hook', '', 'task', 'toysandgadgets:grappling_hook', ['Zaczepny typ', 'Hooked'], ['Wciągnij się na górę hakiem z liną', 'Reel yourself up with a Grappling Hook']),
      a('glider', 'hook', 'task', 'toysandgadgets:glider', ['Miękkie lądowanie', 'Smooth Landing'], ['Przeleć lotnią 100 bloków', 'Fly 100 blocks with the Glider']),
      a('air', 'glider', 'challenge', 'toysandgadgets:chain_grappling_hook', ['Podłoga to lawa', 'The Floor Is Lava'], ['Pokonaj 300 bloków hakiem i lotnią bez dotykania ziemi', 'Cross 300 blocks by hook and glider without landing']),
      a('bounce', 'hook', 'task', 'toysandgadgets:slime_boots', ['Boing', 'Boing'], ['Spadnij z 30 bloków w butach slime', 'Fall 30 blocks in Slime Boots'], {
        when: {
          fall: on('fall_from_height', {
            player: is({ 'minecraft:equipment': { feet: { items: 'toysandgadgets:slime_boots' } } }),
            distance: { y: { min: 30 } },
          }),
        },
      }),
      a('sonar', 'bounce', 'task', 'toysandgadgets:hand_sonar', ['Pik… pik… pik', 'Ping'], ['Zajrzyj sonarem za ścianę', 'Look through a wall with the Handheld Sonar']),
      a('snowball', 'sonar', 'goal', 'toysandgadgets:snow_launcher', ['Efekt kuli śnieżnej', 'Snowball Effect'], ['Pokonaj potwora samym śnieżkomiotem', 'Defeat a monster with nothing but the Snow Launcher']),
    ],
  },
  {
    id: 'weatherfront', name: 'Weatherfront', zone: 'crown', list: [
      a('cold', '', 'task', 'minecraft:snowball', ['Było wziąć czapkę', 'Should Have Worn a Hat'], ['Zmarznij, aż wskaźnik zrobi się czerwony', 'Get so cold that the gauge turns red']),
      a('dry', 'cold', 'task', 'minecraft:campfire', ['Suszarnia', 'Hung Out to Dry'], ['Przemoknij do nitki i wyschnij przy ogniu', 'Get soaked, then dry off by a fire']),
      a('blizzard', 'dry', 'goal', 'minecraft:powder_snow_bucket', ['Nic nie widzę!', 'Whiteout'], ['Przetrwaj 3 minuty zamieci pod gołym niebem', 'Survive 3 minutes outdoors in a blizzard']),
      a('layers', 'blizzard', 'goal', 'wardrobe:polar_pants', ['Na cebulkę', 'Layer Up'], ['Ubierz się tak ciepło, jak to możliwe', 'Dress as warmly as you can'], { needs: ['wardrobe'] }),
      a('soup', 'cold', 'task', 'foodandfestivities:hot_cocoa', ['Łyk ciepła', 'Liquid Warmth'], ['Rozgrzej się na mrozie napojem z termosu', 'Warm up in the cold with a sip from a flask'], { needs: ['foodandfestivities'] }),
    ],
  },
  {
    id: 'deepwild', name: 'Deepwild', zone: 'roots', list: [
      a('enter', '', 'task', 'minecraft:packed_ice', ['Głębiej niż zwykle', 'Off the Beaten Path'], ['Odkryj dowolną jaskinię z Deepwild', 'Discover any cave of Deepwild'], {
        when: {
          place: on('location', {
            player: is({
              'minecraft:location': {
                biomes: ['minecraft:ice_caves', ...['brood_warrens', 'crystal_caves', 'fern_gardens', 'flooded_caves', 'gravity_caves', 'hot_springs', 'mushroom_halls', 'underground_ocean'].map((x) => `deepwild:${x}`)],
              },
            }),
          }),
        },
      }),
      a('knock', 'enter', 'task', 'deepwild:echo_ice', ['Puk, puk. Kto tam?', 'Knock Knock'], ['Usłysz pustą przestrzeń za lodem echa', 'Hear a hollow behind Echo Ice']),
      a('lurker', 'knock', 'task', 'deepwild:icicle_lurker_spawn_egg', ['Nie patrz w górę', 'Don’t Look Up'], ['Strąć Soplaka śnieżką', 'Knock down an Icicle Lurker with a snowball']),
      a('heart', 'lurker', 'goal', 'deepwild:winter_heart', ['Serce lodowca', 'Heart of the Glacier'], ['Przebij się przez pieczęć i dotknij Serca zimy', 'Break the seal and touch the Winter Heart']),
      a('herbs', 'heart', 'challenge', 'deepwild:echo_blossom', ['Zielnik polarnika', 'Frozen Herbarium'], ['Zbierz dary pięciu lodowych roślin', 'Collect what five ice plants have to give'], {
        when: holds(...['echo_stamen', 'cryo_spores', 'fan_rim', 'mimosa_seeds', 'winter_petal'].map((x) => `deepwild:${x}`)),
      }),
      a('bath', 'enter', 'task', 'deepwild:hot_water_bottle', ['Jeszcze pięć minut', 'Five More Minutes'], ['Wygrzej się w gorącym źródle', 'Soak in a hot spring until you are warm']),
      a('geyser', 'bath', 'task', 'deepwild:geyser', ['Winda parowa', 'Steam Lift'], ['Daj się wyrzucić gejzerowi', 'Let a geyser throw you into the air']),
      a('snatcher', 'geyser', 'goal', 'deepwild:snatcher_fruit', ['Łapy przy sobie', 'Hands Off'], ['Zdobądź owoc Pnączaka', 'Get your hands on a Vine Snatcher’s fruit'], { when: holds('deepwild:snatcher_fruit') }),
      a('bottle', 'enter', 'task', 'deepwild:bottled_lightning', ['Butelkowany na miejscu', 'Bottled at the Source'], ['Napełnij butelkę piorunem z fulgurytu', 'Fill a bottle with lightning from fulgurite']),
      a('statue', 'bottle', 'goal', 'deepwild:sandman_spawn_egg', ['Prosto z pieca', 'Fresh from the Kiln'], ['Zamień Piaskuna w szklany posąg', 'Turn a Sandman into a statue of glass']),
      a('signal', 'statue', 'challenge', 'deepwild:light_sender', ['Łączność optyczna', 'Fibre Optics'], ['Odbierz sygnał z nadajnika odległego o 100 bloków', 'Receive the signal of a Light Sender 100 blocks away']),
      a('frizzle', 'enter', 'task', 'deepwild:static_fluff', ['Zły dzień na fryzurę', 'Bad Hair Day'], ['Wyczesz Najeżka, kiedy futro stoi mu dęba', 'Brush a Frizzle while its fur stands on end']),
      a('hermit', 'frizzle', 'task', 'minecraft:decorated_pot', ['Przeprowadzka', 'Moving Day'], ['Daj Pustelnikowi nowy dzban', 'Give a Pot Hermit a new pot']),
      a('gravity', 'enter', 'task', 'deepwild:umbrite', ['Gdzie jest dół?', 'Which Way Is Down?'], ['Wejdź do Jaskini grawitacyjnej', 'Enter a Gravity Cave'], {
        when: { place: on('location', { player: is({ 'minecraft:location': { biomes: ['deepwild:gravity_caves'] } }) }) },
      }),
      a('ceiling', 'gravity', 'task', 'deepwild:silver_threads', ['Głową w dół', 'The Floor Is Up'], ['Stań na suficie, gdy wszystko spada w górę', 'Stand on the ceiling while everything falls up']),
      a('loftite', 'ceiling', 'task', 'deepwild:loftite', ['Łap, bo ucieknie', 'Catch It If You Can'], ['Złap Loftyt, zanim odleci', 'Catch some Loftite before it rises away'], { when: holds('deepwild:loftite') }),
      a('pet_rock', 'loftite', 'task', 'deepwild:shardling_spawn_egg', ['Kamień domowy', 'Pet Rock'], ['Oswój Okrucha Loftytem', 'Win over a Shardling with Loftite']),
      a('tug', 'ceiling', 'goal', 'minecraft:lead', ['Holownik', 'Space Tug'], ['Daj się pociągnąć Niesporczakowi przez powietrze', 'Let a Tardigrade on a lead pull you through the air']),
      a('keeper', 'loftite', 'challenge', 'deepwild:ring_keeper_spawn_egg', ['W drobny mak', 'Broken for Good'], ['Pokonaj Strażnika Pierścienia', 'Defeat a Ring Keeper'], {
        when: { kill: on('player_killed_entity', { entity: is({ 'minecraft:entity_type': 'deepwild:ring_keeper' }) }) },
      }),
      a('ocean', 'enter', 'task', 'deepwild:star_bud', ['Morze po kolana? Nie tutaj', 'In Too Deep'], ['Wpłyń do Podziemnego Oceanu', 'Swim into the Underground Ocean'], {
        when: { place: on('location', { player: is({ 'minecraft:location': { biomes: ['deepwild:underground_ocean'] } }) }) },
      }),
      a('breath', 'ocean', 'task', 'deepwild:air_bell', ['Chwila oddechu', 'A Breather'], ['Zaczerpnij powietrza z Dzwonnicy', 'Take a breath from an Air Bell']),
      a('catfish', 'ocean', 'task', 'deepwild:raw_catfish', ['Suma wrażeń', 'Catfish Express'], ['Nakarm Wąsacza i daj mu się powieźć', 'Feed a Giant Catfish and let it carry you']),
      a('wake', 'ocean', 'goal', 'deepwild:lanternfish_light', ['Nie budź licha', 'Let Sleeping Giants Lie'], ['Obudź Lewiatana Światłem Latarnika', 'Wake the Leviathan with a Lanternfish Light']),
      a('leviathan', 'wake', 'challenge', 'deepwild:leviathan_scale', ['Przydałaby się większa łódź', 'A Bigger Boat Won’t Help'], ['Pokonaj Lewiatana', 'Defeat the Leviathan'], {
        when: { kill: on('player_killed_entity', { entity: is({ 'minecraft:entity_type': 'deepwild:leviathan' }) }) },
      }),
    ],
  },
  {
    id: 'lifeline', name: 'Lifeline', zone: 'roots', list: [
      a('recover', '', 'task', 'minecraft:bone', ['To chyba moje', 'I Believe That’s Mine'], ['Odbierz rzeczy ze swojego ciała', 'Take your things back from your own body']),
      a('dig', 'recover', 'goal', 'minecraft:iron_shovel', ['Własny archeolog', 'Dig Yourself Up'], ['Odkop swój szkielet, zanim ktoś cię ubiegnie', 'Dig up your own buried skeleton']),
      a('rescued', 'recover', 'task', 'minecraft:totem_of_undying', ['Jeszcze nie dziś', 'Not Today'], ['Pozwól, żeby ktoś cię podniósł', 'Let someone get you back on your feet']),
      a('rescue', 'rescued', 'task', 'minecraft:golden_apple', ['Trzymaj się!', 'Hang in There'], ['Podnieś powalonego gracza', 'Revive a downed player']),
      a('last', 'rescue', 'challenge', 'minecraft:clock', ['O włos', 'By a Thread'], ['Zacznij ratunek na 5 sekund przed końcem', 'Start a rescue with 5 seconds left']),
    ],
  },
  {
    id: 'heknockstwice', name: 'He Knocks Twice', zone: 'roots', list: [
      a('knock', '', 'task', 'minecraft:spruce_door', ['Nikogo nie ma w domu', 'Nobody’s Home'], ['Przeżyj noc, w którą ktoś zapukał', 'Live through a night when someone knocked']),
      a('letter', 'knock', 'task', 'minecraft:paper', ['Przesyłka polecona', 'You’ve Got Mail'], ['Listonosz zna już twoje imię', 'The Postman knows your name now'], { hidden: true }),
      a('lost', 'letter', 'goal', 'minecraft:ender_eye', ['Zgubiony trop', 'Lost the Trail'], ['Ucieknij Listonoszowi podczas pościgu', 'Shake off the Postman in a chase'], { hidden: true }),
      a('sack', 'knock', 'task', 'minecraft:bundle', ['Byłeś niegrzeczny', 'In the Bag'], ['Daj się połknąć Worowi', 'Get swallowed by the Sack'], { hidden: true }),
      a('home', 'sack', 'goal', 'minecraft:white_wool', ['Siedem minut', 'Seven Minutes'], ['Wróć do domu przez białe drzwi', 'Make it home through the white doorway'], { hidden: true }),
      a('early', 'home', 'challenge', 'minecraft:clock', ['Nie oglądaj się', 'Don’t Look Back'], ['Wróć do domu z dwiema minutami w zapasie', 'Make it home with two minutes to spare'], { hidden: true }),
    ],
  },
];
