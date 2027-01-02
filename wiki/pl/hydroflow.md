<!-- intro a8736ce7 -->
W Overworldzie z Hydroflow rzeki płyną do morza, fale rosną razem z pogodą,
a woda pryska, pieni się i huczy. Zainstaluj tę samą wersję **na serwerze
i u każdego gracza**. Do gry jednoosobowej wystarczy jedna instalacja. Fale,
przybój i prądy rysuje [Skyreach](../skyreach). Bez niego nadal masz rzeki z ich
nurtem, rozbryzgi, pianę pod wodospadami i szum spadającej wody.

<!-- rivers 133e38d1 -->
## Rzeki

W nowych światach rzeki zaczynają się na wzgórzach, a kończą w morzu albo
w jednej ze zwykłych rzek z gry. Im więcej terenu do nich spływa, tym są szersze.
Żłobią w nim doliny i spadają wodospadami, a pod każdym jest głęboka niecka. Te same
doliny widać w oddali, zanim do nich dojdziesz. Wioski budują nad rzekami mosty.

Woda w nich naprawdę płynie. Niesie łodzie, przedmioty i pływających, na
bystrzach szybciej, a przy brzegach wolniej. Ze Skyreach widać, jak z prądem
wędrują długie zmarszczki i nitki piany i jak opływają kamień, który postawisz
w wodzie. Zatamuj rzekę, a wodospady poniżej wyschną.

Światy, które powstały bez Hydroflow, zachowują swój teren. Jeśli nowy świat ma
być bez rzek, wyłącz **Rzeki w nowych światach**, zanim go utworzysz.

<!-- the-sea c2e8a10b -->
## Morze

Fale idą za pogodą. W spokojny dzień ledwie kołyszą łodzią. Deszcz podnosi je
w mniej więcej minutę, a w burzy rosną na kilka bloków. Idą grupami: kilka
dużych, a potem chwila spokoju. Gdzie grzbiet się załamie, zostaje po nim biała
piana, która rwie się w sieć i znika. Po sztormie morze uspokaja się dłużej,
niż się rozkręcało.

Z [Weatherfrontem](../weatherfront) ulewa podnosi morze tylko wokół graczy,
na których pada. Cyklon wysyła falę przed sobą: morze rośnie, zanim zacznie
padać, i zostaje wzburzone w spokojnym oku, choć niebo nad nim jest czyste.

Łodzie unoszą się na tych falach, przechylają na zboczach i przechodzą przez
grzbiety. Pływający i wyrzucone przedmioty kołyszą się razem z nimi, a gdy fala
cię zaleje, kamera znika pod wodą. Na serwerze wszyscy widzą tę samą falę
w tej samej chwili.

W zatokach, przy pomostach, na płyciznach i pod lodem jest spokojniej. Blisko
lądu fale ustawiają się wzdłuż brzegu, zwalniają na płytkiej wodzie i łamią się.
Spokojne morze zostawia tu i tam płaty piany. W sztormie wzdłuż całej plaży
ciągnie się biały pas. Gdzie uderza o ląd, tryska wodą i huczy.

<!-- splashes 4041b1cd -->
## Rozbryzgi

Cokolwiek wpadnie do wody, wyrzuca z niej koronę kropel. Szybkie albo ciężkie
ciało robi wysoką, a chwilę później ze środka strzela cienki słup wody. Po
powierzchni rozchodzą się kręgi, które kołyszą się na falach albo odpływają
z nurtem rzeki. Pływający i łodzie zostawiają za sobą ślad.

Wodospady wzbijają na dole pianę i krople, a wysokie także chmurę mgiełki. Im
szerszy i wyższy wodospad, tym głośniej go słychać. Jeśli w eksperymentalnych
opcjach Skyreach włączysz **Zaokrąglone strumienie i wodospady** (Rounded streams
and waterfalls), pianę pod wodospadami rysuje shader, a Hydroflow dodaje tylko
krople.

<!-- settings 359cb66b -->
## Ustawienia

Otwórz **Opcje → Mody → Hydroflow → Konfiguracja** albo, po pierwszym
uruchomieniu, zamknij grę i zmień plik `config/hydroflow/client.toml`.

```toml
sea_waves = true
splashes = true
water_sounds = true
rivers = true
```

- **Fale na morzu** podnoszą morze. Wymagają Skyreach. Z inną paczką shaderów
  albo bez żadnej morze i łódź się nie kołyszą.
- **Rozbryzgi i piana** to korony kropel, kręgi, ślady na wodzie, bryzgi fal
  i wodospady.
- **Dźwięki wody** to wodospady i fale na brzegu.
- **Rzeki w nowych światach** mają znaczenie w chwili tworzenia świata.
