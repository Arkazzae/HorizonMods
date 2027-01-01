<!-- intro ab7e053d -->
Pulse 0.1.0 grupuje aktualizacje światła i chunków, pokazuje czasy klatek i ticków oraz przygotowuje teren, zanim dotrą tam gracze. Zainstaluj tę samą wersję u hosta i u każdego gracza. Potrzebujesz Minecrafta 26.4.1 na Horizon `nightly-2026-12-28-a397cae`.

<!-- read-the-hud 1f9ba50e -->
## Jak czytać panel

Pierwszy wiersz pokazuje twoje FPS i 95. percentyl czasu klatek z ostatniej próbki, czyli najwyżej 2048 klatek. Drugi pokazuje pamięć procesu gry (RSS) i liczbę cząsteczek (FX). Na Linuksie i Androidzie `~` oznacza wartość szacunkową z `/proc/self/statm`. Panel i `/pulse stats` biorą ją z tego licznika, żeby nie przeglądać całej mapy pamięci w wątku renderowania ani serwera. Serwer wysyła krótkie podsumowanie mniej więcej raz na sekundę. Nieaktualny odczyt z serwera znika po czterech sekundach. F1 i F3 ukrywają panel.

- **TPS** to liczba ticków w danym czasie, najwyżej tyle, ile ustawiono na serwerze. **MSPT** to średni czas ostatnich ticków według silnika. Przy 20 TPS budżet wynosi 50 ms.
- **p95** serwera liczy się z najwyżej 100 ukończonych ticków. Około 95% zmierzonych ticków trwało co najwyżej tyle. Wysokie p95 przy niskiej średniej wskazuje na pojedyncze wolne ticki.
- **GEN** liczy przetworzone chunki, także te z gotowym terenem. Pokazuje średnią liczbę chunków na sekundę pracy albo `II`, gdy zadanie jest wstrzymane.

Każdy może wpisać `/pulse` lub `/pulse stats`, żeby zobaczyć wyniki serwera razem z pamięcią jego procesu. W grze jednoosobowej serwer działa w tym samym procesie co gra.

<!-- profile-a-slowdown 969a880a -->
## Znajdź przyczynę spowolnienia

Te polecenia wymagają poziomu operatora 2 albo włączonych kodów w grze jednoosobowej. Zacznij nagrywać tuż przed tym, jak wywołasz problem.

```text
/pulse profile start
/pulse profile report
/pulse profile stop
```

Domyślne nagranie trwa 200 ticków, czyli około dziesięciu sekund przy 20 TPS. Krótsze ustawisz liczbą od 1 do 200 ticków, na przykład `/pulse profile start 5`. Raport przeczytasz w trakcie nagrania albo po nim. `stop` kończy je wcześniej i pokazuje podgląd. Ostateczne czasy funkcji modów zobaczysz, gdy Horizon opróżni bufory: wpisz wtedy `/pulse profile report` jeszcze raz. Naraz może trwać tylko jedno nagranie. Nowe zastępuje poprzedni raport.

Pulse wymienia do trzech najdroższych funkcji modów, a do tego najdroższy etap ticka, typ moba, typ encji bloku i chunk według czasu encji bloków. Ukończone nagrania pokazują średnie na tick. Czasy mogą się nakładać. Podsumowanie zostaje na twoim komputerze.

Horizon zbiera do 4096 wywołań na wątek, a bufory opróżnia co dziesięć ticków albo na końcu nagrania. W trakcie nagrania, a także gdy części wywołań brakuje, Pulse pokazuje średni czas jednego zapisanego wywołania funkcji i liczbę próbek (`n`). Pozostałe wiersze nadal podają czas na tick. Jeśli brakuje wywołań, wpisz podczas spowolnienia `/pulse profile start 1` i ponownie otwórz raport. W bardzo zajętym wątku bufor może się przepełnić nawet w ciągu jednego ticka.

<!-- pregenerate-chunks 99b42bf2 -->
## Wygeneruj chunki na zapas

```text
/pulse pregen start 256
/pulse pregen status
/pulse pregen pause
/pulse pregen resume
/pulse pregen cancel
```

Pierwsze polecenie przygotowuje kwadrat 33 × 33 chunki w wymiarze, w którym je wpisujesz. Promień podajesz **w blokach**, od 16 do 8192, a Pulse zaokrągla go w dół do pełnych chunków. Środek to domyślnie twoja pozycja, a z konsoli punkt odrodzenia świata. Inny środek podasz na przykład tak: `/pulse pregen start 256 -512 128` dla X = −512, Z = 128. Przed startem Pulse sprawdza, czy cały kwadrat mieści się w granicach świata. Zanim zlecisz duży obszar, sprawdź wolne miejsce na dysku.

Pulse korzysta z asynchronicznych zleceń chunków w Horizon. Trzyma do 192 biletów, czyli rezerwacji chunków, z czego najwyżej 32 oczekujące, i zleca najwyżej osiem na tick. Przestaje zlecać nowe, gdy średni koszt ticka dojdzie do 80% budżetu albo hostowi skończy się czas. Wczytane chunki mają jeszcze 40 ticków na obliczenie światła, zanim zostaną zwolnione. Zapisem zajmuje się Horizon. Ukończenie liczy zwolnione zlecenia i nie sprawdza na dysku każdego chunka.

`/pulse pregen status` pokazuje, ile zleceń czeka oraz ile wczytanych chunków czeka na światło albo na swoją kolej do zwolnienia. Jeśli w ostatnim ticku serwer doszedł do progu obciążenia, skończył mu się czas albo zlecenie zostało odrzucone, polecenie wyjaśni, skąd przerwa. Publiczne `/pulse stats` zostaje krótkie.

Przy obciążeniu 80% i większym Pulse sprawdza każde zlecenie co tick przez pierwsze osiem ticków, a potem raz na cztery ticki. Gotowy chunk może więc zostać zauważony do trzech ticków później. 40 ticków zwłoki liczy się od chwili zauważenia. Gdy obciążenie spadnie, Pulse od razu sprawdza wszystkie zaległe zlecenia, a bilet sprawdza zawsze w ticku, w którym mija jego termin. W symulacji z 32 starszymi zleceniami, które nadal czekały po 100 przeciążonych tickach, liczba sprawdzeń spadła z 3200 do 800.

Naraz działa tylko jedno zadanie Pulse. Wstrzymanie zwalnia jego bilety. Wznowienie ponawia niedokończoną część. Odrzucone, brakujące lub przeterminowane zlecenie nigdy nie przesuwa wskaźnika postępu. Powtarzające się odmowy albo zastój wstrzymują zadanie. Anulowanie nie usuwa wygenerowanego terenu. Przy normalnym zamknięciu świat zapisuje ukończony początek zadania w `horizon-mod-data/pulse/pregen.txt`. Po ponownym otwarciu świata zadanie czeka wstrzymane, aż wpiszesz `/pulse pregen resume`. Pulse sprawdza wtedy granicę jeszcze raz, ponownie zleca niedokończony teren i mierzy prędkość od początku nowej sesji. Awaria gry może skasować wskaźnik postępu. W takim razie powtórz polecenie z tym samym środkiem i promieniem.

Pulse działa niezależnie od przełącznika `/pregen` wbudowanego w Horizon.

<!-- rendering-and-server-work 42abe406 -->
## Renderowanie i praca serwera

Pulse nie zmienia grafiki, zasięgu symulacji ani zasięgu renderowania. W **Opcje → Mody → Konfiguracja → Pulse** ustawisz panel, sześć zwykłych optymalizacji, pomiar GPU i trzy opcje eksperymentalne. Pomiar i eksperymenty są domyślnie wyłączone. Wycofane ustawienia adaptacyjne i `/pulse view` nic już nie robią. Skyreach ma osobne ustawienia odległego terenu i one nadal działają.

- **Deszcz i śnieg** są grupowane według kolumn, a potem Pulse buduje jeden bufor wierzchołków w kolejności Horizon, najpierw deszcz. Rodzaj opadu w mokrym biomie zapamiętuje tylko wtedy, gdy zgadzają się pozycja bloku, temperatura biomu i modyfikator zamarzania. Wysokość dachu, biom i światło odczytuje co klatkę, więc po zbudowaniu schronienia deszcz nadal przestaje padać do środka.
- **Test zasłonięcia na GPU przy ruchu kamery** daje Horizon kolejną szansę na znalezienie zasłoniętego terenu. Wystarczy obrót o 45° w poziomie lub 35° w pionie, 12 bloków w górę lub w dół albo 24 bloki w poziomie. Dzieje się to najwyżej raz na 12 klatek i tylko gdy poprzednio zasłonięte było mniej niż 10% terenu. O tym, czy karta, scena i liczba rysowanych elementów się nadają, nadal decyduje oryginalna ścieżka renderowania. Po rysowaniu flaga wraca do poprzedniej wartości, także po błędzie. Na otwartym terenie taki test kosztuje trochę czasu GPU.
- **Częściowa przebudowa po zmianach światła** porównuje nadchodzące światło z kolumną, gdy lokalne zmiany światła są już wykonane. Pomija niezmienione sekcje, a pakietu powtórzonego w całości w ogóle nie dekoduje. Do ośmiu zmienionych sekcji dostaje dokładne marginesy siatki o szerokości dwóch bloków, nawet w wysokim pakiecie. Zmiana w środku sekcji może oznaczyć jedną sekcję zamiast 27. Zmiana na granicy oznacza też sekcje sąsiednie. Od dziewiątej zmiany działa [dekodowanie spakowane](BENCHMARKS.md#repeated-light-packets). Przy nietypowej długości kanału pracę przejmuje dekoder Horizon. Gęste pakiety, sekcje z własną geometrią i własne funkcje barwienia przebudowują się z zapasem. Wyłączenie opcji przywraca zwykły dekoder warstw. Gdy jakiś mod pokazuje w świecie bloki widmo, sekcje wybiera sam Horizon.
- **Priorytet sekcji w kierunku lotu** przewiduje ruch do ośmiu ticków naprzód w światach wyższych niż 32 sekcje. Gdy wznosisz się lub spadasz o 0,5–5 bloków na tick, środek priorytetu zakolejkowanej partii przesuwa się najwyżej o jedną sekcję. Limit wysyłanych bajtów, liczba aktualizacji, oczekujące siatki i promień widoku się nie zmieniają. Małe partie do natychmiastowego wysłania omijają kolejkę.
- Gdy działa **Priorytet sekcji w kierunku lotu**, a wczytane kolumny są te same, Pulse w wysokich światach poprawia odległości bezpośrednio w kolejce. Inna mapa chunków, nieaktualne wpisy, duża nowa partia albo nadmiar miejsca w kolejce uruchamiają zwykłą przebudowę Horizon. Bez limitu bajtów zakolejkowane sekcje idą prosto do zwykłego wysyłania, bez drugiego wyszukiwania.

<!-- shaders-and-distant-terrain cc47c21a -->
### Shadery i odległy teren

Te funkcje działają na zwykłej wersji Horizon. Pulse co klatkę sprawdza nazwę uruchomionej paczki w jej manifeście. Obsługuje **Skyreach** i **Scarry Christmas**, w wersji zwykłej i z ray tracingiem. Żadna z tych paczek nie jest wymagana.

- **Optymalizuj Skyreach i Scarry Christmas na GPU** jest domyślnie włączone. Zmień `shader_gpu`, a potem przeładuj paczkę albo uruchom grę ponownie. W wątku wczytywania Horizon Pulse sprawdza ID zatwierdzonej paczki, jej wersję, wspólny kod i wersje poszczególnych plików, a dopiero potem zmienia kod WGSL w pamięci. Zainstalowanych plików i manifestu nie rusza. Nieznana wersja zachowuje swój oryginalny kod.
  - Teren i odległe kafle sprawdzają, czy woda lub rośliny się poruszają, zanim policzą wiatr i pogodę. Powyżej najwyższego możliwego cienia chmur shader pomija oba odczyty tekstury cieni. Odległe odbicia sprawdzają, gdzie kończy się zanikanie ustawione w paczce, zanim zdekodują powierzchnię.
  - W Skyreach każda grupa 8×8 współdzieli do 49 zdekodowanych komórek Weatherfront. Każdy piksel nadal pobiera te same 16 próbek w tej samej kolejności. Inny rozmiar grupy zachowuje oryginalny shader.
  - Mgła używa ponownie szumu z tego samego punktu na promieniu. W Skyreach promień biegnący w górę może się zatrzymać nad mgłą, gdy smugi światła są wyłączone. Próbki w całości zacienione nadal wliczają się do mgły. Poświaty lamp i rozbryzgi wodospadów liczą się osobno. Filtr 4×4 sprawdza wszystkie 16 próbek w oryginalnej kolejności, a dla pikseli nieba pomija odczyt cieni w zakamarkach, z którego i tak nie korzystają. Położenie próbek, liczba kroków, zasięg LOD i odległości renderowania się nie zmieniają.
  - Skyreach sprawdza poprzednią klatkę, zanim połączy ją z bieżącą. Pulse znajduje najbliższą i najdalszą z tych samych 16 próbek w postaci spakowanej, a dekoduje tylko te dwie odległości. Filtry wieku i koloru zostają bez zmian.
  - Obecny Skyreach używa już funkcji w dwóch miejscach, w których przygotowuje oświetlenie. Na macOS Pulse wstawia globalne konstruktory w kod tylko w starszych obsługiwanych wersjach Skyreach i w Scarry Christmas. Ta poprawka zgodności działa także przy wyłączonym `shader_gpu`. Wymaga obu oryginalnych plików oświetlenia, więc nie rusza własnego oświetlenia ani wersji z ray tracingiem.
- **Szybsze przygotowanie oświetlenia bytów w Skyreach i Scarry Christmas** dopisuje ID materiałów w kolejności rysowania, jeśli poprzedni model kończy się przed nową geometrią. Pulse osobno sprawdza strumienie wierzchołków z CPU i z GPU. Nakładające się zakresy i nieaktualne oznaczenia przechodzą przez pełne wyszukiwanie Horizon. Opcja jest domyślnie włączona. Inne paczki korzystają ze zwykłej ścieżki Horizon.
- **Wspólny budżet wysyłania terenu i LOD** rezerwuje czas dla czekających odległych kafli, gdy działa jedna z tych paczek, a przygotowanie ostatniej klatki zajęło procesorowi co najmniej 8 ms. W takiej klatce automatyczna kolejka bliskiego terenu dostaje najwyżej 1,5 ms. Część wysyłania może przejść na późniejsze klatki. Opcja nie rusza ręcznych limitów, partii natychmiastowych, wejść do świata, teleportacji ani kolejek od 128 sekcji wzwyż. Nigdy nie usuwa zakolejkowanych siatek, nie zmienia opcji shadera i nie przesuwa granicy LOD.
- **Pomiar GPU shaderów Skyreach i Scarry Christmas** prosi Horizon, by mierzył przebiegi shadera, dopóki widać panel Pulse. Ukrycie panelu klawiszem F1 albo otwarcie ekranu debugowania wstrzymuje próbkowanie Pulse od następnego ticka klienta. Odstęp próbkowania Horizon oraz pomiary uruchomione przez F3 lub nagrywanie zostają bez zmian. Po pierwszych próbkach wiersz GPU pokazuje przebieg o najwyższej medianie czasu, w milisekundach. Wiersza nie ma, jeśli karta nie udostępnia znaczników czasu albo paczka nie ma odczytów. Gdy klatki wysyła osobny wątek, **Submit p95** pokazuje 95. percentyl czasu, przez który wątek gry czekał na poprzednie wysłanie, zanim wywołał renderer. Wlicza też klatki bez czekania i próbkuje do 2048 klatek na sekundę. W tym czasie mogą się mieścić opóźnienia sterownika i ekranu. Czasy przebiegów GPU mogą się nakładać na to czekanie. Sam pomiar też kosztuje, więc wyłącz go po diagnozie.
- **Skyreach + Weatherfront** pojawia się, gdy aktywny shader Skyreach dostaje wersjonowane dane pogodowe z Weatherfront. Pulse tylko odczytuje znacznik i nie zapisuje niczego w parametrach shadera. Mgłą, cieniami, siatkami światła i pogodą nadal sterują paczki.
- Przy lokalnych zmianach światła Pulse łączy kolejne zmiany w jednej kolumnie. Gdy duża zmiana przeskakuje między sąsiednimi kolumnami na wielu piętrach, zapamiętuje w tej partii dokładne współrzędne do 64 kolumn. Kolizje trafiają do oryginalnego zbioru docelowego. Działa to z oboma planistami LOD, także ze źródłami, które proszą o każdy nowy chunk.

<!-- shared-and-server-optimizations fbe55bd7 -->
### Optymalizacje wspólne i serwerowe

- Aktualizacja światła w wysokiej kolumnie (ponad 32 sekcje) przechodzi tylko po ustawionych bitach masek pakietu. Puste warstwy światła nadal kasują stare światło. Brakujące warstwy nadal go nie ruszają. Pełne pakiety światła porównują większe fragmenty naraz, gdy sprawdzają, czy warstwa jest jednolita.
- Przy przebudowie z zapasem Pulse łączy zmienione sekcje i ich sąsiadów w pionie w jedną maskę bitową, a potem dodaje ją do każdej z dziewięciu kolumn. Przy 215 zmienionych sekcjach to dziewięć zmian w mapie zamiast 5787. Wszystkie sekcje oznaczone wcześniej do przebudowy pozostają oznaczone. Przebudowuje się ta sama geometria, a silnik nadal dostaje oryginalną listę zmian.
- Gdy serwer zwalnia wiele chunków naraz, wyjścia komparatorów, leje i poruszane bloki przegląda tylko raz. Przy ośmiu lub więcej zwalnianych chunkach i co najmniej 32 wpisach w tablicy Pulse używa maski bitowej o wielkości 512 bajtów, jeśli współrzędne mieszczą się w 64 × 64 chunkach. Każdy bit oznacza dokładnie jedną kolumnę. Luki między nimi zostają wczytane. Szersze partie używają zbioru z haszowaniem, a pojedyncze chunki zwykłego porównania. Test sprawdza pozostałe wpisy i kolejność tłoków w 210 partiach, także z powtórzeniami i ujemnymi współrzędnymi.
- Szukanie piorunochronu sprawdza tylko sekcje w pionowym promieniu 128 bloków włącznie, najwyżej 17 na kolumnę. Dokładna odległość, wysokość powierzchni i kolejność przy remisie zostają zachowane.
- Pregeneracja śledzi najwyżej 32 oczekujące miejsca, osobno od 192 trzymanych biletów. Gotowe bilety czekają pełne 40 ticków i wychodzą po kolei.

<!-- tall-levels f9f0a5f7 -->
### Wysokie światy

Pulse używa prawdziwych wysokości kolumn i przesunięć w pakietach, razem z dopełnieniem. Nie zakłada niczego o szczelnych podłogach, niebie pod ziemią ani o tym, jak szybko porusza się kamera.
