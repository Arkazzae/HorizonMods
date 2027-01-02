// What the wiki says about each mod on top of its own files, in the order of the menu.
//
//   group   chapter of the menu and of the home page
//   image   picture on top of its page, from docs/
//   skip    sections of the README that only matter to developers
export const groups = {
  sky: ['Niebo i świat', 'Sky and world'],
  land: ['Przygoda i zwierzęta', 'Adventure and animals'],
  home: ['Dom i stół', 'Home and table'],
  deep: ['Pod ziemią', 'Underground'],
  screen: ['Ekran i dźwięk', 'Screen and sound'],
  host: ['Serwer i wydajność', 'Server and performance'],
};

const mod = (id, name, group, image, pl, en, skip = '') => ({ id, name, group, image, tagline: { pl, en }, skip: skip.split(' ').filter(Boolean) });

export const mods = [
  mod('skyreach', 'Skyreach', 'sky', 'skyreach', 'Shadery wody, lawy, lodu i nieba, z widokiem na odległy teren', 'Shaders for water, lava, ice and sky, with a view of distant terrain'),
  mod('weatherfront', 'Weatherfront', 'sky', 'weatherfront', 'Śnieg, który naprawdę zalega, mgła, zamiecie, przemoczenie i zimno', 'Snow that settles for real, fog, blizzards, wetness and cold', 'snow-and-cold-regression'),
  mod('hydroflow', 'Hydroflow', 'sky', '', 'Płynące rzeki, sztormowe fale, przybój i rozbryzgi wody', 'Flowing rivers, storm waves, surf and splashes', 'ideas-and-credits'),
  mod('undersky', 'Undersky', 'sky', '', 'Świat wysoki na 1024 bloki, z dnem na Y −512', 'A world 1,024 blocks tall with its floor at Y −512', 'build-and-check'),

  mod('angler', 'Angler', 'land', 'angler', 'Ulepszane wędki, hol ryby w minigrze i album gatunków', 'Rod upgrades, a fight with every fish and an album of species', 'install recipes asset-sources'),
  mod('snowbound', 'Snowbound', 'land', 'snowbound', 'Sanie, zaprzęgi husky i renifery', 'Sleds, husky teams and reindeer'),
  mod('trailbound', 'Trailbound', 'land', 'trailbound-skyreach', 'Rysunki kredą, drogowskazy, kryształy podróży i plecaki', 'Chalk drawings, signposts, travel crystals and backpacks'),
  mod('toysandgadgets', 'Toys & Gadgets', 'land', 'toysandgadgets-workshop', 'Linki z hakiem, lotnia, łyżwy, sonar i broń', 'Grappling hooks, a glider, skates, sonar and weapons'),
  mod('lifeline', 'Lifeline', 'land', 'lifeline', 'Ratowanie powalonych graczy i odzyskiwanie rzeczy po śmierci', 'Rescue for downed players and gear recovery after death'),
  mod('breakfall', 'Breakfall', 'land', '', 'Padające drzewa, pękające żyły rud i żniwa 5 × 5', 'Falling trees, cracking ore veins and 5 × 5 harvests'),
  mod('heknockstwice', 'He Knocks Twice', 'land', 'heknockstwice', 'Nocne wizyty Listonosza i siedem minut na ucieczkę', 'Night visits from the Postman and seven minutes to escape', 'install in-game-checks'),

  mod('foodandfestivities', 'Food & Festivities', 'home', 'foodandfestivities', 'Kuchnia, uprawy, dziennik smakosza i serca za urozmaiconą dietę', 'A kitchen, crops, a food journal and hearts for a varied diet', 'adding-food export-models-and-recipes'),
  mod('furnitureanddecor', 'Furniture & Decor', 'home', 'furnitureanddecor', 'Meble, kuchnia, obrazy, zegary i ozdoby ze stołu stolarskiego', 'Furniture, a kitchen, paintings, clocks and ornaments from a carpentry table', 'editing-the-collection updating-an-existing-world'),
  mod('wardrobe', 'Wardrobe', 'home', 'wardrobe', 'Nakrycia głowy i stroje noszone na zbroi', 'Headwear and outfits worn over armor', 'art-and-recipes'),

  mod('deepwild', 'Deepwild', 'deep', 'deepwild', 'Jaskinie, z których każda jest osobnym światem', 'Caves that are each a world of their own', 'world-generation appearance'),

  mod('betterperspective', 'Better Perspective', 'screen', 'betterperspective', 'Swobodna kamera zza pleców i animacje postaci', 'A free third-person camera and player animations'),
  mod('sightline', 'Sightline', 'screen', 'sightline', 'Nazwa, zdrowie i poziom światła pod celownikiem', 'Names, health and light levels under the crosshair'),
  mod('frostui', 'Frost UI', 'screen', 'frostui-achievements', 'Własne menu i HUD z edytorem układu', 'Menus and a HUD of your own, with a layout editor', 'live-java-preview layout-and-build javascript-api studio-http-api'),
  mod('voxtrail', 'Voxtrail', 'screen', 'voxtrail', 'Rozmowa głosowa, która cichnie z odległością i odbija się od ścian', 'Voice chat that fades with distance and echoes off walls'),

  mod('essentials', 'Essentials', 'host', '', 'Domy, teleportacja, zasady snu i wymiarów, uprawnienia', 'Homes, teleports, sleep and dimension rules, permissions'),
  mod('pulse', 'Pulse', 'host', '', 'Pomiary klatek i ticków, optymalizacje i generowanie świata na zapas', 'Frame and tick timings, optimizations and world pregeneration', 'what-still-requires-an-engine-build experimental-controls-on-stock-horizon'),
];

// The caves of Deepwild get a page each. `art:` names a picture drawn in art.mjs. `from` is the first section of the cave, in the order of the README.
const cave = (id, image, pl, en, depthPl, depthEn, sections, folk) => ({ id, image, name: { pl, en }, depth: { pl: depthPl, en: depthEn }, sections: sections.split(' '), folk: folk.split(' ') });
export const caves = [
  cave('deep-freeze', 'deepwild', 'Deep Freeze', 'Deep Freeze', 'Y 31 do −48, pod lodowymi jaskiniami', 'Y 31 to −48, in Ice Caves', 'follow-the-ice glacier-crevasse ice-crystal-lamp listen-through-a-wall ice-clefts cave-flora icicle-lurker', 'icicle_lurker'),
  cave('fern-gardens', 'deepwild-ferns', 'Ogrody Paproci', 'Fern Gardens', 'Y 45 do −50, w bujnych jaskiniach', 'Y 45 to −50, in Lush Caves', 'fern-gardens vine-snatcher glow-bud moss-snail food-from-the-garden', 'vine_snatcher glow_bud moss_snail'),
  cave('mushroom-halls', 'deepwild-halls', 'Grzybowe Hale', 'Mushroom Halls', 'Pod ciemnym lasem i polami grzybów', 'Under dark forests and mushroom fields', 'mushroom-halls mold caplings pill-bug food-from-the-halls', 'capling pill_bug'),
  cave('hot-springs', 'deepwild-springs', 'Gorące Źródła', 'Hot Springs', 'Pod zaśnieżoną krainą', 'Under snowy land', 'hot-springs hot-water geyser plants-and-stone-1 springback', 'springback'),
  cave('storm-caves', 'deepwild-storm', 'Jaskinie burzowe', 'Storm Caves', 'Pod pustynią i badlandami', 'Under deserts and badlands', 'storm-caves when-a-storm-comes fulgurite lights mirrors-and-signals plants animals', 'sandman sandman_red frizzle pot_hermit'),
  cave('crystal-caves', 'deepwild-crystals', 'Kryształowe Jaskinie', 'Crystal Caves', 'W jaskiniach naciekowych', 'In Dripstone Caves', 'crystal-caves black-crystal crystals crystal-scolopendra crystal-sloth', 'crystal_scolopendra crystal_sloth'),
  cave('brood-warrens', 'deepwild-brood-warrens', 'Wylęgarnia', 'Brood Warrens', 'Y −10 do −50', 'Y −10 to −50', 'brood-warrens the-scent acid bugs what-you-bring-home', 'brood_mother brood_keeper brood_spitter brood_burrower brood_larva brood_pet'),
  cave('gravity-caves', 'art:cave-gravity', 'Jaskinie grawitacyjne', 'Gravity Caves', 'Tuż nad skałą macierzystą', 'Right above the bedrock', 'gravity-caves the-tide blocks-and-items ring-keeper tardigrade shardling', 'ring_keeper tardigrade shardling'),
  cave('underground-ocean', 'art:cave-ocean', 'Podziemny Ocean', 'Underground Ocean', 'Pod górami, aż do skały macierzystej', 'Under mountains, down to the bedrock', 'underground-ocean the-water plants-and-stone animals-1 leviathan', 'leviathan lantern_fish catfish crevice_eel glass_fish blind_fish'),
];

// Where a guide talks about things without their exact names: mod, name of the thing, section and, if not the first, its paragraph.
export const topics = [
  ['angler', /Rod$|Workbench/, 'workbench-and-progression'],
  ['angler', /Hook|Line$|Reel|Tin$/, 'workbench-and-progression', 'Each level costs'],
  ['angler', /Shark/, 'divers-pickaxe'],
  ['trailbound', /Chalk|Arrow/, 'mark-a-trail'],
  ['trailbound', /Signpost|Marker|Milestone/, 'mark-a-trail', 'mark a village'],
  ['trailbound', /Backpack|Pack|Sack/, 'backpacks', 'Each recipe also needs'],
  ['trailbound', /Sleeping Bag|Quilt/, 'camp', 'Place the sleeping bag'],
  ['snowbound', /Saddle|Harness/, 'hitch-and-ride'],
  ['snowbound', /Whistle/, 'hitch-and-ride', 'whistle'],
  ['heknockstwice', /Burlap|Sack|Needle$|Eye|Button|Net/, 'the-sack'],
  ['foodandfestivities', /Flask$/, 'the-flask'],
  ['foodandfestivities', /Pot$/, 'the-copper-pot'],
  ['foodandfestivities', /Date|Sunflower|Cactus$/, 'growing-ingredients'],
  ['foodandfestivities', /^Lemon Leaves$/, 'growing-ingredients', 'Leaves of a lemon tree'],
  ['foodandfestivities', /Stove/, 'cooking-in-the-game'],
  ['foodandfestivities', /Bun|Roll|Gingerbread|Pancakes|Cookie/, 'cooking-in-the-game', 'Baking makes'],
  ['furnitureanddecor', /Painting/, 'hanging-paintings-and-clocks'],
  ['furnitureanddecor', /Present/, 'finding-presents'],
  ['furnitureanddecor', /Glass|Window/, 'using-decorations', 'glass designs'],
  ['furnitureanddecor', /Cushion|Rug/, 'crafting-at-the-carpentry-table', 'Sit on the floor'],
  ['furnitureanddecor', /Chair|Armchair|Stool|Bench|Sofa/, 'crafting-at-the-carpentry-table', 'Sit down'],
  ['furnitureanddecor', /Trunk|Wardrobe/, 'crafting-at-the-carpentry-table', 'Store 27 stacks in each'],
  ['furnitureanddecor', /Stocking$/, 'crafting-at-the-carpentry-table', 'Fill a single slot'],
  ['furnitureanddecor', /Counter|Drawers/, 'fitting-out-a-kitchen'],
  ['furnitureanddecor', /Curtains/, 'crafting-at-the-carpentry-table', 'Open or close the curtains'],
  ['furnitureanddecor', /Fireplace/, 'using-decorations', 'fireplace'],
  ['furnitureanddecor', /Mantel Clock/, 'hanging-paintings-and-clocks'],
  ['furnitureanddecor', /Bed$/, 'crafting-at-the-carpentry-table', 'Sleep under'],
  ['furnitureanddecor', /Desk/, 'crafting-at-the-carpentry-table', 'crafting grid'],
  ['furnitureanddecor', /Shelf/, 'crafting-at-the-carpentry-table', 'Store a stack'],
  ['furnitureanddecor', /Table$/, 'crafting-at-the-carpentry-table', 'Lay up to'],
  ['furnitureanddecor', /Bell$/, 'crafting-at-the-carpentry-table', 'Ring the bell'],
  ['furnitureanddecor', /Wreath/, 'crafting-at-the-carpentry-table', 'remove a bow'],
  ['furnitureanddecor', /Bauble|Christmas Tree|Floor Lamp/, 'crafting-at-the-carpentry-table', 'Toggle the light'],
  ['furnitureanddecor', /on a String/, 'crafting-at-the-carpentry-table', 'Hang it on a wall'],
  ['wardrobe', /Fishing/, 'fishing-outfit'],
  ['wardrobe', /Forager/, 'foragers-outfit'],
  ['wardrobe', /Sloth|Fur Collar|Backed Coat|Shaggy/, 'sloth-outfit'],
  ['wardrobe', /Exterminator|Acid Tank/, 'exterminators-outfit'],
  ['wardrobe', /Larva|Feeler|Pincer/, 'larva-costume'],
  ['wardrobe', /./, 'getting-dressed'],
  ['deepwild', /^Fulgurite in/, 'fulgurite', 'Glass also runs through rock'],
  ['deepwild', /^Petrified/, 'crystals', 'Crystal Saplings'],
  ['deepwild', /Hanging .* Sapling/, 'crystals', 'Crystal Saplings'],
  ['deepwild', /Pale .* Crystal/, 'crystals', 'in its colour'],
  ['deepwild', /Deep .* Crystal$/, 'crystals', '2–3 shards'],
  ['deepwild', /Druse|Pointed .* Crystal/, 'crystals', '1–2 shards. Silk'],
  ['deepwild', /^(?:Honey|Rose|Violet) Crystal/, 'crystals', 'Four shards'],
  ['deepwild', /Fading|Petrifying|Noctite/, 'blocks-and-items', 'Wood that stays'],
  ['deepwild', /Umbrite|Ring/, 'gravity-caves'],
  ['deepwild', /Loftite/, 'blocks-and-items', 'Comes from the pale ore'],
  ['deepwild', /Mold Film/, 'mold'],
  ['deepwild', /Film|Mat$/, 'plants-and-stone-1', 'Craft them into'],
  ['deepwild', /Sinter/, 'hot-springs', 'What floats'],
  ['deepwild', /Brood/, 'brood-warrens'],
  ['deepwild', /Chitin (?:Block|Bricks)/, 'what-you-bring-home', 'knockback'],
  ['deepwild', /Red Mushroom Gills|Brown Mushroom Gills|Glowcap (?:Block|Gills)/, 'mushroom-halls'],
  ['deepwild', /Inkcap/, 'mushroom-halls', 'ink sac'],
  ['deepwild', /Chanterelle/, 'mushroom-halls', 'Light level 5'],
  ['deepwild', /Oyster/, 'mushroom-halls', 'Grows on walls'],
  ['deepwild', /Travertine/, 'plants-and-stone-1', 'building stone'],
  ['deepwild', /Tree Fern/, 'fern-gardens', 'Jungle Planks'],
  ['deepwild', /Cryococoon/, 'cave-flora', 'hanging pod'],
  ['deepwild', /Echo (?:Pollen|Blossom)/, 'cave-flora', 'hollow reply'],
  ['deepwild', /Ice Fan/, 'cave-flora', 'Ice Rift'],
  ['deepwild', /Mimosa/, 'cave-flora', 'leaves fold'],
  ['deepwild', /Winter Petal/, 'cave-flora', 'Glacier Heart basin'],
  ['deepwild', /Sherd/, 'animals', 'sherds'],
  ['deepwild', /Burrower/, 'bugs', 'Burrower Claw'],
  ['deepwild', /Larva/, 'bugs', 'Raw Larva'],
  ['deepwild', /Glowcap Skewer/, 'food-from-the-garden', 'Night Vision'],
  ['deepwild', /Acid/, 'acid'],
  ['deepwild', /^Bucket of .* Fish/, 'animals-1', 'in a bucket'],
  ['deepwild', /Eel$/, 'animals-1', 'hides when you come'],
  ['deepwild', /Catfish$/, 'animals-1', 'long as a boat'],
  ['deepwild', /^Lanternfish Light/, 'leviathan', 'Nothing wakes it'],
  ['deepwild', /^Leviathan Scale/, 'leviathan', '6 to 10 scales'],
  ['deepwild', /^Prismarine in/, 'plants-and-stone', 'Prismarine in stone'],
  ['deepwild', /^Silt/, 'the-water', 'Silt'],
];

export const order = mods.map((m) => m.id);
export const byId = Object.fromEntries(mods.map((m) => [m.id, m]));
export const skipped = (id) => {
  const own = new Set(byId[id].skip);
  return (section) => own.has(section) || /^(build-and-test|build-on-linux|test-scenes)$/.test(section);
};
