<!-- intro 03b67831 -->
Weatherfront dodaje do Overworldu lokalną pogodę, zalegający śnieg
i wychłodzenie. Zainstaluj tę samą wersję **u hosta i każdego gracza**.
W grze jednoosobowej wystarczy jedna instalacja. Żeby wejść na serwer bez
Weatherfront, wyłącz mod w launcherze. [Skyreach](../skyreach) jest opcjonalny.

![Weatherfront ze wskaźnikiem ciepła obok paska podręcznego podczas opadów śniegu](../../docs/weatherfront.webp)

<!-- staying-warm 2b92b926 -->
## Jak nie zmarznąć

Wskaźnik obok paska podręcznego pokazuje ciepło. Strzałki zwrócone w prawo
oznaczają, że się rozgrzewasz, a w lewo, że się wychładzasz. Od jednej do trzech
niebieskich kropli pokazuje stopień przemoczenia. Wskaźnik robi się czerwony,
gdy zostaje ci ćwierć ciepła. Bez ubrania brodzenie przemoczy cię w około
15 sekund, a nurkowanie w cztery. Sam śnieg może podnieść przemoczenie do 50%.
W zimnym biomie przemoczony gracz traci ciepło nawet dwa razy szybciej niż
suchy.

Z modem [Wardrobe](../wardrobe) założone ubranie zmniejsza utratę ciepła nawet
o 65% i zatrzymuje do 60% deszczu i śniegu, a dopiero potem liczy się schnięcie.
W płytkiej wodzie przemakanie spowalniają tylko buty. Nurkowanie nadal przemoczy
cię w cztery sekundy. Ubrania nigdy nie przywracają straconego ciepła ani cię
nie suszą. Opis stroju sumuje jego warstwy i uwzględnia oba limity. Strój
rybaka zatrzymuje 60% opadów i zmniejsza utratę ciepła o 36%. Z kapeluszem
sztormowym robi się z tego łącznie 40%. Kalosze pokładowe spowalniają
przemakanie podczas brodzenia o 20%. Pas ze spławikiem to tylko ozdoba. Bez
Wardrobe Weatherfront działa samodzielnie.

Schowaj się pod dachem, żeby uciec od wiatru i przestać moknąć. Pod samym
dachem nadal może być zimno. Podejdź do rozpalonego ogniska albo pieca, żeby
wyschnąć i się rozgrzać. Z modem [Deepwild](../deepwild#hot-springs) grzeje cię
też Żarokielich, a po gorącej kąpieli efekt Rozgrzanie.

Przy zerowym cieple możesz tracić jedno serce co cztery sekundy. Zwykły chłód
zatrzymuje się na trzech sercach. **Zamieć może cię zabić pod gołym niebem.**
Tych obrażeń nie ma na pokojowym poziomie trudności, w trybie kreatywnym
i w trybie widza. Zagrożenia z podstawowej gry, takie jak sypki śnieg, działają
jak zwykle. Poza Overworldem wychłodzenie się zatrzymuje. Po ponownym wejściu do
gry zostaje takie samo, a po śmierci się zeruje.

<!-- settings ceec7b24 -->
## Ustawienia

Otwórz **Opcje → Mody → Weatherfront → Konfiguracja** albo, po pierwszym
uruchomieniu, zamknij grę i zmień plik `config/weatherfront/client.toml`.

```toml
weather = true
snow_cover = true
warmth = true
gauge = 0
physical_snow = true
cold_damage = true
```

- **Lokalne efekty pogody** dodają poranną mgłę, śnieżne szkwały i kurz
  w suchych biomach. O tym, kiedy pada deszcz albo śnieg, decyduje gra. Każdy
  klient symuluje ruchomą siatkę 64 × 64, wysoką na dziesięć komórek. Każda
  komórka ma 64 bloki w każdej osi. Skyreach bierze z tej mapy chmury i opady.
  Przy włączonych eksperymentalnych chmurach i opcji **Formacja chmur** (Cloud
  formation) ustawionej na **Auto** wyższym chmurom sprzyja woda chmurowa
  rozciągnięta w pionie i wznoszące się powietrze. Płytkie warstwy sprzyjają
  ławicom i wałom. Stała formacja w Skyreach nie wpływa na zaleganie śniegu ani
  na wychłodzenie. Po wejściu do świata albo teleportacji poza siatkę pierwsze
  14 aktualizacji shadera obejmuje pięć rzędów wokół gracza. Cała mapa nadal
  wymaga 179 aktualizacji.
- **Dynamiczna pokrywa śnieżna** dokłada widoczny śnieg na schodach, dolnych
  płytach, płotach, murkach, furtkach i roślinach. Wymaga lokalnych efektów
  pogody. Gdy fizyczny śnieg jest wyłączony, rysuje go też na ziemi.
- **Wskaźnik ciepła i przemoczenia** działa niezależnie od efektów pogody.
  Ukrycie go nie wyłącza zasad przetrwania ustawionych przez hosta.
- **Wygląd wskaźnika** to pojedynczy pasek (0), termometr ze strzałkami w górę
  albo w dół (1) lub dwa paski (2). W tym ostatnim dolny, niebieski pasek
  pokazuje przemoczenie.
- **Host: fizyczny śnieg** układa na odsłoniętym terenie zwykłe warstwy śniegu
  z gry. Możesz je odkopać. Po wyłączeniu śnieg zaczyna stopniowo topnieć.
- **Host: obrażenia od zimna** włącza szron na ekranie i obrażenia od
  zamarzania.

Dwie ostatnie opcje dotyczą światów, które hostujesz, także w LAN. Serwer
dedykowany odczytuje `config/weatherfront/server.toml` przy uruchamianiu
Overworldu. Jeśli pliku nie ma, tworzy go. Gdy którejś wartości brakuje albo
jest błędna, obie zasady pozostają wyłączone, dopóki nie poprawisz pliku i nie
uruchomisz serwera ponownie.

```toml
physical_snow = true
cold_damage = true
```

<!-- where-snow-settles 33ff800a -->
## Gdzie osiada śnieg

Host sprawdza obszar pięć na pięć chunków wokół każdego aktywnego gracza. Na to
samo miejsce kolej przychodzi mniej więcej co 20 sekund. Śnieg przestrzega
`minecraft:max_snow_accumulation_height`, ale najwyżej do trzech warstw. Zwykła
wartość, czyli jeden, daje jedną warstwę. Na blokach trawy i grzybni leży
najwyżej jedna warstwa, a w wejściach najwyżej dwie. Szkło i lód zostają
czyste.

Pod dachem nowy śnieg nie przybywa. Jasne światło bloków albo pogodne niebo
zdejmuje za każdym razem jedną warstwę. Mod zapamiętuje własne zaspy w zapisie
świata. Nie rusza śniegu, który już leżał, ani zasp, do których coś dołożysz.
Śnieg poza aktywnym obszarem czeka na powrót gracza. Zwykłe opady śniegu,
topnienie i aktualizacje bloków nadal działają.
