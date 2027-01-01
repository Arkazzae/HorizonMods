<!-- intro ac11396e -->
Idź za sercem na pasku lokalizatora, żeby uratować kogoś z drużyny. Jeśli zginiesz, wróć po swoje rzeczy pod współrzędne z czatu. Nawet gdy kości są już pod ziemią, przedmioty nadal tam są.

Lifeline działa samodzielnie. Zainstaluj go **u hosta i u każdego gracza**, do Minecrafta 26.4.1 na Horizon `nightly-2026-12-28-a397cae`. Nie łącz go z innym modem, który obsługuje te same śmierci lub zbiera ten sam łup.

![Powalony gracz z czerwonym konturem i serce na pasku lokalizatora nad paskiem podręcznym](../../docs/lifeline.webp)

<!-- controls 089697e2 -->
## Sterowanie

| Działanie | Domyślne sterowanie |
| --- | --- |
| Podnieś gracza | Wyceluj w niego i przez 5 sekund trzymaj **Użyj** (prawy przycisk). |
| Poddaj się, gdy leżysz | Trzymaj **U** przez 2 sekundy. Klawisz zmienisz w menu **Sterowanie**. |
| Przejrzyj rzeczy | **Użyj** na ciele lub odsłoniętym szkielecie. |
| Zabierz wszystko, co się zmieści | **Kucnij + Użyj** na ciele lub odsłoniętym szkielecie. Reszta zostaje na miejscu. |
| Odkop zakopane rzeczy | **Użyj** na kopcu z łopatą w głównej ręce, a potem zabierz rzeczy z odsłoniętego szkieletu. |

<!-- rescue ed1ebd85 -->
## Ratunek

Po śmiertelnym ciosie masz **60 sekund**, żeby odczołgać się w bezpieczne miejsce i poczekać na pomoc. Wyjście z gry i powrót nie zmieniają pozostałego czasu. Przy obrażeniach od pustki i granicy świata oraz przy wymuszonej śmierci, na przykład przez `/kill`, czasu na ratunek nie ma.

Szukaj czerwonego serca na dole ekranu. Strzałki przy brzegach pokazują, w którą stronę się obrócić. W ostatniej ćwiartce odliczania serce pulsuje szybciej. Gdy ktoś zaczyna pomagać, zastępuje je zielony krzyż. Jeśli miejsce paska lokalizatora zajmie doświadczenie lub ładowanie skoku wierzchowca, same znaczniki przeniosą się nad rzędy ze stanem postaci. Kontury powalonych graczy widać przez ściany, jeśli są w tym samym wymiarze i na tyle blisko, że twoja gra ich śledzi. Własnego konturu nie widzisz w widoku z pierwszej osoby.

Podejdź na **3,5 bloku**, tak żeby nic nie zasłaniało ci leżącego. Naraz pomagać może tylko jedna osoba. W tym czasie odliczanie stoi. Puszczenie **Użyj**, obrażenia, wyjście poza zasięg lub utrata widoku zerują postęp.

Udany ratunek przywraca **trzy serca** i daje trzy sekundy ochrony. Jeśli padniesz znowu w ciągu pięciu minut, na pomoc masz 30 sekund.

<!-- gear-recovery b42313c9 -->
## Odzyskiwanie rzeczy

Wymiar i współrzędne znajdziesz na czacie. Po śmierci w pustce Lifeline bierze ostatnie zapisane miejsce z gruntem pod nogami, jeśli takie ma. **Domyślnie rzeczy może zabrać każdy.** Host może [ograniczyć kopanie i zabieranie do właściciela](#host-settings).

| Czas od śmierci | Co znajdziesz |
| --- | --- |
| Od razu | Ciało w jednej z siedmiu póz. |
| 10 minut | Zwykły szkielet z gry w tej samej pozie. Nadal otworzysz go bezpośrednio. |
| 30 minut | Kopiec z wystającymi kośćmi. Odkop go raz, a szkielet zostanie odsłonięty, dopóki ktoś go nie opróżni. |

| Po 10 minutach | Po 30 minutach |
| --- | --- |
| ![Szkielet z gry rozciągnięty na ziemi po upadku](../../docs/lifeline-skeleton.webp) | ![Kopiec, z którego wystają czaszka i kość](../../docs/lifeline-buried.webp) |

Czas liczy zegar świata, także gdy chunk nie jest wczytany. Kopanie nie narusza terenu. **Rzeczy czekają, aż ktoś je zabierze.**

Poza zależy od przyczyny śmierci i otoczenia. Po upadku ciało leży rozciągnięte, po zamarznięciu jest skulone, a po utonięciu ręce unoszą się bezwładnie. Po śmierci w ogniu jedna ręka sięga do przodu. Po magii gracz może klęczeć. Czasem leży na plecach albo siedzi oparty o ścianę.

Ciało mieści **54 stacki** z nienaruszonymi komponentami przedmiotów. Nadmiar wypada jak zwykle. Założony plecak z modu [Trailbound](../trailbound) razem z zawartością albo lotnia z [Toys & Gadgets](../toysandgadgets) trafiają tam, gdzie reszta twoich rzeczy. Z włączonym `keep_inventory` zostają na plecach. Doświadczenia Lifeline nie rusza.

[Essentials](../essentials) blokuje przywrócenie ekwipunku, dopóki wszystkie twoje ciała nie są puste, także te w niewczytanych chunkach i po restarcie. Lifeline trzyma dla każdego ciała jeden pusty plik w `<world>/lifeline/recovery/<owner UUID>/`. Nazwa pliku to UUID ciała. Rób kopię tego folderu razem ze światem. Ciała ze starszych zapisów trafiają do indeksu, gdy po aktualizacji ich chunki wczytają się pierwszy raz.

<!-- player-settings 4ca8bf31 -->
## Ustawienia gracza

Otwórz **Opcje → Mody → Lifeline → Konfiguracja**. Zmiany dotyczą tylko twojego HUD-u i zapisują się w `config/lifeline/client.toml`. Domyślnie nad graczem nie ma znacznika.

| Ustawienie | Domyślnie | Co zmienia |
| --- | --- | --- |
| `compass` | `true` | Serca na pasku lokalizatora |
| `marker` | `2` | Znacznik nad graczem. `0` pokazuje serce i pasek, `1` tylko pasek, `2` ukrywa oba |
| `outline` | `true` | Kontury wokół powalonych graczy |
| `pulse` | `true` | Pulsowanie serca podczas czekania na pomoc |
| `waiting` | `"#f25562"` | Kolor podczas czekania |
| `helping` | `"#54ddae"` | Kolor podczas podnoszenia |

<!-- host-settings 4d318709 -->
## Ustawienia hosta

Otwórz świat raz, żeby powstał plik `config/lifeline/server.toml`. Zmień go i uruchom ponownie świat lub serwer. Czas liczy się w tickach gry, 20 na sekundę.

Jeśli grasz solo i chcesz ginąć od razu, mieć rzeczy tylko dla siebie i odsłonięte szkielety, których nigdy nie przykryje ziemia, zmień w tym pliku trzy linie.

```toml
downed = false
owner_only = true
skeleton_seconds = 0
```

| Ustawienie | Domyślnie | Działanie i dozwolony zakres |
| --- | --- | --- |
| `downed` | `true` | Włącza czas na ratunek |
| `bodies` | `true` | Zapisuje łup z nowych śmierci w ciałach |
| `owner_only` | `false` | Kopać i zabierać rzeczy może tylko właściciel |
| `poses` | `true` | Dobiera pozę do przyczyny śmierci. Po wyłączeniu ciało zawsze leży na plecach |
| `downed_seconds` | `60` | Czas na ratunek, 1–3600 sekund |
| `repeat_window_seconds` | `300` | Kto padnie znowu w tym czasie, ma o połowę krótsze odliczanie. 0–86 400 sekund, 0 wyłącza karę |
| `revive_seconds` | `5` | Jak długo trzymać **Użyj**, 0,5–120 sekund |
| `revive_health` | `6` | Punkty zdrowia po ratunku, 1–1024, nie więcej niż maksymalne zdrowie. Dwa punkty to jedno serce |
| `protection_seconds` | `3` | Ochrona po ratunku, 0–300 sekund |
| `reach_blocks` | `3.5` | Odległość ratowania, 1–6 bloków, nie więcej niż zasięg gracza |
| `body_seconds` | `600` | Czas od śmierci do szkieletu, 0–2 592 000 sekund. 0 zachowuje ciało na zawsze |
| `skeleton_seconds` | `1200` | **Dodatkowy** czas od szkieletu do zakopania, 0–2 592 000 sekund. 0 wyłącza zakopywanie |

Jeśli w pliku jest błędny TOML, nieznany klucz lub wartość spoza zakresu, Lifeline zapisuje błąd w dzienniku i używa wartości domyślnych z `owner_only = true`.
