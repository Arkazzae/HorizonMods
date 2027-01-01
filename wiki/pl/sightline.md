<!-- intro 3b0a2cca -->
Etykieta z nazwą bloku lub moba pod celownikiem. Sightline potrzebuje tylko
gracz, który chce ją widzieć.

![Pszczoła nad wiśniowym gajem z nazwą, zdrowiem i ID](../../docs/sightline.webp)

<!-- customize-the-label c1e4ba95 -->
## Dopasuj etykietę

Otwórz **Opcje → Mody → Sightline → Konfiguracja**. Wybierz ramkę, zanikający
pasek, podpis z obrysem albo wyłącz etykietę. Zmień kolor nazwy i krycie tła.
Podpis nie ma tła.

| Położenie | 0% | 50% | 100% |
| --- | --- | --- | --- |
| W poziomie | Po lewej | Na środku | Po prawej |
| W pionie | U góry | Na środku | Na dole |

Etykieta zostawia miejsce na celownik, paski bossów i pasek podręczny. Ustaw
100% w poziomie i 50% w pionie, a znajdzie się po prawej. Domyślnie jest 50%
i 0%.

![Ustawienia Sightline po polsku](../../docs/sightline-settings.webp)

<!-- choose-what-you-see 7c9ae634 -->
## Wybierz, co widzisz

**Bloki** i **Stworzenia** ustawiasz osobno.

| Tryb | Co się dzieje |
| --- | --- |
| Pokaż | Nazwa pojawia się po krótkim spojrzeniu. |
| Odkrywaj | Patrz na ten sam rodzaj przez 1–10 sekund, żeby poznać nazwę. Domyślnie 2 sekundy. |
| Zasłoń | Nazwa zostaje ukryta, nawet jeśli już ją znasz. |
| Ukryj | Dla tej kategorii znika cała etykieta. |

Dla nieznanych nazw wybierz `???` albo czarny pasek. Dla znanych możesz włączyć
zdrowie stworzeń, poziom światła przy bloku albo ID z rejestru gry. Światło
obejmuje też światło dzienne i przestrzeń przed blokiem. Filtr ciemności ukrywa
etykiety przy świetle poniżej poziomu 3 i zeruje licznik odkrywania. Gracze,
stojaki na zbroję i niewidzialne moby są pomijane.

Odkrycia zapisują się osobno dla gracza i folderu zapisu albo adresu serwera.
Pliki leżą w `horizon-mod-data/sightline/known/`. Jeśli świat lub serwer nie ma
stałego identyfikatora, odkrycia znikają, gdy z niego wyjdziesz.

<!-- optional-exceptions 3fbd5567 -->
## Własne wyjątki

Otwórz świat choć raz, potem zmień plik `config/sightline/rules.txt` i wejdź
do świata ponownie. Wpisuj po jednym dokładnym ID z rejestru w wierszu. Wygrywa ostatnia
pasująca reguła. Ukrycie całej kategorii w menu jest ważniejsze niż wszystkie
wyjątki.

```text
block minecraft:stone hide
block minecraft:diamond_ore learn
entity minecraft:creeper ???
entity minecraft:cow show
```
