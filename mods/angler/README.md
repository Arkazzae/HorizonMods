# Angler

Samodzielny mod do Minecrafta 26.4.1 na Horizon `nightly-2026-12-25-0342a42`.
Zawiera minigrę z MerryChristmasCraft, 33 gatunki ryb, 11 nowych wędek
i model 3D podstawowej wędki. Działa bez MerryChristmasCraft i bez osobnej
paczki tekstur. Interfejs obsługuje polski i angielski.

![Gracz łowi ryby z pomostu obok stołu wędkarskiego. Na wodzie widać spławik.](../../docs/angler.webp)

*Zrzut z gry o świcie z włączonymi shaderami [Skyreach](../skyreach).*

## Instalacja

Skopiuj `dist/angler.hmod` do folderu `horizon-native-mods` instancji.
W launcherze włącz Anglera, zbuduj mody natywne i uruchom grę.
W rozgrywce sieciowej tę samą wersję instaluje host i każdy gracz.

## Ryby i album

Angler samodzielnie dodaje pięć gatunków pływających w świecie. Obok 24 pierwotnych wpisów w albumie i na tablicy rekordów znajdziesz te pięć gatunków oraz dorsza, łososia, rybę tropikalną i rozdymkę. Ryby vanilla zachowują swoje identyfikatory i mają przestrzenne modele w dłoni, także po upieczeniu dorsza lub łososia. Progi warsztatu liczą pierwsze 24 gatunki.

| Gatunek | Gdzie szukać | Przynęta do wędki |
| --- | --- | --- |
| Rekin polarny | Przy dnie głębokiego zimnego oceanu | Surowy dorsz |
| Zębacz | Przy żwirze lub kamieniu w zimnym oceanie | Surowy dorsz |
| Żabnica | W ciemności poniżej Y 30 w głębokim oceanie | Świecące jagody |
| Świecąca rybka | Nocą przy wrakach w letnim oceanie | Świecące jagody |
| Ślepa rybka | W ciemnych zalanych jaskiniach poza oceanami | Przynęta rybaka |

Warunki łowienia zależą od miejsca zarzucenia spławika. Z wędki dostajesz ten sam przedmiot co po pokonaniu moba, ale tylko połów uzupełnia album. Zapisane albumy i rekordy z 24 lub 29 wpisami zachowują kolejność. Zrób kopię świata przed aktualizacją. Stare moby, jaja i przedmioty ryb z identyfikatorami `christmasfriends:` nie są automatycznie konwertowane.

## Spotkania w wodzie

- Rzuć do wody surową rybę w zasięgu 12 bloków od rekina. Po jej połknięciu masz 5 sekund na odpłynięcie. Rekin ma 25% szans na zgubienie zęba i je najwyżej raz na minutę. Połącz dwa zęby, żelazny kilof i odłamek pryzmarynu, aby wykonać **kilof nurka**. Pod wodą zachowuje tempo kopania z lądu. Naprawisz go zębem w kowadle.
- Nakarm zębacza surowym dorszem przy pomoście. Przez dobę w grze ignoruje graczy i atakuje utopce w promieniu 8 bloków od miejsca karmienia.
- Wrzuć ślepą rybkę do wody. Najbliższa żabnica w promieniu 12 bloków podpłynie po nią, jeśli ma do niej wolną drogę. Podaj żabnicy świecące jagody lub rzuć je do wody. Masz 5 sekund na odcięcie **świetlnego wabika** nożycami. Wabik odrasta po 5 minutach.
- Zamontuj wabik na łódce lub tratwie prawym przyciskiem myszy. Nocą przyciąga pływające ryby Anglera z odległości do 12 bloków. Aby go odzyskać, przytrzymaj Shift i kliknij łódkę nożycami.
- Złap świecącą rybkę wiadrem wody. Po zmroku kliknij wiadrem bok bloku graniczący z wodą. Rybka popłynie w stronę najbliższego wraku w załadowanych chunkach w promieniu 64 bloków i zostawi świetlny ślad. Możesz ją ponownie złapać. Najlepiej wypuścić ją na otwartym morzu, ponieważ nie omija rozległych przeszkód.

## Opcjonalne połączenia

- [Friends & Foes](../christmasfriends) pozwala karmić pingwiny i foki srebrnym śledziem, sielawą, ślepą i świecącą rybką.
- [Food & Festivities](../christmasfestivities) pozwala piec zębacza, podać karpia na półmisku lub ugotować zupę z miętusa.
- [Wardrobe](../wardrobe) oferuje strój rybaka. Spławik znika z pasa, gdy trzymasz wędkę w którejkolwiek dłoni.

## Pierwszy połów

1. Weź zwykłą lub bambusową wędkę do głównej ręki. Do drugiej możesz
   włożyć przynętę. Zarzuć PPM do wody. Po trafieniu w łowisko zużyjesz
   jedną pasującą przynętę.
2. Przy wykrzykniku ponownie wciśnij PPM, aby zaciąć. Przytrzymuj PPM,
   żeby zwijać. Gdy naprężenie rośnie, puść na chwilę. Zbyt luźna żyłka
   pozwoli rybie uciec, a zbyt napięta pęknie.
3. Album uzupełnia się od pierwszego połowu i otwiera się w dłoniach.
   Użyj książki z albumem lub kliknij postawioną tablicę. Nagłówek przełącza między własnymi połowami
   i rekordami świata, a stopka zmienia stronę. Przy brakujących rybach
   znajdziesz podpowiedzi o łowisku. Tablicę powiesisz na pełnej ścianie bloku.
   Co 5 sekund pokazuje kolejną rekordową rybę, imię łowcy i długość połowu,
   a sąsiednie tablice wyświetlają różne rekordy.
4. Po trzech różnych gatunkach z Overworldu z pierwszych 24 wpisów otwórz stół wędkarski.
   Wybierz wędkę, klikaj części w ekwipunku, a następnie wędkę po prawej.
   Każdy poziom kosztuje jedną część. Kliknięcie części na stole obniży
   poziom i po zatwierdzeniu zwróci ją do ekwipunku. Ikona albumu pokazuje
   kolejny próg. Wyjście bez zatwierdzenia anuluje zmiany.

| Przedmiot | Składniki w dowolnym układzie |
| --- | --- |
| Wędka bambusowa | 3 bambusy, 2 nici |
| 6 przynęt rybaka | Pszenica, zgniłe mięso |
| Album ryb | Książka, nić |
| Stół wędkarski | 4 świerkowe deski, 2 sztabki miedzi, sztabka żelaza |
| Tablica rekordów | 4 świerkowe deski, 3 dębowe tabliczki, sztabka żelaza |
| Żyłka | 3 nici, sztabka miedzi |
| Haczyk | 2 sztabki żelaza |
| Kołowrotek | 3 sztabki miedzi, sztabka żelaza |

## Łowiska i zaklęcia

O gatunkach decyduje biom spławika. Progi z [tabeli progresji](#warsztat-i-progresja)
sumują się. W trybie kreatywnym dostępne są wszystkie wędki.

| Łowisko | Wędki | Przynęty |
| --- | --- | --- |
| Woda Overworldu | Zwykła, bambusowa, wzmocniona, korkowa, złocona, głębinowa, lodowa | Przynęta rybaka, świecące jagody, surowy dorsz |
| Lawa Netheru | Szkarłatna, spaczona, netherytowa | Netherowa brodawka, magmowy krem, spaczony grzyb |
| Woda Endu | Perłowa | Owoc refrenusu, perła Endu |
| Pustka Endu | Pustki | Owoc refrenusu, perła Endu |

Na głównej wyspie Endu złowisz w wodzie węgorza. Po koi zabierz wodę
na zewnętrzne wyspy. Gdy masz oba gatunki, zarzuć wędkę pustki poza
krawędź, tak aby pod spławikiem nie było bloków.

Wędka ma własny spławik 3D i haczyk. W widoku z pierwszej osoby kołysze się
na żyłce, gdy się obracasz, idziesz lub skaczesz. Wędka ugina się pod naprężeniem,
a podczas holu druga ręka kręci korbką kołowrotka. Kolor zależy od wędki. W Netherze
łowisz z bazaltową boją, na wodach Endu ze spławikiem perłowym, a nad
pustką z kotwicą z dwoma kryształami. Przy braniu spławik zanurza się
i błyska. Modele po zarzuceniu są widoczne lokalnie dla łowiącego gracza.
Pozostali gracze widzą standardowy spławik na wodzie.

Wędki obsługują `lure`, `luck_of_the_sea`, `unbreaking`, `mending`
i `vanishing_curse`. Z połowów możesz też zdobyć książki z Wyławianiem I
lub Trofeistą I. Te dwa zaklęcia wzajemnie się wykluczają.

## Budowanie moda

W katalogu głównym repozytorium użyj Bash, Node.js 24+, Rust 1.99.1
oraz narzędzi Horizon SDK dla podanej wersji gry.

| Polecenie | Wynik |
| --- | --- |
| `tools/angler pack` | Generuje zasoby, uruchamia testy, buduje i sprawdza mod, zapisuje `dist/angler.hmod` |
| `tools/angler test` | Ten sam zestaw kontroli bez kopiowania do `dist` |
| `tools/angler run` | Uruchamia grę deweloperską z modem |
| `tools/angler models` | Eksportuje galerię HTML oraz paczki modeli i ikon, wymaga też Pythona 3 |

Zasoby, dane i `mod/src/catalog.rs` powstają z `design/game.mjs` i plików
galerii. Po zmianie projektu uruchom generator przed bezpośrednim użyciem Cargo.
Logika holu, obsługa świata, sieci i GUI znajdują się w `mod/src`.

## Galeria projektu

Otwórz lokalnie `design/index.html` albo wygeneruj samodzielny HTML.
Galeria zawiera też podgląd mobów z MCC i przykładowe wpisy na tablicy.
W grze ryby są przedmiotami 3D. Aktualne rekordy pokazuje powieszona tablica,
a pełną listę otworzysz jej kliknięciem.

## Przeglądanie

- **Moby** pokazują sześć modeli i wariantów ryb z MerryChristmasCraft w jednej
  pozie. Z tego widoku przejdziesz bezpośrednio do wędki MCC.
- **Ryby** zawierają 20 gatunków z albumu i cztery propozycje. Zmień wymiar,
  wybierz biom i przełączaj widok między bryłą 3D a przedmiotem. Oryginały
  MCC używają w grze jednej warstwy pikseli. Wpisz `#fish` na końcu adresu,
  aby przejść do modeli 3D. Latarnik i żarłacz głębinowy wykorzystują geometrię
  żabnicy i rekina z MCC. Pozostałe 22 modele mają nowe bryły i cienkie płetwy.
- **Wyposażenie** zawiera drewnianą szpulkę, żelazny haczyk i kołowrotek
  (`#tackle`). Puszka z robakami jest w **Przynętach** w Overworldzie.
  Każdy z tych modeli korzysta z nowej tekstury 16 × 16 w stylu ikon MCC.
- **Minigra** (`#minigame`) pozwala porównać cztery statyczne panele dla
  wody w Overworldzie, lawy w Netherze, pustki i wody w Endzie. Odznacz
  „Pokaż przykładowy połów”, żeby ukryć rybę, żyłkę i lampki. Osobne PNG
  mają wspólny rozmiar 300 × 94 px. Nałóż ramę na tło, a na wierzchu połów.
  Pełny panel możesz pobrać pod nazwą „Podgląd”.
- **Wędki** zawierają nowy zamiennik podstawowej wędki (`#rod`), oryginał
  z MCC i 10 wariantów opartych na tym samym szkielecie. Przy podstawowej
  wędce przełączysz widok między przedmiotem w dłoni a wersją po rzucie.
  W Endzie perłowy spławik pasuje do wody na wyspach, a kotwica pustki
  do rzutu poza krawędź. W Netherze zestawy służą do łowienia w lawie.
- **Album** ma wersję otwartą i zamkniętą. **Rekordy** pokazują tablicę
  na jeden blok z przykładowym rekordem: rybą, imieniem i długością połowu.
  Dopisz `#records` do adresu galerii, by otworzyć ten model.
- Przeciągaj model, żeby go obracać. Kółko myszy oraz plus i minus zmieniają
  powiększenie. Kiedy model ma fokus, obracaj go strzałkami. Klawisz 0
  przywraca widok. Poza modelem strzałki w lewo i prawo zmieniają miniaturę.
- **Tekstury 16 × 16** otwierają podgląd dostępnych grafik. Kliknij obrazek,
  żeby pobrać PNG. **Pobierz model GLB** zapisuje aktualnie oglądany wariant.

## Warsztat i progresja

Otwórz `#bench`, aby obejrzeć stół na podstawie 1 × 1. Świerk i uchwyty
nawiązują do biurka ChristmasDecor, a półka do stołu ChristmasFestivities.
Kliknij „Modyfikuj wędkę” lub użyj prawego przycisku na modelu stołu, aby
otworzyć okno ekwipunku (`#gui`). Wybierz kij na pasku i klikaj części
w plecaku, aby dodawać poziomy. Kliknięcie części na stole odejmuje poziom.
Pole wyniku zatwierdza zestaw na czas przeglądania strony. Zamknięcie okna
bez zatwierdzenia anuluje zmiany. Stosy w ekwipunku są przykładowe.
Trzy tła okna 176 × 200 px znajdują się w archiwum w `textures/hud/bench_*.png`.

Wybierz **Warsztat → Ikony 16 × 16** lub dopisz `#icons` do adresu. W galerii
znajdziesz 12 wędek, 12 ikon akcesoriów i skrótów oraz 24 ryby. Każdy PNG
można pobrać osobno. Po zbudowaniu z `--zip` zestaw jest też dostępny
w `dist/angler-icons.zip` i w katalogu `textures/icons` pełnego archiwum.
Kontur ryb pojawia się tylko w ikonach ekwipunku.

Książka otwiera kalkulator (`#progression`). Wybór etapu
symuluje postęp w albumie. Zmiany dotyczą tylko podglądu.

| Etap | Kolejny warunek w albumie | Miejsca | Maks. poziom części |
| --- | --- | ---: | ---: |
| Pierwszy rzut | Start | 0 | 0 |
| Warsztat | 3 różne gatunki z Overworldu | 2 | I |
| Nether | Łącznie 7 z Overworldu | 4 | II |
| Woda Endu | 3 z Netheru | 5 | III |
| Pustka | Węgorz i koi w wodzie Endu | 6 | III |

Bazowe parametry holu i premie części pochodzą z `mod/src/fishing/src/tuning.rs`
w MCC. W Anglerze części montujesz ręcznie. Każdy poziom zajmuje jedno
miejsce. Premie liczymy od wartości bazowej. Gra losuje ryby z wagami
48, 24, 8 i 1 w obrębie biomu, a 20% puli przypada na łupy. Przynęta podwaja
wagę pasujących ryb. Zakładka `#enchants` pokazuje zaklęcia podstawowe i dwie
wykluczające się specjalizacje Anglera. Wyławianie I zwiększa wagę jednego
brakującego wpisu o 50%. Trofeista I daje 25% szans na drugie losowanie długości
i zachowuje większy z pomiarów. Bonus nie przekracza zakresu gatunku.

`node pace.mjs` symuluje 20 000 prób na próg. Liczymy udane połowy w danym
wymiarze, łącznie z łupami, bez przynęt i zaklęć. Każdy dostępny biom ma
równą szansę wyboru. Model nie uwzględnia podróży, czasu craftingu i zerwań.

## Budowanie galerii

W katalogu `mods/angler/design` wykonaj poniższe polecenia. Wystarczy Node.js,
a do opcjonalnego archiwum także Python 3.

```sh
node --test models.test.mjs
node pack.mjs --zip
```

Wyniki znajdziesz w `dist/angler.html` i `dist/angler-models.zip`. W archiwum
katalog `assets` zawiera również modele JSON stołu i wędki z teksturami.
Osobna paczka zasobów `dist/angler-rod-26.4.1.zip` zastępuje dwa modele
`minecraft:fishing_rod` w wersji 26.4.1. Zmienia wyłącznie wygląd wędki.
Pełny mod zawiera ten sam zamiennik wędki.
Bez opcji `--zip` powstaje sam HTML. Archiwum zawiera galerię, statyczne
siatki GLB w katalogu `models` i PNG w `textures`. Kolory pochodzą z tekstur
lub wierzchołków. Podstawowa skala wynosi 16 pikseli na jednostkę. Część
przedmiotów występuje w kilku wymiarach lub kategoriach.

## Źródła

Szkic `art/vibe/angler.html` z MerryChristmasCraft dostarczył układ atlasu,
krajobrazy i bazę renderera wokseli. Nazwy i opisy pochodzą z
`tools/content/imported/fishing.json`, długości z `art/vibe/ryby.js`.
Animacja otwierania albumu i jej dźwięki także pochodzą z MCC
(`mod/src/arms/src/tools.rs` i `mod/src/glue/tools/draw.rs`).
Ruch wędki, kołowrotka i spławika w dłoni pochodzi z `mod/src/arms/src/rod.rs`
i `mod/src/glue/fishing/rod.rs`.
Cztery nowe ikony ryb w `fish.js` to pstrąg tęczowy, karp magmowy, płaszczka
dusz i koi pustki. Wymiary panelu, lampki, żyłka i ruch
cienia ryby w `hud.js` i `mod/src/panel.rs` pochodzą z
`mod/src/glue/fishing/paint.rs` i `mod/src/fishing/src/view.rs` w MCC.
Tła oraz ramy są propozycjami dla Anglera. Znajdziesz je w `textures/hud`
wewnątrz archiwum. Makieta nie symuluje rozgrywki.

Dane w `mcc.js` i ikony w `items` można odświeżyć przez
`node import-mcc.mjs /ścieżka/do/merrychristmascraft`. Import korzysta z
`mod/assets/merrychristmascraft` i `tools/mobs/lib/prototype.mjs`.
Wędka jest złożona zgodnie z `mod/src/arms/src/rod.rs` i
`mod/src/glue/fishing/rod.rs`. Pokazujemy wersję praworęczną, spoczynek bez ugięcia,
kołowrotek pierwszego poziomu i żyłkę do szczytówki. Kolory powierzchni
są próbkowane z tekstur bez oświetlenia i efektów silnika gry.
