<!-- intro 7b779091 -->
Czat głosowy zależny od odległości i akustyka świata dla Horizon. Im dalej ktoś stoi, tym ciszej go słychać.
Ściany tłumią dźwięk, a pomieszczenia odbijają go i u mówiącego, i u słuchacza.
Pogłos głosów i pogłos gry ustawisz osobno w **H → Dźwięk**.

Każdy gracz, także host świata LAN, potrzebuje wersji dla klienta. Na osobnym serwerze zainstaluj wersję dla serwera dedykowanego. Żeby głos działał w każdym miejscu świata, zaktualizuj moda na hoście i u wszystkich słuchaczy jednocześnie. Pozycje od −2048 do 2047,9375 bloku na każdej osi nadal używają pierwotnego
formatu pakietów. Starsze wersje pomijają głosy z dalszych pozycji.

![Ustawienia dźwięku w Voxtrail z osobnym pogłosem głosów i gry](../../docs/voxtrail.webp)

Mikser zapisuje ustawienia w `config/voxtrail/client.toml`. Przy pierwszym uruchomieniu
wczytuje stary plik `horizon-mod-data/voxtrail/voice.txt`, razem z wyciszeniem, mikrofonem
i głośnością poszczególnych graczy. Plik TOML edytuj przy zamkniętej grze. Jeśli nie da się go
odczytać, Voxtrail startuje z wyciszonym mikrofonem i wyciszonymi graczami.
Mikser ostrzega o tym i nie rusza pliku. Zmiany działają wtedy tylko
do zamknięcia gry. Napraw plik i uruchom grę ponownie, żeby odzyskać zapisane ustawienia.

<!-- voice-port 5ff0bd20 -->
## Port czatu głosowego

Jeśli UDP nie działa, głos idzie przez połączenie gry. Mikser pod klawiszem **H** pokazuje
wtedy żółte ostrzeżenie. Możesz dalej rozmawiać, ale mowa może docierać z opóźnieniem.
Host znajdzie używany port w logu gry, gdy wyszuka
`voxtrail: voice chat listens on UDP port`.

Domyślne `voice_port = 0` oznacza ten sam port co gra. Serwer dedykowany bierze go
z `--port`, potem z `server-port` w `server.properties`, a na końcu używa **25565 UDP**. W światach
LAN Voxtrail próbuje portu, przez który dołączył gość, a jeśli jest zajęty, może wybrać
wolny port UDP. TCP i UDP są od siebie niezależne.

Żeby ustawić stały port, zmień `config/voxtrail/voice-server.toml` na hoście
i uruchom świat lub serwer ponownie. Na przykład dla **25566 UDP** wpisz

```toml
voice_port = 25566
```

Jeśli publiczny adres lub port głosu jest inny, wpisz w `voice_host` adres
zewnętrzny, na przykład `"voice.example.org:25566"`. Goście nie muszą nic zmieniać w konfiguracji.

<!-- controls d94b971c -->
## Sterowanie

Klawisze zmienisz w **Opcje → Mody → Voxtrail → Konfiguracja**. Naciśnij **H** w świecie, żeby otworzyć mikser.

| Klawisz | Działanie |
| --- | --- |
| H | Mikser, wybór urządzenia, test mikrofonu i głośność poszczególnych graczy |
| V | Przytrzymaj, żeby mówić |
| ` (na lewo od 1) | Przytrzymaj, żeby szeptać |
| M | Wycisza mikrofon i włącza go z powrotem |
| N | Wycisza wszystkich razem z twoim mikrofonem i przywraca dźwięk |

Przy domyślnym zasięgu szept słychać z 8 bloków, zwykłą mowę z 40, a krzyk z 72.
Zasięg może zmienić host. Głos nie przechodzi do innych wymiarów.

Domyślnie mówisz, trzymając klawisz. Gdy dołączy ktoś, kto też ma czat głosowy, Voxtrail otwiera
mikrofon, żeby mierzyć poziom i przetwarzać mowę. Wyciszenie go zamyka.
Gdy grasz w pojedynkę, mikrofon otwiera tylko panel mikrofonu albo lokalny test.
Test **Słuchaj** odtwarza twój głos tylko u ciebie. Jeśli chcesz mówić bez trzymania
klawisza, wybierz w panelu Mikrofon opcję „Samym głosem”.

Akustyka świata działa też w grze jednoosobowej. Muzyka, dźwięki interfejsu i odgłosy tła
brzmią tak jak zawsze. Na szybkie porównanie wykop blok na otwartej przestrzeni,
potem zrób to samo w kamiennym tunelu i ustaw **Pogłos gry**.

<!-- optional-he-knocks-twice-integration c2bfcf5e -->
## Opcjonalne połączenie z He Knocks Twice

Opcja **Listonosz naśladuje mój głos** w ustawieniach Voxtrail jest domyślnie wyłączona.
Gdy masz oba mody, a w świecie jest jeszcze jeden gracz, włącz ją i powiedz coś na czacie głosowym.
W ciągu minuty użyj `/hkt mimic`, żeby sprawdzić efekt. To niższe, opóźnione echo słyszysz tylko ty.
Ostatnie 1,6 sekundy twojej wysłanej mowy zostaje w pamięci najwyżej przez minutę.
Echo nigdy nie korzysta z głosów innych graczy, nie otwiera mikrofonu, nie zapisuje nagrań i nie wysyła dodatkowych pakietów głosu.
Działa w Overworldzie i w twoim prywatnym wymiarze z He Knocks Twice.
W dolinie nasłuchuj od strony dalekich wysp. Każda wypowiedź odzywa się najwyżej raz.
Wyciszenie mikrofonu lub wszystkich, wejście do wymiaru innego niż te dwa i wyłączenie opcji kasują wypowiedź.
Testy mikrofonu się nie liczą.
