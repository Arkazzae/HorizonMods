<!-- intro eae94674 -->
Mod z menu i HUD-em, tylko dla gracza, do [wskazanej wersji Horizon](../../README.md#install).
Nowa instalacja zaczyna od wyglądu Vanilla. Istniejące pliki układu zostają nietknięte.
Włącz **Śnieg**, a w menu zacznie padać i da się go rozgarniać.

<!-- start-in-the-editor 22488dec -->
## Zacznij w edytorze

Otwórz [web/index.html](../../web/index.html) w Chrome, Edge lub Firefoksie.

Nowy projekt zaczyna jako Vanilla z teksturami Minecrafta 26.3: panoramą, logo,
przyciskami, ikonami, literami, paskiem podręcznym i ekwipunkiem. Należą one do
Mojang, więc nie ma ich ani w tym repozytorium, ani w pliku edytora.
Przeglądarka pobiera je z serwerów Mojang, przy pierwszej wizycie około 9 MB,
a tekstury interfejsu zachowuje na później. Panorama zostaje w zwykłej pamięci
podręcznej przeglądarki. Żadne dane projektu nie są wysyłane. Bez internetu albo
gdy serwery nie odpowiadają, zastępują je proste kształty i widok gór,
a informuje o tym notka pod podglądem. **Wczytaj paczkę zasobów** nakłada na te
tekstury paczkę w pliku ZIP. Działa tu też plik JAR z samą grą, ale bez jej
panoramy. Paczki zostają w karcie przeglądarki i nigdy nie trafiają do projektu.

- Wybierz ekran nad podglądem. Przeciągnij warstwę, pociągnij za jej uchwyty
  albo wpisz położenie. Strzałki przesuwają o jedną jednostkę, z Shiftem
  o dziesięć. Krawędzie przyciągają się do krawędzi, a środki do środków.
  Przytrzymaj Alt, żeby przesuwać swobodnie.
- Pasek pod podglądem i klawisze od **1** do **5** dodają tekst, panel,
  przycisk, obraz lub hasło. Plik z obrazem możesz też upuścić na okno.
- W **Warstwach** zaznaczysz zasłonięte elementy, ukryjesz je okiem, a kolejność
  zmienisz przeciąganiem albo strzałkami. **Śnieg**, **Tło** i **Dźwięki
  przycisków** są na tej samej liście.
- **Napisy w języku** zmienia język podglądu. Przycisk **PL** i **EN** zmienia
  język edytora.
- **Przywróć oryginał** przywraca jednej wbudowanej warstwie pierwotny wygląd,
  położenie i działanie. Strzałka obok nazwy projektu zaczyna wszystko od nowa
  od Vanilla. Jedno i drugie da się cofnąć.
- **Wypróbuj** ukrywa narzędzia. Przyciski reagują i przełączają ekrany, ale
  nigdy nie dołączają do serwera, nie otwierają świata ani nie wykonują
  poleceń.
- Nieruszane menu główne albo menu pauzy w stylu Vanilla rysuje sama gra
  i ma ono oznaczenie **Oryginał**. Po zmianie rysuje je Frost UI z bieżącą
  paczką zasobów i czcionką Horizon. Obrazek z nazwą edycji w Horizon mówi „Rust
  Edition”, dlatego podtytuł „Java Edition” jest pisany czcionką gry. Numer
  wersji podaje gra. Język i Ułatwienia dostępu otwierają ustawienia. Znajomi
  i Realms wracają do oryginalnego menu, bo Horizon nie ma bezpośrednich akcji
  dla tych stron.
- Zmiana **Podmenu** dodaje w razie potrzeby odnośnik **Więcej...** do menu
  głównego. **Wstecz** i **Esc** wracają do menu głównego.
- Hasło może być z gry albo twoje. Dodatkowe linijki trafiają do losowania,
  które odbywa się przy każdym otwarciu menu. **Pulsowanie** łagodnie zmienia
  jego rozmiar.
- Zwykłe napisy mogą korzystać z tłumaczeń gry. Dla własnych zawsze są pola
  angielskie i polskie. Inny język wybierzesz nad podglądem, wtedy pojawi się
  jego pole. Gdy tłumaczenia brakuje, widać angielskie.

<!-- media-and-export caf13587 -->
## Multimedia i eksport

**Tło** przyjmuje obraz lub film, a **Dźwięki przycisków** dźwięk kliknięcia
i najechania ze wspólną głośnością. **Zastąp obrazem** zmienia wygląd jednej
warstwy, a jej położenie i działanie zostawia. Pliki przetwarza sama
przeglądarka na twoim komputerze. Użyj krótkiego filmu WebM albo MP4, który
przeglądarka odtworzy, obrazu PNG lub JPEG i dźwięków WAV.

| Plik | Efekt w grze |
| --- | --- |
| Film do 256 MiB | Pierwsze 6 sekund w pętli bez dźwięku, 320 × 180, 12 kl./s, przycięte do wypełnienia ekranu |
| Obraz tła do 256 MiB | Jeden wyśrodkowany kadr 320 × 180 |
| Do czterech obrazów, razem z tymi, które zastępują warstwy | Każdy obraz 256 × 256 RGBA, rozciągnięty w prostokącie, którego rozmiar zmieniasz |
| Dźwięk przycisku do 16 MiB na plik | Pierwsze 5 sekund, 24 kHz, mono, PCM16 ze znakiem |

1. Wybierz **Eksportuj**. Układ bez plików zapisze się jako `layout.json`.
   Projekt z multimediami zapisze się jako `frostui.zip`. Zapisz ZIP, zanim
   zamkniesz kartę. Przeglądarka pamięta tylko ostatni szkic, bez multimediów.
2. Włóż plik JSON albo rozpakuj zawartość ZIP-a bezpośrednio do folderu
   `config/frostui/` w swojej instancji. Sprawdź, czy
   `config/frostui/layout.json` leży obok plików binarnych, jeśli jakieś są.
   Archiwum jest też projektem, który możesz dalej edytować. **Importuj**
   przyjmuje oryginalne pliki ZIP z edytora i same układy JSON.

<!-- what-moves 30db6770 -->
## Co da się przesunąć

W menu głównym, menu pauzy i jednym własnym podmenu zmienisz kolejność warstw,
rozmiar, położenie, kolory i widoczność. Przyciski otwierają wbudowane akcje
albo twoją stronę. Ustawienia, Realms, tworzenie świata i lista serwerów
należą do Horizon. Menu główne bez żadnej dostępnej akcji wraca do
oryginalnego ekranu.

HUD obejmuje współrzędne, zegar z czasem gry, napisy, obrazy, czat, gdy w nim
nie piszesz, i paski bossów. Czat i paski bossów zachowują oryginalne wymiary.
Gdy piszesz, czat wraca na swoje zwykłe miejsce. Pasek podręczny, zdrowie, głód
i pola ekwipunku zostają tam, gdzie są w grze. Rozmycie tła za ekwipunkiem
w trybie przetrwania i kreatywnym korzysta z rozmycia Horizon. Skrzyń, stanowisk
pracy i podpowiedzi nie rusza.

<!-- achievements 4d5bf0e6 -->
## Osiągnięcia

Jeśli masz inny mod z HorizonMods, który dodaje [osiągnięcia](../../README.md#achievements),
**Postępy** otwierają się na jednym świerku z gałęzią dla każdego moda. Każda
ramka to osiągnięcie. Gdy je zdobędziesz, ramka się złoci, a gałąź wokół niej
się zieleni. Przy osiągnięciach z kilkoma krokami pasek pokazuje, ile już masz
za sobą. Ukończona gałąź zakwita. Najedź na ramkę, a przeczytasz, czego wymaga.
Tajne osiągnięcia zostają jako **???**, dopóki ich nie odkryjesz.

![Świerk z gałęziami Furniture & Decor, Food & Festivities, Trailbound i Angler](../../docs/frostui-achievements.webp)

Przewijaj, przeciągaj albo użyj strzałek, **Page Up**, **Page Down**, **Home**
i **End**, żeby poruszać się po drzewie. Przycisk w rogu i **F8** przełączają
między świerkiem a zwykłymi kartami gry. Bez Frost UI to samo drzewo jest jedną
z tych kart.
