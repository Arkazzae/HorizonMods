<!-- intro a4afbde6 -->
Swobodna kamera z trzeciej osoby dla Horizon. Handcrafted dodaje modele 3D trzymanych przedmiotów. Dynamics animuje graczy w pierwszej i trzeciej osobie.

![Widok z trzeciej osoby na gracza, który pije kakao przy kominku](../../docs/betterperspective.webp)

*Zrzut ekranu z Horizon z modami [Skyreach](../skyreach) i [Furniture & Decor](../furnitureanddecor).*

<!-- resource-packs 5bb481b3 -->
## Paczki zasobów

Skopiuj jeden albo oba pliki ZIP do folderu `resourcepacks/` klienta. Włącz je
w **Opcje → Paczki zasobów**, w dowolnej kolejności. Zmiany widać, gdy gra
ponownie wczyta zasoby.

| Paczka | Co dodaje | Czego wymaga |
| --- | --- | --- |
| Handcrafted (`handcrafted.zip`) | 36 potraw i napojów z podstawowej gry w dowolnej ręce, dania z [Food & Festivities](../foodandfestivities) oraz wędki, osprzęt i ryby z modu [Angler](../angler). Ikony w ekwipunku wyglądają jak dawniej. | Żadnych modów |
| Dynamics (`dynamics.zip`) | Ręce, ruch ciała, walka, używanie narzędzi, posiłki i gesty. Klient animuje przedmioty, które już masz. | Better Perspective |

Gdy działają obie paczki, jedzenia ubywa z każdym kęsem, butelki się opróżniają,
a porcje unoszą się z talerzy. Kamera działa także przy obu paczkach
wyłączonych. Dodatkowe posiłki i napoje dostaniesz po zainstalowaniu
[Food & Festivities](../foodandfestivities) u hosta i klientów.

<!-- camera-and-controls 88cab5ab -->
## Kamera i sterowanie

- Wciśnij **F5**, żeby przejść do trzeciej osoby. Kamerę obracasz myszą.
  Poruszasz się klawiszami **WASD**, także na ukos, pieszo albo na koniu,
  wielbłądzie, świni czy magmołazie. Postać obraca się w stronę marszu,
  a kamera nie zmienia kierunku. Głowa podąża za kamerą.
- Celownik przechodzi nad głową postaci. Gdy atakujesz, kopiesz, stawiasz blok albo
  używasz przedmiotu, postać obraca się do tego, co on wskazuje. Ten blok
  zaznacza też obrys. Podczas jedzenia i picia dalej możesz się swobodnie
  rozglądać. O zasięgu nadal decyduje serwer.
- Przytrzymaj **lewy Alt**, żeby z pierwszej osoby na chwilę okrążyć postać
  kamerą. Puść, żeby wrócić do pierwszej osoby.
- Przytrzymaj **lewy Alt** i kręć kółkiem myszy, żeby zmienić odległość od 1,5
  do 6 bloków. Samo kółko wybiera pola paska podręcznego. Przy ścianach kamera
  się przysuwa.
- Z paczką **Dynamics** wciśnij **I**, żeby obejrzeć trzymany przedmiot.

Oba klawisze zmienisz w sterowaniu.

<!-- hands-and-body 117609e0 -->
## Ręce i ciało

Te ruchy działają, gdy włączysz **Dynamics**.

Miecz tnie kolejno w lewo, w prawo i w dół, w sprincie wyprowadza pchnięcie, a przy spadaniu
rąbie z góry. Za wczesne kliknięcie czeka na następne cięcie. Przytrzymaj
przycisk na bloku, a miecz będzie uderzał w tempie swojego odnowienia. Siekiery
i inne narzędzia rąbią w poprzek, a potem prosto w dół, buzdygany walą z całej
siły, trójzęby i włócznie dźgają, a gołe pięści biją na zmianę. Kilofy, siekiery
i łopaty mają przy rozbijaniu bloku własne ruchy. Narzędzie nie wychodzi
z kadru, a kamera stoi w miejscu. Przy zmianie pola przedmioty są wyjmowane
i chowane, także obok wędek z modu [Angler](../angler) i sprzętu
z [Toys & Gadgets](../toysandgadgets), które te mody rysują same.

Bloki, siodła, plecaki i buty postać trzyma za bok, żeby dłoń ich nie
zasłaniała. Duże przedmioty z modelem 3D zmniejszają się, aż pasują do dłoni.

Miecz trafia mniej więcej dziesiątą część sekundy po kliknięciu, a cięższa broń
trochę później. Cios na moment zatrzymuje się w celu i szarpie dłonią. Ruchy
przechodzą jeden w drugi z prędkością, którą dłoń już ma. Narzędzie zostaje
w tyle za pięścią, a gdy ta się zatrzyma, leci jeszcze kawałek dalej, buzdygan
bardziej niż miecz.

Łuki, kusze, tarcze, lunety, pędzle i uniesione trójzęby mają własne pozy. Łuk
odskakuje, gdy strzała wylatuje, kusza kopie, a ręka podąża za rzuconym
trójzębem. Tarcza drga, gdy zatrzyma cios. Kiedy obrywasz, ręce odrzuca w stronę
przeciwną do ciosu.

Trzymane przedmioty zostają w tyle przy obrocie widoku i reagują na kroki, skoki
i lądowania. Gdy ruszasz, dłonie nie nadążają, a gdy stajesz, bujają się jeszcze
do przodu. Latarnia zwisa z pięści i się kołysze. W biegu ręce pracują, w wodzie
zagarniają na zmianę, a na drabinie sięgają w górę.

W trzeciej osobie te same ruchy obejmują całe ciało. Łokcie i kolana się
zginają, tułów skręca się przy ciosie, a stopa robi wykrok. Jeźdźcy uderzają
z siodła. Pływacy płyną kraulem i zadają ciosy pod wodą, a w niskim tunelu
postać pełznie na rękach i kolanach. Wioślarze trzymają wiosła i poruszają się
w ich rytmie. Ciało pochyla się przy ruszaniu i na zakrętach, a przy hamowaniu
odchyla do tyłu. Trafienie zgina tułów, a kto stoi w miejscu, przenosi ciężar
z nogi na nogę.

Inni gracze poruszają się u ciebie tak samo, nawet bez tego modu. Poza
z elytrami dotyczy tylko twojej postaci. Przy spaniu i emotkach zostają pozy
z gry.

<!-- settings 770670c7 -->
## Ustawienia

Otwórz **Opcje → Mody → Better Perspective → Konfiguracja**. Po wejściu do świata
ustawienia zapisują się w `config/betterperspective/client.toml`.
Pięć ostatnich działa przy włączonej paczce **Dynamics**.

| Ustawienie | Domyślnie | Działanie |
| --- | --- | --- |
| Swobodna kamera w trzeciej osobie | Włączone | Po wyłączeniu wraca kamera z gry |
| Celownik w trzeciej osobie | Włączone | Pokazuje celownik swobodnej kamery |
| Kamera w lewo lub w prawo | 0% | Przesuwa kamerę nad ramię, o maksymalnie 0,9 bloku |
| Kołysanie kamery | 35% | Zmienia przechył i odległość wraz z czasem i prędkością. Środek widoku pozostaje w tym samym miejscu. |
| Animacje rąk w pierwszej osobie | Włączone | Po wyłączeniu wracają ręce z gry |
| Animacje ciała w trzeciej osobie | Włączone | Po wyłączeniu wracają pozy z gry |
| Bezwładność trzymanych przedmiotów | 100% | Jak bardzo przedmioty zostają w tyle przy obrocie albo ciosie |
| Szarpnięcie kamery przy ciosach | 60% | W trzeciej osobie o połowę słabsze |
| Animacje jedzenia i picia | Włączone | Ruch rąk i ciała przy posiłkach i gestach |

<!-- food-and-drinks 376212a4 -->
## Jedzenie i napoje

Gdy włączysz obie paczki, w pierwszej osobie jedzenie trzymają ręce ze skinem
twojej postaci. Przekąski znikają w trzech kęsach. Napoje się przechylają
i ubywa ich, miski trzyma się oburącz, a z talerza wolna ręka bierze jedzenie.
Tempo zależy od czasu używania przedmiotu. W trzeciej osobie głowa, ręce
i łokcie twojej postaci podążają za posiłkiem. Trzymany model pozostaje wtedy
cały.

| Pierwsza osoba | Trzecia osoba |
| --- | --- |
| ![Obie ręce trzymają miskę barszczu w kuchni](../../docs/betterperspective-borscht.webp) | ![Gracz podnosi pieroga z talerza do ust](../../docs/betterperspective-pierogi.webp) |

Dynamics obejmuje 43 przedmioty z podstawowej gry, 51 z Food & Festivities
i wszystkie 29 jadalnych zdobyczy z modu [Angler](../angler). Każda zachowuje
kształt i wzór przez trzy kęsy.
Ciasto pozostaje postawionym blokiem. Mikstury do picia mają w pierwszej osobie
wspólną niebieską butelkę, a w trzeciej zachowują kolor z gry. Modele w dłoni
pochodzą z Handcrafted. Paczka o wyższym priorytecie, która podmienia te same
definicje przedmiotów, może je zastąpić.
Po wyłączeniu animacji jedzenia i picia modele 3D zostają w dłoni.

<!-- feeding-and-equipment 98b27e85 -->
## Karmienie i ekwipunek

Użyj jedzenia na zwierzęciu z [Snowbound](../snowbound), które je przyjmuje, żeby
wyciągnąć do niego rękę. Jedzenie znika z dłoni, gdy ręka jest wyprostowana. Uprząż
i siodło zakłada się oburącz. Gwizdek wędruje do ust. Dłoń się opuszcza, żeby
postawić sanki.

Te gesty wymagają paczki Dynamics i włączonych animacji jedzenia i picia.
W pierwszej osobie zależą od ustawienia animacji rąk, a w trzeciej od animacji
ciała. Każdy gest pokazuje próbę. Właściciela, odległość i przerwy między
karmieniami nadal sprawdza serwer.

Z modem [Trailbound](../trailbound) kreda bazgrze po ścianie, a kryształ
pozostaje uniesiony, dopóki się ładuje.
W pierwszej osobie każda z rąk chwyta plecak za zewnętrzny szew, więc przednie
kieszenie pozostają widoczne.
Animacje z podstawowej gry nie wymagają żadnych innych modów.
