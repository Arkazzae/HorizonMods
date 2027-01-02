<!-- intro cbf9faae -->
Jedno uderzenie może powalić drzewo, rozbić żyłę rudy albo zebrać kawałek dojrzałego pola. **Kucnij, żeby zniszczyć tylko jeden blok.**

<!-- install 40ecea43 -->
## Instalacja

Gracze, którzy dołączają, widzą spadające bloki i korzystają z menu bez instalowania czegokolwiek.

**Aktualizacja Essentials.** TreeCapitator i CropCapitator są teraz tutaj. Zainstaluj najnowsze wersje **obu** modów, żeby zachować te narzędzia i dotychczasowe uprawnienia. Starsze Essentials nadal samo ścina drzewa i zbiera plony i nie przekaże uprawnień do Breakfall.

<!-- choose-your-tools f6044946 -->
## Wybierz narzędzia

Wpisz `/breakfall` i kliknij narzędzie, żeby je włączyć lub wyłączyć. Na początku działają wszystkie trzy. Menu zapisuje twój wybór, razem z językiem, przy twojej postaci w tym świecie. Wybierz **Polski** albo wpisz `/breakfall lang pl`. Do angielskiego wrócisz komendą `/breakfall lang en`.

| Narzędzie | Co zniszczyć | Komenda | Uprawnienie w Essentials |
| --- | --- | --- | --- |
| Kilof | Jeden blok złoża kilofem, który daje z niego łup | `/breakfall veins on` | `veinminer` |
| Siekiera | Pionowy blok w pniu drzewa | `/breakfall trees on` | `treecapitator` |
| Motyka | Dojrzałą roślinę uprawną | `/breakfall crops on` | `cropcapitator` |

Żeby wyłączyć narzędzie, zamiast `on` wpisz `off`. W trybie kreatywnym i w trybie widza nie działa żadne z nich. Każdy dodatkowy blok przechodzi przez zwykłe zasady gry: sprawdzanie, czy możesz go zniszczyć, łup, zaklęcia, doświadczenie i zużycie narzędzia. Blok, którego nie wolno zniszczyć, albo zepsute narzędzie przerywa pracę. To, co już zebrane, zostaje twoje.

<!-- veinminer e9514640 -->
### VeinMiner

Od pierwszego uderzenia rozchodzą się pęknięcia. Ciężkie bryły odrywają się od odsłoniętych ścian żyły. Koziołkują wzdłuż ścian i pękają przy lądowaniu, wyrzucając drobniejsze odłamki i kłąb pyłu. Następna fala rusza od bloków, które udało się wydobyć. Kucnij albo zmień miejsce na pasku podręcznym, żeby ją zatrzymać.

- Bloki łączą się ścianami, krawędziami i rogami. Kamienna i łupkowa odmiana tego samego złoża też się łączą. Dotyczy to węgla, miedzi, żelaza, złota, redstone'u, lazurytu, diamentów i szmaragdów. Netherowy kwarc, netherowe złoto i pradawne zgliszcza tworzą osobne żyły.
- Żyła obejmuje najwyżej 64 bloki, licząc pierwszy, w odległości do ośmiu bloków w każdej osi. W jednym ticku pęka najwyżej pięć dodatkowych bloków. Zwykły kamień, bloki do przechowywania i bloki surowych metali zostają na miejscu.

<!-- treecapitator 82a43543 -->
### TreeCapitator

Zetnij najniższy blok pnia, żeby powalić całe drzewo. Zetnij wyżej, a zostanie pniak. Jeśli na przykład zetniesz trzeci blok od dołu, dwa dolne zostaną na miejscu, także we wszystkich czterech kolumnach pnia 2×2. Siekiera zużywa się tylko na ściętym bloku i na połączonym z nim drewnie na tej samej wysokości lub wyżej.

Stań po przeciwnej stronie niż ta, na którą ma upaść drzewo. Przechyla się ono od ciebie, w najbliższą z czterech stron świata. Pień i gałęzie obracają się razem wokół miejsca cięcia. To, jak szybko nabierają pędu, zależy od rozkładu ich masy. Pień przebija się przez naturalne liście, a od twardego terenu się odbija. Liście sypią się przy zderzeniu, a reszta korony rozpada się, zanim zniknie pień.

**Trzymaj się z dala od pnia.** Spadające pnie mogą przygnieść moby i graczy, drwala też. Im szybsze uderzenie, tym więcej obrażeń, do siedmiu serc przed uwzględnieniem ochrony. Trafiony dostaje na 0,7 sekundy Spowolnienie VII i nie ucieknie. Jedno drzewo trafia każdy cel tylko raz. Liście nie ranią. Przy trafieniach w innych graczy obowiązują zasady PvP i drużyn.

Breakfall sprawdza ziemię, pasujące naturalne liście i połączony pień, także pnie 2×2 i pniaki pod cięciem. Szuka najwyżej 192 bloków drewna, do 40 bloków w górę i sześciu w bok. Od drewna sięga do 768 naturalnych liści w zasięgu sześciu kolejnych połączeń. Tam, gdzie stykają się dwie korony, liście bliższe ocalałemu pniowi tego samego gatunku zostają przy nim. Przy remisie też nie spadają. Liście postawione przez graczy zostają na miejscu. Przy budowlach, których pnie łączą się z drzewem, skradaj się.

Łup pojawia się tam, gdzie stały bloki. Poruszające się drzewo i odłamki rudy to tylko chwilowy efekt. Zderzają się z terenem, nie niszczą budowli i nie dają dodatkowego łupu. Odłamki rudy nikogo nie ranią. W jednym wymiarze może być naraz do 512 bloków drzew i 64 odłamków rudy, w tym do 16 całych brył.

<!-- cropcapitator fb0acb2a -->
### CropCapitator

Motyka zbiera dojrzałą pszenicę, marchewki, ziemniaki, buraki i netherowe brodawki w kwadracie 5×5 wokół pierwszej rośliny, na tej samej wysokości. Zbiera też ananasy, słoneczniki, kukurydzę, kapustę i ryż z modu [Food & Festivities](../foodandfestivities). Pomidorów i truskawek nie rusza, bo po zerwaniu owocują dalej. Przy wysokich roślinach możesz uderzyć w dowolną połowę. Młodsze rośliny zostają na miejscu. Zasadzić nowe musisz ręcznie.

<!-- host-controls 82763a33 -->
## Ustawienia hosta

Breakfall działa samodzielnie. Z modem [Essentials](../essentials) otwórz **Uprawnienia** w `/essentials admin`, żeby ustawić powyższe uprawnienia dla roli lub gracza. Możesz na przykład wpisać `/essentials access role player veinminer deny` i potwierdzić przyciskiem **Zastosuj**. Menu gracza pokaże, że host zablokował narzędzie. Wpisz `reset`, żeby znów dziedziczyć ustawienie.

Dodatkowe zbieranie jest wstrzymane podczas ratowania w Lifeline, ładowania kryształu w Trailbound, jazdy w Snowbound i prywatnych spotkań w He Knocks Twice.
