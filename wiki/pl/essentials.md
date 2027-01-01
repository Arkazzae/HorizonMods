<!-- intro ef0825f0 -->
Essentials daje gospodarzowi świata kontrolę nad podróżami, snem, dostępem do wymiarów, pojawianiem się mobów i odzyskiwaniem ekwipunku. Ustawienia należą do bieżącego świata. Serwer sprawdza uprawnienia jeszcze raz w chwili, gdy działanie ma się wykonać.

<!-- install-and-start 59e5e189 -->
## Instalacja i pierwsze kroki

Gracze, którzy dołączają, korzystają z wbudowanych okien bez instalowania Essentials. Inne mody mają własne wymagania.

- Wpisz `/essentials help`, żeby zobaczyć swoje polecenia, opóźnienia i limity. `/qol` to krótsza nazwa `/essentials`.
- Język komunikatów i menu zmienisz przez `/essentials lang pl` lub `/essentials lang en`. Domyślny jest angielski. Nazwy poleceń i klucze ustawień pozostają takie same.
- Jako właściciel lub administrator otwórz `/essentials admin`. Wybierz **Sen**, wpisz `30%`, sprawdź zmianę i kliknij **Zastosuj**. Przy pięciu uprawnionych graczach spać musi teraz dwóch. Otwórz panel ponownie, żeby zobaczyć aktualną wartość.

Jeśli okna nie działają, użyj odpowiednich poleceń na czacie. W konsoli serwera dedykowanego pomiń ukośnik na początku. Każdy podgląd podaje polecenie `essentials apply <token>`, ważne przez 60 sekund i tylko dla tego, kto go otworzył. Nowy podgląd zastępuje poprzedni. Odrzucisz go przez `essentials apply cancel`. Jeśli w tym czasie ktoś zmieni te same ustawienia, potrzebny jest nowy podgląd.

<!-- harvesting-with-breakfall 22602ba9 -->
## Zbieranie z modem Breakfall

TreeCapitator i CropCapitator są teraz w modzie [Breakfall](../breakfall), który dodaje też VeinMiner. **Jeśli używasz ich w Essentials, przy aktualizacji zainstaluj u hosta pasującą wersję Breakfall.** Dotychczasowe wyjątki dla ról i graczy nadal działają.

Otwórz `/breakfall`, żeby wybrać narzędzia. Kucnij, żeby zniszczyć pojedynczy blok. Host może przyznać lub odebrać `treecapitator`, `cropcapitator` i `veinminer` w panelu **Uprawnienia**. Własne ustawienie gracza nie obejdzie zakazu hosta.

<!-- sorting-and-quick-transfers 2da72830 -->
## Sortowanie i szybkie przenoszenie

Otwórz ekwipunek, skrzynię, podwójną skrzynię, beczkę, shulkerową skrzynię lub plecak z modu Trailbound. Z **pustym kursorem** kliknij prawym przyciskiem poza oknem, żeby otworzyć **Przedmioty**. To okno wysyła serwer, więc niczego nie musisz instalować u siebie.

| Działanie | Skrót |
| --- | --- |
| Posortuj 27 głównych pól ekwipunku, także przy otwartej skrzyni | Najedź na 1. pole paska podręcznego i naciśnij **1** albo wpisz `/qol sort` na czacie |
| Posortuj tylko otwarty pojemnik | Najedź na 2. pole paska podręcznego i naciśnij **2** |
| Otwórz Przedmioty z czatu | `/qol storage` |

Sortowanie grupuje przedmioty według ID i łączy stacki, które mają identyczne komponenty i zużycie. Zbroja, pasek podręczny, pola wytwarzania i druga ręka zostają bez zmian.

Wybierz kierunek, na przykład **Założony plecak → Pojemnik**, a potem **Przenieś wszystko** lub **Przenieś pasujące**. Pasujące to tylko przedmioty o takich samych właściwościach jak te, które już są w miejscu docelowym. Oba tryby najpierw uzupełniają istniejące stacki, a nadmiar zostawiają tam, gdzie był. Jeśli nie masz założonego plecaka z modu Trailbound, przed otwarciem skrzyni wybierz na pasku podręcznym shulkerową skrzynię, a posłuży jako drugi pojemnik. Plecak i shulkerową skrzynię możesz też posortować osobno. Filtry plecaków nadal działają.

Okno odczytuje aktualny stan pól na serwerze w chwili, gdy klikasz. Każda operacja wykonuje się w całości albo wcale. Zamknięcie lub podmiana pojemnika unieważnia jego okno. Zanim spróbujesz ponownie, odłóż stack trzymany na kursorze.

Gracze domyślnie mają uprawnienie `storage`. Host może je przyznać lub odebrać w panelu **Uprawnienia**.

<!-- travel 90833ab3 -->
## Podróże

| Polecenia | Działanie |
| --- | --- |
| `/sethome [name]`, `/home [name]`, `/homes`, `/delhome <name>` | Domyślnie trzy prywatne domy na gracza. Bez podanej nazwy używany jest `default`. Nadpisanie i usunięcie trzeba potwierdzić. |
| `/spawn`, `/setspawn` | Podróż do punktu odrodzenia świata albo do osobnego celu w Overworldzie, który wyznacza host. Kotwice odrodzenia, łóżka i śpiwory działają jak zwykle. |
| `/tpa <player>`, `/tpahere <player>` | Poproś o wizytę u gracza albo zaproś go do siebie. Pytanie pokazuje, kto się przeniesie. Naraz może czekać jedna wysłana prośba. |
| `/tpaccept [sender]`, `/tpdeny [sender]`, `/tpcancel`, `/tptoggle` | Zgódź się jednorazowo, odmów, anuluj swoją prośbę albo wycisz przychodzące. Gdy czeka kilka próśb, podaj nadawcę. |
| `/essentials tp <player>`, `/essentials tp <player> <target>`, `/essentials tp <player> <x> <y> <z>` | Przenieś się do gracza albo przenieś gracza do kogoś innego lub na bezwzględne współrzędne w wymiarze, w którym jest. |
| `/tphere <player>`, `/essentials tphere <player>` | Sprowadź kogoś do siebie. Wymaga uprawnienia do bezpośredniej teleportacji. |
| `/setwarp <name>`, `/delwarp <name>`, `/warp <name>`, `/warps` | Opcjonalne publiczne cele podróży. Włącz te polecenia, których potrzebujesz. |
| `/back`, `/afk` | Opcjonalny powrót na początek ostatniej udanej podróży Essentials i tymczasowe wyłączenie z liczenia śpiących. Ruch kończy AFK. |

Nazwy domów i warpów oraz etykiety kopii mają 1–24 znaki: litery ASCII (bez polskich znaków), cyfry, podkreślenia lub łączniki. Wielkość liter nie ma znaczenia. Bezpośrednia teleportacja jest na początku tylko dla administratorów. Przenoszenie innych wymaga też `move_others`.

Podróż zwykle trwa trzy sekundy. Ruch lub obrażenia przerywają odliczanie. Essentials sprawdza granicę świata i szuka w pobliżu twardego gruntu z dwoma wolnymi blokami nad nim. Na śniegu mierzy wolne miejsce od poziomu, na którym stopy opierają się na warstwach. Sypki śnieg jest niebezpieczny. Na wczytanie terenu Essentials czeka do dziesięciu sekund, a 30-sekundową przerwę nalicza dopiero po dotarciu na miejsce. Bezpośrednia teleportacja administratorów domyślnie nie ma opóźnienia ani przerwy. Domy i prośby działają na początku tylko w obrębie jednego wymiaru. Podróż na spawn i bezpośrednia teleportacja mogą prowadzić do innego.

**Nowe światy z modem Trailbound.** Jeśli przy pierwszym tworzeniu ustawień Essentials jest zainstalowany Trailbound, `/home` ma 600 sekund przerwy. Prośby `/tpa` i `/tpahere` mogą domyślnie wysyłać tylko administratorzy. Odpowiadać może nadal każdy. Te zasady zmienisz w panelach Podróże i Uprawnienia. Późniejsza instalacja lub usunięcie moda nie zmienia zapisanych ustawień.

Żeby wprowadzić te same zasady w istniejącym świecie, sprawdź podgląd i potwierdź każde polecenie osobno. Wyjątki dla pojedynczych graczy nadal mają pierwszeństwo.

```text
/essentials config home.cooldown 600
/essentials access role player tpa deny
/essentials access role player tpahere deny
/essentials access role moderator tpa deny
/essentials access role moderator tpahere deny
```

**Polecenia z gry.** Domyślnie `/tp` i `/teleport` obsługuje Minecraft. Serwer dedykowany może włączyć `takeover` i zastąpić oba składnią Essentials. Najpierw przejrzyj istniejące bloki poleceń, funkcje i automatyzacje. Essentials przyjmuje nazwy graczy i współrzędne bezwzględne. Odrzuca selektory, współrzędne względne, bloki poleceń, wywołania z funkcji i podszywanie się pod graczy przez `execute as`. W LAN i w grze jednoosobowej zostają polecenia z gry. Zasady wymiarów działają osobno, przy wejściu gracza.

<!-- live-settings 041e90da -->
## Ustawienia na żywo

Otwórz w panelu **Podróże**, **Sen**, **Wymiary**, **Moby** lub **Ekwipunek** albo wpisz `/essentials config <key> [value]`. Bez wartości polecenie tylko pokaże ustawienie. Sprawdź i zastosuj każdą zmianę, zanim zaczniesz następną.

| Klucz | Wartości i ustawienia domyślne |
| --- | --- |
| `sleep` | `vanilla`, stała liczba od 1 do 65 535 albo od `1%` do `100%`. Procenty zaokrąglają się w górę. Stała liczba nie przekroczy liczby uprawnionych graczy. |
| `nether`, `end` | Domyślnie `open` (otwarty), `restricted` tylko dla graczy z odpowiednim uprawnieniem albo `closed` (zamknięty). |
| `homes_limit`, `ttl` | 1–100 domów, na początku 3. Prośby są ważne 5–600 sekund, na początku 60. |
| `<command>.enabled` | `on` lub `off`. Polecenia warpów, `back` i `afk` są na początku wyłączone. |
| `<action>.delay`, `<action>.cooldown` | Odpowiednio 0–300 i 0–86 400 sekund. |
| `<action>.cross`, `<action>.movement`, `<action>.damage` | Zezwala na zmianę wymiaru, przerywa przy ruchu, przerywa po obrażeniach. Każde przyjmuje `on` lub `off`. |
| `mob.<name>`, `mobs.<group>` | `off`, `on` albo częstość od `0%` do `400%`, na początku `100%`. Zobacz [Pojawianie się mobów](#mob-spawning). |
| `takeover` | Domyślnie `off`. Serwery dedykowane mogą nim zastąpić polecenia teleportacji z gry. |
| `copies`, `interval` | 1–100 zwykłych kopii na gracza, na początku 10. Kopie automatyczne co 1–1440 minut przy 20 TPS. Zero wyłącza harmonogram i jest wartością domyślną. |

Działania to `home`, `spawn`, `tpa`, `tpahere`, `tp`, `tphere`, `warp` i `back`. Na przykład `/essentials config home.delay 5` zmienia odliczanie przed powrotem do domu. Ustawienia bezpośredniej teleportacji obejmują polecenia Essentials i te, które mod przejmie na serwerze dedykowanym.

Liczba potrzebnych śpiących zależy od graczy, których Horizon uznaje za uprawnionych w danym wymiarze. Widzowie jej nie podnoszą. Reguła gry `players_sleeping_percentage` powyżej 100 całkiem wyłącza pomijanie nocy. Panel pyta wtedy osobno, czy ustawić ją na 100. To samo zrobi polecenie `/essentials config sleep_enable on`.

Zamknięcie wymiaru zachowuje jego teren, portale i domy. Podgląd pokazuje, ilu graczy wróci do Overworldu i gdzie mają wylądować. Zmiana tej grupy lub miejsca unieważnia podgląd. Kontrola wejścia obejmuje też portale, podróże widzów, logowanie i odrodzenie. Wyjść można zawsze. Jeśli ktoś jest w wymiarze, a nie ma dokąd go bezpiecznie odesłać, przed zamknięciem trzeba wyznaczyć bezpieczny spawn. Jeśli miejsce powrotu stanie się później niebezpieczne, gracz, którego nie da się odesłać, może zostać rozłączony, dopóki host tego nie naprawi.

<!-- mob-spawning 96d931e7 -->
## Pojawianie się mobów

Otwórz **Moby** w `/essentials admin`, żeby wyłączyć moba lub zmienić, jak często się pojawia. Wybierz grupę, a potem moba, albo wpisz nazwę, na przykład `polar bear`. Te same ustawienia zmienisz poleceniami. Zastosuj każdy podgląd, zanim przejdziesz do następnego.

```text
/essentials config mob.creeper off
/essentials config mob.deepwild:moss_snail 200%
/essentials config mobs.monster 50%
```

- Grupy z gry to `monster`, `creature`, `ambient`, `axolotls`, `underground_water_creature`, `water_creature` i `water_ambient`. Każdy zainstalowany mod z własnymi mobami to kolejna grupa, na przykład `mobs.deepwild`.
- Częstość grupy z gry zmienia, ile jej mobów mieści się w świecie naraz. Częstość pojedynczego moba zmienia, jak często wypada właśnie on. Jego miejsce może zająć inny mob z grupy, więc jeśli chcesz mieć mniej mobów w sumie, obniż częstość grupy.
- Obie częstości się mnożą. Mob z `50%` w modzie z `50%` pojawia się cztery razy rzadziej. Łączna częstość nie przekroczy `400%`.
- Częstości obejmują też patrole, oblężenia, fantomy i wędrownych handlarzy. Przyzywacze potworów przestają działać tylko wtedy, gdy sam mob jest `off`. Częstość grupy ani inne wartości ich nie ruszają.
- Jaja przyzywające, `/summon`, rozmnażanie, najazdy i przyzywacze prób działają zawsze. Moby, które już są w świecie, zostają.
- Poniżej `100%` w nowych chunkach jest mniej zwierząt, ale powyżej nigdy nie ma dodatkowych.
- Na liście nie ma bossów, golemów, osadników ani mobów, które pojawiają się tylko przy wydarzeniu lub w strukturze.

Częstości zwierząt z modów [Deepwild](../deepwild) i [Snowbound](../snowbound) wymagają wersji tych modów zbudowanych razem z Essentials. Zwierzęta nadal trzymają między sobą odstęp, więc wysoka częstość szybciej zapełnia okolicę, ale nie robi w niej tłoku.

<!-- permissions-and-history 53f42617 -->
## Uprawnienia i historia

W panelu **Uprawnienia** podaj aktualną nazwę gracza lub UUID. Są trzy role: `player`, `moderator` i `admin`. Moderatorzy zaczynają z prawami gracza. Właściciel świata jednoosobowego i operatorzy od poziomu 3 zaczynają jako administratorzy. Host, operatorzy poziomu 4 i konsola serwera dedykowanego zawsze mogą zmieniać konfigurację i odzyskać dostęp.

Wyłączone polecenie pozostaje wyłączone. Poza tym wyjątek dla gracza jest ważniejszy od wyjątku dla roli, a ten od wartości domyślnej. `reset` przywraca dziedziczenie. Każde polecenie ma uprawnienie o tej samej nazwie. Dodatkowe uprawnienia to `move_others`, `nether`, `end`, `bypass`, `config`, `access`, `inspect`, `save`, `restore` i `history`. Administratorzy mają je domyślnie, oprócz `bypass`, które wpuszcza nawet do zamkniętego wymiaru. Uprawnienie `access` dawaj tylko zaufanym administratorom.

Żeby moderator mógł przeglądać ekwipunki, ale nie mógł ich przywracać, wpisz kolejno te linie i po każdej zastosuj podgląd.

```text
/essentials access assign Alex moderator
/essentials access role moderator inspect allow
/essentials access player Alex restore deny
```

- `/essentials access player Alex` pokazuje obowiązujące prawa i skąd się biorą. `/essentials access assign Alex reset` przywraca rolę automatyczną.
- `/essentials history` pokazuje 20 ostatnich zmian ustawień. Stan sprzed zmiany obejrzysz przez `/essentials history <revision>`. Host, operatorzy poziomu 4 i konsola mogą otworzyć podgląd cofnięcia przez `/essentials history <revision> restore`. Przywraca on całą wersję ustawień, razem z warpami i przypisanymi rolami.
- `/essentials history activity` pokazuje ostatnie działania na ekwipunkach i zmiany reguły gry o śnie. Przywrócenie wersji ustawień nie rusza reguły gry ani danych graczy.

<!-- inventory-recovery 8336a947 -->
## Odzyskiwanie ekwipunku

1. Zapisz ręczną kopię przez `/essentials inv save Alex before_event`. Etykieta jest opcjonalna.
2. Wpisz `/essentials inv list Alex`, a potem `/essentials inv preview Alex 3` z numerem wybranej kopii.
3. Sprawdź pola zmienione i wyczyszczone. Zajrzyj do skrzyń i niewczytanych grobów, czy przedmioty nie są już gdzie indziej.
4. Użyj `/essentials inv restore Alex 3` i potwierdź. Przywracanie wymaga uprawnień `inspect` i `restore`. Zmiana ekwipunku unieważnia podgląd.
5. Wynik podaje numer osobnej kopii ratunkowej. Przywróć ją, żeby cofnąć ostatnią podmianę. Każda udana kopia sprzed przywrócenia zastępuje poprzednią kopię do cofania.

Gracz musi być online i żywy, z zamkniętymi pojemnikami i pustym kursorem. Przywrócenie podmienia naraz wszystkie 41 standardowych pól, także pasek podręczny, zbroję, drugą rękę i puste pola. Brakujące przedmioty, nieczytelne komponenty i uszkodzona zawartość pojemników zatrzymują operację. Jeśli zapis któregoś pola się nie uda, cofają się wszystkie. Zawartość skrzyni Endu, doświadczenie, ekwipunek z modów i postępy są osobno. Kopie automatyczne pomijają ekwipunki zajęte i niezmienione. Śmierć nigdy nie uruchamia automatycznego odzyskiwania.

<!-- other-horizonmods b84b20af -->
## Inne HorizonMods

Otwórz **Integracje**, żeby zobaczyć ID zainstalowanych modów. Żeby mody przekazywały Essentials informacje o tym, co się dzieje z graczem, zbuduj i zainstaluj ich pasujące wersje. Essentials działa też samodzielnie.

| Mod | Współpraca |
| --- | --- |
| [Breakfall](../breakfall) | Host decyduje, kto może ścinać drzewa, zbierać plony i wydobywać żyły rud. |
| [Lifeline](../lifeline) | Podróże i działania na ekwipunku czekają na koniec ratunku. Ciało z rzeczami blokuje przywrócenie ekwipunku właściciela, nawet po wyładowaniu chunka lub restarcie. Ciała ze starszych zapisów trafiają do indeksu, gdy po aktualizacji wczytają się pierwszy raz. Przed przywróceniem sprawdź starsze groby i rzeczy zabrane przez innych graczy. |
| [Trailbound](../trailbound) | Gdy kryształ się ładuje, podróże Essentials i operacje na ekwipunku są zablokowane. TPA nie zmienia zgód ani kosztów Kryształu Spotkania. Standardowe pola zachowują komponenty plecaków. |
| [Wardrobe](../wardrobe) | Podgląd pokazuje ID założonych przedmiotów. Essentials zostawia ubrania i założony plecak z modu Trailbound na ich własnych polach i nie odtwarza dodatkowej sztuki przedmiotu, którego rodzaj masz na sobie. |
| [Snowbound](../snowbound) | Zsiądź przed podróżą lub odzyskiwaniem ekwipunku. Dopóki kierujesz, sanki i zaprzęg zostają razem. [Częstości mobów](#mob-spawning) obejmują husky i renifery. |
| [Deepwild](../deepwild) | [Częstości mobów](#mob-spawning) obejmują jego stworzenia spotykane w świecie. |
| [He Knocks Twice](../heknockstwice) | Prywatne krainy, z których się ucieka, nie mogą być domami, warpami ani celami podróży Essentials. Przed podróżą lub przywróceniem ekwipunku dokończ spotkanie. |

Dane świata leżą w `<world>/essentials/`. Rób kopię tego folderu razem z resztą świata. `settings.json` zawiera obecne zasady i poprzednie wersje. `players/` i `inventory/` używają UUID graczy. `activity.json` przechowuje do 200 wpisów o aktywności. Zanim zmienisz te pliki ręcznie, zatrzymaj serwer.
