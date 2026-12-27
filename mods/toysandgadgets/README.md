# Toys & Gadgets

Samodzielna plansza HTML do wyboru przedmiotów przed pracą nad modem.
W spisie jest 40 kandydatów z MerryChristmasCraft i 4 nowe projekty.
Z oryginału pochodzi 31 modeli bryłowych i 9 ikon. Ikony w podglądzie mają
dodaną grubość. Animacje pokazują pomysł na ruch przedmiotu w nowym modzie.

## Co już mamy

| Grupa | Przedmioty |
| --- | --- |
| Haki | Hak z liną i hak na łańcuchu |
| Inne gadżety | Nakręcany pomocnik, śnieżkomiot, lodowa kula, lotnia, telefon z kubków, ręczny sonar, kamerton, pryzmatowa fletnia, żelkowe buty, łyżwy, grzechotka, dudnik, pas z dzwonkami |
| Zabawki | Pluszowy miś, pajacyk z pudełka, renifer na biegunach, ołowiany żołnierzyk, klocki z literami, lalka, pozytywka, ozdobny wagonik |
| Miniatury i zabawki do postawienia | Śnieżna kula, dziadek do orzechów, świecąca figurka, karuzela ze świecami, statek w butelce, rakieta w butelce, huśtawka, zegar z kukułką |
| Elementy warsztatu | Kluczyk, forma odlewnicza, główki lalek, szklane oczy, puszki z farbą, zepsuta zabawka, części zabawek, koło zębate, lina z pnączaka |

Zasięg i prędkość wyciągarki pochodzą z `mod/src/transport/src/tuning.rs`
w MerryChristmasCraft. Pokaz HTML obejmuje wystrzał i powrót głowicy.
Fizyka gracza, kolizje ze światem i przepisy pozostają do przeniesienia.

| Wariant | Zasięg | Zwijanie |
| --- | ---: | ---: |
| `grappling_hook` | 24 bloki | 10 bloków/s |
| `chain_grappling_hook` | 40 bloków | 13 bloków/s |

## Pomysły

Jojo, proca, bumerang i nakręcane autko mają osobne modele i animacje.
W zakładce **Pomysły** możesz je obejrzeć bez mieszania z oryginalnymi
przedmiotami.

## Podgląd

Użyj Node.js 24 lub nowszego. Z katalogu repozytorium wykonaj

```sh
cd mods/toysandgadgets
npm ci
npm test
npm run build
```

Otwórz `dist/toysandgadgets.html` z głównego katalogu repozytorium
w przeglądarce z WebGL 2. Plik działa offline. Dopisz np.
`#chain_grappling_hook` do adresu, żeby od razu obejrzeć wybrany model.

- **Spis przedmiotów** pozwala wyszukać nazwę lub ID. Strzałki zmieniają przedmiot.
- Przeciąganie obraca model. Kółko lub klawisze + i − zmieniają powiększenie.
- PPM lub spacja uruchamia i zatrzymuje animację. **F** powiększa widok, **0** go przywraca.
- Dźwięki haka, śnieżkomiotu i lotni pochodzą z oryginalnego projektu.

## Źródła

Pliki w `design/assets` zawierają bryły, tekstury i efekty dźwiękowe z MCC.
Odwołania do waniliowych tekstur zastępują materiały z MCC. Aby odświeżyć
dane z własnej kopii projektu, uruchom w katalogu tego modułu
`node design/import.mjs /ścieżka/do/merrychristmascraft`. Do zwykłej
kompilacji wystarczą pliki w repozytorium.
