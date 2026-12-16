# WalkLevel 0.6.0: słownik tekstów interfejsu

Jedyne źródło kluczy i polskich tekstów interfejsu (Tauri 2 + Svelte 5). `npm run texts` robi z
niego pakiet `locales/pl/` i pakiet wbudowany; tłumaczenia są w `locales/<język>/`
(docs/i18n.pl.md). Powstało z pełnego przeglądu
tekstów wersji 0.5.2 w `bieznia/gui/`, `bieznia/konto/`, `bieznia/zgloszenia.py`,
`bieznia/aktualizacje.py`, `bieznia/kopia.py`, `bieznia/klawisze.py`, `bieznia/pad.py`,
`bieznia/ble/` i `bieznia/sterowniki/`, a także `packaging/installer.iss`.

Kolumny w tabelach:

- **Klucz**: identyfikator w stylu `ekran.element`, po angielsku w kebab-case (od 0.6.7; wcześniej
  po polsku). Każdy wiersz to jeden klucz. W kodzie Svelte tekst pobiera się po kluczu, np. `t('main.status.searching.title', { model })`.
- **Obecny tekst**: tekst z 0.5.2 (zmienne zapisane już nowymi nazwami). „(nowy)” oznacza tekst,
  którego dziś nie ma, a jest potrzebny (brakujący stan, brakująca podpowiedź).
- **Nowy tekst**: tekst do wstawienia w 0.6.0.
- **Uwaga**: dlaczego zmiana, gdzie tekst się pokazuje, uwagi dla programisty.

---

## 0. Zasady i konwencje

### 0.1. Zasady pisania

1. **Co się dzieje i co zrobić.** Każdy komunikat o problemie ma dwie części: stan („Bluetooth jest
   wyłączony.”) i działanie („Włącz go w Start > Ustawienia > Bluetooth i urządzenia.”).
2. **Bez rodzaju gramatycznego.** Nie piszemy „zalogowałeś/aś”, „gotowy”, „Twoim znajomym”.
   Używamy trybu rozkazującego („Kliknij”), czasu teraźniejszego i przyszłego („Masz”,
   „zalogujesz się”), form bezosobowych („Wysłano”, „Zapisano”). Aplikacja też nie ma rodzaju:
   zamiast „Nie znalazłem” piszemy „Nie ma pliku gry w tym folderze.”, zamiast „Wysłaliśmy”
   piszemy „Wysłano”.
3. **Krótko.** Jedno zdanie, gdy wystarczy. Podpowiedź pod przełącznikiem: najwyżej dwa zdania.
4. **Bez wykrzykników i emoji.** Także w podziękowaniach.
5. **Miejsca pełną ścieżką.** Zawsze nazwy dokładnie jak na ekranie, rozdzielone „ > ”, np.
   „Ustawienia > Gry i sterowanie > Sterowanie”. Nazwy kategorii i kart są w sekcji 9 i trzeba ich
   pilnować: zmiana nazwy na ekranie = zmiana we wszystkich ścieżkach (wyszukać klucz `path.`).
6. **Bez żargonu.** Nie używamy słów: fokus, token, firmware, dBm, JSON, ZIP, SHA, popup, log w
   tekstach dla gracza (wyjątki: ekran Dziennik i raport diagnostyczny, które czyta autor).
   Zamienniki są w słowniczku 0.3.
7. **Nazwa aplikacji: WalkLevel.** Bez „Bieżnia” jako nazwy aplikacji i bez „Bieżnia Gamingowa”.
   Słowo „bieżnia” oznacza tylko urządzenie.
8. **Hasło bez zmian:** „Chodzisz w realu, idziesz w grze” (klucz `app.tagline`).
9. **Zwracanie się do gracza:** „Ty”, „Twój”, „Ciebie” wielką literą w całym interfejsie (tak jak
   w 0.5.2). Teksty z `definicje.json` (osiągnięcia) mają dziś małą literę, patrz sekcja 28.

### 0.2. Typografia i liczby

| Zasada | Przykład | Uwaga |
|---|---|---|
| Myślnik „ - ” między zdaniami zastępujemy kropką, dwukropkiem albo przecinkiem | „Opis jest za krótki. Dopisz jeszcze 5 znaków.” | W 0.5.2 prawie każdy komunikat łączył dwie myśli „ - ”, co czyta się jak skrót myślowy. |
| Zakresy: półpauza bez spacji | „1,0–6,0 km/h”, „3–24 znaki” | |
| Ułamki z przecinkiem | „2,5 km/h”, „12,34 km” | Formatowanie w jednej funkcji `liczba(x, miejsca)`. |
| Tysiące z twardą spacją | „12 000 kroków” | `Intl.NumberFormat('pl-PL')`, ale z wymuszoną spacją także dla liczb 4-cyfrowych (pl-PL domyślnie jej nie wstawia). |
| Trwające czynności kończy wielokropek „…” | „Łączę z bieżnią…” | Jeden znak `…`, nie trzy kropki. |
| Przyciski otwierające dalszy wybór kończy „…” | „Eksportuj…” | Tylko gdy po kliknięciu trzeba jeszcze coś wybrać. |
| Cudzysłów polski | „Tylko ja” | |
| Separator w jednej linii: „ · ” | „Pad · 4 stopnie · do 6,0 km/h” | Tylko w podpisach i podsumowaniach, nie w zdaniach. |
| Nazwy klawiszy jak na klawiaturze | „Ctrl+Shift+F8”, „Spacja”, „Strzałka w prawo” | Nazwy w sekcji 24. |

### 0.3. Słowniczek (jedno słowo na jedną rzecz)

| Pojęcie | Używamy | Nie używamy | Uwaga |
|---|---|---|---|
| Ruchoma część bieżni | taśma | pas | |
| Włączenie sterowania postacią/taśmą | sterowanie (włączone/wyłączone) | | |
| Skrót włączający sterowanie | klawisz włączania | skrót start/stop, toggle | Rola przycisku przypisywania: „Klawisz włączania”. |
| Próg wychylenia gałki w trybie Pad | stopień (Stopień 1, Stopień 2…) | skok | „Skok” w grach to skok postaci, a aplikacja ostrzega przed przyciskiem „skoku”. Myli się. |
| Stałe tempa w trybie Trening | poziom (Poziom 1–4) | | Kolizja z poziomem XP jest akceptowalna, bo zawsze stoi przy słowie „Trening”. |
| Poziom za kilometry | poziom, ranga, XP | level | |
| Okienko osiągnięcia w rogu ekranu | powiadomienie | popup | |
| Zapis jednego chodzenia | sesja | trening (w znaczeniu sesji) | |
| Ustawienia dla jednej gry | profil gry | profil (bez dopowiedzenia w tekstach ogólnych) | Profil modelu bieżni to „profil bieżni”. |
| Osoba korzystająca z aplikacji na tym komputerze | osoba | użytkownik, gracz (w tekstach UI) | |
| Konto na serwerze | konto online | | |
| Tryb, w którym gra nie dostaje klawiszy | tryb próbny | podgląd, dry | Patrz `settings.walking.keys-in-game`. |
| Wersja oprogramowania bieżni | wersja oprogramowania bieżni | firmware | |
| Siła sygnału Bluetooth | sygnał: silny / średni / słaby | dBm | Progi: ≥ -60 silny, -61…-75 średni, < -75 słaby. Wartość w dBm tylko w raporcie. |
| Pliki dziennika | dziennik (dla gracza), logi (w zgłoszeniu, gdzie gracz wie, co wysyła) | | |
| Plik kopii danych | plik kopii WalkLevel | archiwum ZIP, JSON | |

### 0.4. Zmienne i odmiana

- Zmienne w nawiasach klamrowych: `{kroki}`, `{km}`, `{kmh}`, `{model}` itd. Lista nazw w 0.5.
- Teksty są w formacie ICU MessageFormat (od 0.6.4, docs/i18n.pl.md). Odmiana po liczbie:
  `{kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}}`. Kategorie i ich
  reguły są z CLDR (`Intl.PluralRules`, w Rust ICU4X): `one` - 1; `few` - końcówka 2–4 (bez
  12–14); `many` - reszta liczb całkowitych; `other` - ułamki („2,5”). Polski tekst musi mieć
  wszystkie cztery. Wybór bez liczby: `{x, select, a {...} other {...}}`. Apostrof `'` przed `{`,
  `}` albo (w odmianie) `#` zaczyna dosłowny tekst; samodzielny apostrof jest zwykłym znakiem.
- Uwaga zawierająca „bez tłumaczenia” oznacza tekst taki sam we wszystkich językach (nazwy
  własne); inne języki nie muszą go tłumaczyć.
- Liczby wstawiane do tekstu są już sformatowane (patrz 0.2). `{kmh}` zawsze z jednym miejscem po
  przecinku, `{km}` z dwoma na ekranie głównym i w sesji, z jednym w podsumowaniach.
- `\n` w nowym tekście oznacza złamanie wiersza (np. w dymku).

### 0.5. Nazwy zmiennych

| Zmienna | Znaczenie |
|---|---|
| `{kroki}` | liczba kroków |
| `{km}` | dystans w km |
| `{kmh}`, `{min_kmh}`, `{max_kmh}` | prędkość, zakres prędkości |
| `{czas}` | czas ruchu sformatowany („1 h 05 min”, „12 min”) |
| `{model}` | nazwa modelu bieżni („KingSmith X21”) |
| `{nazwa_bt}` | nazwa Bluetooth urządzenia („KS-NACH-MXG”) |
| `{sygnal}` | „silny”, „średni” albo „słaby” |
| `{osoba}` | nazwa osoby na tym komputerze |
| `{profil}` | nazwa profilu gry |
| `{tryb}` | nazwa trybu: Chodzenie, Klawisze, Pad, Trening |
| `{pseudonim}`, `{email}` | dane konta online |
| `{wersja}`, `{nowa_wersja}` | numer wersji aplikacji |
| `{klawisz_wlaczania}` | np. „F8” |
| `{klawisz_chodu}`, `{klawisz_biegu}` | np. „W”, „Shift” |
| `{klawisz_szybciej}`, `{klawisz_wolniej}` | klawisze symulatora i treningu (np. „F7”, „F6”) |
| `{przycisk_pada}` | np. „Panel dotykowy” |
| `{pad}` | nazwa pada („DualSense (Bluetooth)”) |
| `{procent}` | liczba procent bez znaku % |
| `{stopien}`, `{poziom}` | numer stopnia pada, numer poziomu treningu albo poziomu XP |
| `{xp}`, `{xp_max}` | punkty doświadczenia |
| `{ranga}`, `{opis_rangi}` | nazwa i opis rangi |
| `{liczba}`, `{razem}` | liczby ogólne |
| `{data}`, `{godzina}`, `{dzien}` | „26.11.2026”, „18:40”, „Dziś”/„Wczoraj”/„24.11” |
| `{sekundy}`, `{minuty}`, `{dni}` | liczby czasu |
| `{kod}`, `{numer}` | kod zaproszenia, numer zgłoszenia |
| `{plik}`, `{folder}` | nazwa pliku, ścieżka folderu |
| `{szczegoly}` | techniczny dopisek z błędu (zawsze na końcu, w nawiasie) |

---

## 1. Aplikacja i okno

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `app.name` | WalkLevel | WalkLevel | Nazwa własna, bez tłumaczenia. |
| `app.tagline` | (tylko w mailach: Chodzisz w realu, idziesz w grze) | Chodzisz w realu, idziesz w grze | Bez zmian (hasło marki). Do okna „O aplikacji” i ekranu pierwszego uruchomienia. |
| `app.version` | wersja {wersja} | wersja {wersja} | Pod nazwą na pasku. |
| `app.person-and-version` | {osoba} · wersja {wersja} | {osoba} · wersja {wersja} | Gdy na komputerze jest więcej niż jedna osoba. |
| `app.about-app` | WalkLevel {wersja} · © 2026 {autor} | WalkLevel {wersja} · © 2026 {autor} | |
| `app.link.website` | Strona autora | Strona autora | |
| `app.link.privacy` | Prywatność | Polityka prywatności | Pełna nazwa dokumentu, jak przy rejestracji. |
| `app.link.code` | Kod | Kod źródłowy | „Kod” myli się z kodem zaproszenia. |
| `app.back` | Wróć | Wróć | Przycisk w nagłówku podstron. |
| `app.save.auto` | Zmiany zapisują się automatycznie | Zmiany zapisują się same | |
| `app.save.saved` | Zapisano | Zapisano | Krótki znacznik po zmianie. |
| `app.save.aria` | Stan zapisu | Stan zapisu | Nazwa dla czytnika ekranu. |
| `app.closing.belt` | (nowy) | Zatrzymuję taśmę i zamykam WalkLevel… | Dziś tylko w logu („Zamykanie: zatrzymano taśmę”). Pokazać, gdy zamknięcie czeka na stop taśmy. |

## 2. Ekran główny: pasek górny

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.bar.person` | Zmień osobę | Zmień osobę | Podpowiedź i nazwa dostępności awatara. |
| `main.bar.update` | Aktualizuj | Aktualizuj | |
| `main.bar.update-to` | Aktualizuj do wersji {nowa_wersja} | Zainstaluj wersję {nowa_wersja} | Podpowiedź, gdy jest nowa wersja. |
| `main.bar.update-unavailable` | Aktualizacje działają w wersji zainstalowanej | Aktualizacje działają tylko w wersji zainstalowanej instalatorem. | Wersja deweloperska. |
| `main.bar.report` | Zgłoś problem | Zgłoś problem | |
| `main.bar.online` | Znajomi i ranking | Znajomi i ranking | Widoczne tylko z kontem online. |
| `main.bar.history` | Historia kroków | Historia kroków | |
| `main.bar.settings` | Ustawienia | Ustawienia | |
| `main.people.today` | dziś {kroki} kroków | dziś {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} | Lista osób pod awatarem. Dziś brak odmiany („dziś 1 kroków”). |
| `main.people.add` | Dodaj osobę | Dodaj osobę | |
| `main.people.manage` | Zarządzaj osobami | Zarządzaj osobami | Otwiera Ustawienia > Konto i osoby. |

## 3. Ekran główny: karta połączenia z bieżnią

Karta ma tytuł, podtytuł i przycisk. W 0.5.2 podtytuł w stanie „łączenie” brzmiał „Bieżnia włączona,
telefon rozłączony”, co wyglądało jak stan, a było warunkiem. Po połączeniu podtytuł pokazywał
techniczny opis sterownika (np. „KS-NACH-MXG (KingSmith, usługa fed7, tablica 2)”).

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.status.none.title` | Bieżnia nie połączona | Bieżnia nie jest połączona | Brak zapamiętanej bieżni. |
| `main.status.none.subtitle` | Włącz bieżnię i kliknij Szukaj bieżni | Włącz bieżnię i kliknij Szukaj bieżni. | |
| `main.status.none.action` | Szukaj bieżni | Szukaj bieżni | |
| `main.status.disconnected.title` | (nowy; dziś „Bieżnia nie połączona”) | Rozłączono z {model} | Bieżnia zapamiętana, ale połączenie zakończone przyciskiem Rozłącz. |
| `main.status.disconnected.subtitle` | (nowy) | Kliknij Połącz, żeby połączyć ponownie. | |
| `main.status.disconnected.action` | (nowy; dziś „Szukaj bieżni”) | Połącz | Łączy z zapamiętaną bieżnią bez skanowania. |
| `main.status.scanning.title` | Szukam urządzeń Bluetooth… | Szukam bieżni w pobliżu… | |
| `main.status.scanning.subtitle` | Bieżnia włączona, telefon rozłączony | Bieżnia musi być włączona, a jej aplikacja w telefonie zamknięta. | |
| `main.status.scanning.action` | Szukaj bieżni | Anuluj | W 0.5.2 przycisk „Szukaj bieżni” w trakcie szukania. |
| `main.status.searching.title` | Szukam {nazwa_bt}… | Szukam bieżni {model}… | Zapamiętana bieżnia, przed połączeniem. Nazwa modelu zamiast nazwy Bluetooth. |
| `main.status.searching.subtitle` | Bieżnia włączona, telefon rozłączony | Bieżnia musi być włączona, a jej aplikacja w telefonie zamknięta. | |
| `main.status.searching.action` | Anuluj | Anuluj | |
| `main.status.connecting.title` | Łączę z {nazwa_bt}… | Łączę z {model}… | |
| `main.status.connecting.subtitle` | Bieżnia włączona, telefon rozłączony | To trwa zwykle kilka sekund. | |
| `main.status.connecting.action` | Anuluj | Anuluj | |
| `main.status.connected.title` | Połączono: {model} | Połączono z {model} | |
| `main.status.connected.subtitle` | {opis techniczny sterownika} | Taśma {min_kmh}–{max_kmh} km/h | Zamiast opisu sterownika. Opis techniczny tylko w Dzienniku. |
| `main.status.connected.action` | Rozłącz | Rozłącz | |
| `main.status.waiting.title` | Połączono: {model} | Połączono z {model} | Połączono, ale od kilku sekund brak danych. |
| `main.status.waiting.subtitle` | Czekam na dane z bieżni | Czekam na dane z bieżni. Jeśli to trwa, wyłącz i włącz bieżnię. | |
| `main.status.retrying.title` | Ponawiam połączenie | Łączę ponownie… | Podtytuł: jeden z tekstów `ble.reason.*`. |
| `main.status.retrying.action` | Rozłącz | Przerwij | Przerywa ponawianie, bieżnia zostaje zapamiętana. |
| `main.status.bt-off.title` | Bluetooth wyłączony | Bluetooth jest wyłączony | |
| `main.status.bt-off.subtitle` | Włącz Bluetooth w Windows | Włącz go w Start > Ustawienia > Bluetooth i urządzenia. | |
| `main.status.bt-off.action` | Spróbuj ponownie | Spróbuj ponownie | |
| `main.status.unsupported.title` | To urządzenie nie jest bieżnią | To urządzenie nie jest obsługiwaną bieżnią | |
| `main.status.unsupported.subtitle` | Wybierz inne albo zapisz raport | Wybierz inne urządzenie. Jeśli to bieżnia, zgłoś ją w Ustawienia > Pomoc i diagnostyka > Zgłoś problem. | |
| `main.status.unsupported.action` | Szukaj bieżni | Szukaj bieżni | |
| `main.status.simulator.title` | Symulator bieżni | Symulator bieżni jest włączony | |
| `main.status.simulator.subtitle` | {klawisz_wolniej} wolniej, {klawisz_szybciej} szybciej | {klawisz_szybciej} przyspiesza, {klawisz_wolniej} zwalnia. Sesje nie trafiają na konto online. | |
| `main.status.simulator.action` | Wyłącz symulator | Wyłącz symulator | |

## 4. Bluetooth: powody, lista urządzeń, start i stop taśmy

### 4.1. Powody problemów z połączeniem (podtytuł karty w stanie „Łączę ponownie…”)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `ble.reason.bt-off` | Bluetooth w Windows jest wyłączony albo niedostępny - włącz go | Bluetooth jest wyłączony albo niedostępny. Włącz go w Start > Ustawienia > Bluetooth i urządzenia. | |
| `ble.reason.not-seen` | Nie widzę bieżni - czy jest włączona i odłączona od telefonu? | Nie widać bieżni. Włącz ją i zamknij jej aplikację w telefonie. | Jeden tekst zamiast dwóch prawie takich samych (worker.py:121 i :375). |
| `ble.reason.timeout` | Bieżnia nie odpowiedziała na czas | Bieżnia nie odpowiada. Jeśli to się powtarza, wyłącz ją i włącz ponownie. | |
| `ble.reason.dropped` | Bieżnia się rozłączyła - łączę ponownie… | Bieżnia się rozłączyła. Łączę ponownie… | |
| `ble.reason.other` | Błąd Bluetooth: {szczegoly} | Problem z Bluetooth. Łączę ponownie… ({szczegoly}) | Techniczny opis w nawiasie na końcu. |
| `ble.reason.unsupported` | To urządzenie nie wygląda na bieżnię (brak usługi KingSmith ani FTMS). Zapisz raport diagnostyczny i wyślij go. | To urządzenie nie wygląda na bieżnię. Jeśli to bieżnia, zgłoś ją w Ustawienia > Pomoc i diagnostyka > Zgłoś problem. | Bez nazw usług. |
| `ble.disconnected` | Rozłączono | Rozłączono | |
| `ble.choose-from-list` | Wybierz bieżnię z listy | Wybierz bieżnię z listy. | Po skanowaniu bez zapamiętanej bieżni. |
| `ble.stop-not-sent` | Stop taśmy nie zdążył się wysłać | Przy zamykaniu aplikacji nie udało się wysłać bieżni polecenia zatrzymania. Jeśli taśma nadal jedzie, zatrzymaj ją pilotem albo wyjmij klucz bezpieczeństwa. | Okno systemowe przy zamykaniu aplikacji (0.6.7), gdy taśma mogła jechać, a stop nie wyszedł (błąd zapisu, brak odpowiedzi w 8 s albo ponowne łączenie). Okno aplikacji już się zamyka, więc nie komunikat w oknie. |
| `ble.stop-unconfirmed` | Bieżnia nie potwierdziła stopu - zatrzymaj ją pilotem albo kluczem | Bieżnia nie potwierdziła zatrzymania. Zatrzymaj taśmę pilotem albo wyjmij klucz bezpieczeństwa. | Pokazać jako komunikat, nie tylko w logu. |
| `ble.speed-refused` | Bieżnia nie przyjęła {kmh} km/h po {liczba} próbach | Bieżnia nie przyjmuje prędkości {kmh} km/h. Sprawdź, czy taśma jedzie, i spróbuj jeszcze raz. | Dziś tylko w logu. Pokazać jako komunikat. |

### 4.2. Ekran „Wybierz bieżnię” (lista urządzeń)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `treadmill.list.title` | Wybierz bieżnię | Wybierz bieżnię | |
| `treadmill.list.searching` | Szukam urządzeń Bluetooth (ok. 6 s)… | Szukam bieżni w pobliżu (ok. 6 s)… | |
| `treadmill.list.found` | Znalezione bieżnie: {liczba}, inne urządzenia: {razem} | Bieżnie: {liczba}. Inne urządzenia: {razem}. | |
| `treadmill.list.search-again` | Szukaj ponownie | Szukaj ponownie | |
| `treadmill.list.treadmill-caption` | {model} · sygnał {rssi} dBm | {model} · sygnał {sygnal} | Gdy model nieznany: „Bieżnia · sygnał {sygnal}”. |
| `treadmill.list.treadmill-generic` | Bieżnia | Bieżnia | |
| `treadmill.list.others-heading` | Inne urządzenia w pobliżu | Inne urządzenia w pobliżu | |
| `treadmill.list.others-caption` | sygnał {rssi} dBm | sygnał {sygnal} | |
| `treadmill.list.unnamed` | (bez nazwy) | Urządzenie bez nazwy | |
| `treadmill.list.automatic` | (tylko log: Znaleziono jedną bieżnię - łączę automatycznie) | Znaleziono jedną bieżnię. Łączę… | Krótki komunikat, żeby gracz wiedział, czemu lista zniknęła. |
| `treadmill.list.bt-off.title` | Bluetooth jest wyłączony | Bluetooth jest wyłączony | |
| `treadmill.list.bt-off.step-1` | 1. Otwórz Start > Ustawienia > Bluetooth i urządzenia. | 1. Otwórz Start > Ustawienia > Bluetooth i urządzenia. | |
| `treadmill.list.bt-off.step-2` | 2. Włącz Bluetooth. | 2. Włącz Bluetooth. | |
| `treadmill.list.bt-off.step-3` | 3. Wróć tutaj i kliknij Szukaj ponownie. | 3. Wróć tutaj i kliknij Szukaj ponownie. | |
| `treadmill.list.none.title` | Nie widzę bieżni | Nie widać żadnej bieżni | |
| `treadmill.list.none.step-1` | 1. Włącz bieżnię (pilotem albo przyciskiem). | 1. Włącz bieżnię pilotem albo przyciskiem. | |
| `treadmill.list.none.step-2` | 2. Rozłącz telefon: zamknij aplikację bieżni (KS Fit, Urevo) albo wyłącz w telefonie Bluetooth. Bieżnia przyjmuje jedno połączenie naraz. | 2. Zamknij aplikację bieżni w telefonie (np. KS Fit, Urevo) albo wyłącz w nim Bluetooth. Bieżnia łączy się tylko z jednym urządzeniem naraz. | |
| `treadmill.list.none.step-3` | 3. Sprawdź, czy Bluetooth w Windows jest włączony. | 3. Sprawdź, czy Bluetooth jest włączony: Start > Ustawienia > Bluetooth i urządzenia. | |
| `treadmill.list.none.step-4` | 4. Kliknij Szukaj ponownie. | 4. Kliknij Szukaj ponownie. | |
| `treadmill.list.blad_skanu` | {powód z ble.reason.*} | {jeden z ble.reason.*} | Pod tytułem listy, gdy skan się nie udał. |

### 4.3. Start i stop taśmy z aplikacji (podpowiedź na karcie sterowania)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `belt.starting` | Uruchamiam bieżnię… | Uruchamiam taśmę… | |
| `belt.starting-countdown` | Uruchamiam bieżnię (odliczanie ok. {sekundy} s)… | Uruchamiam taśmę. Bieżnia odlicza ok. {sekundy} s… | |
| `belt.started` | Bieżnia rusza. | Taśma rusza. | |
| `belt.stopped` | Bieżnia zatrzymana. | Taśma zatrzymana. | |
| `belt.refused` | Bieżnia nie przyjęła startu. Obudź ją pilotem albo sprawdź, czy klucz bezpieczeństwa jest na miejscu, i spróbuj jeszcze raz. | Bieżnia nie przyjęła startu. Sprawdź klucz bezpieczeństwa, obudź bieżnię pilotem i włącz sterowanie jeszcze raz. | Kolejność czynności jak w praktyce. |
| `belt.no-response` | Wysłano start, ale bieżnia nie odpowiedziała. Jeśli taśma nie rusza, uruchom ją pilotem. | Bieżnia nie odpowiedziała na start. Jeśli taśma stoi, uruchom ją pilotem. | |
| `belt.unsupported` | Ta bieżnia nie obsługuje startu z aplikacji - użyj pilota. | Ta bieżnia nie pozwala na start z komputera. Uruchom taśmę pilotem. | |
| `belt.no-connection` | Brak połączenia z bieżnią - start i stop tylko pilotem. | Bieżnia nie jest połączona. Taśmę uruchomisz i zatrzymasz tylko pilotem. | |

## 5. Ekran główny: karta poziomu

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.level.aria` | Poziom i osiągnięcia | Poziom i osiągnięcia. Kliknij, żeby zobaczyć szczegóły. | Nazwa dla czytnika ekranu. |
| `main.level.heading` | POZIOM {poziom} | POZIOM {poziom} | Wersaliki to styl, w danych zwykła pisownia „Poziom {poziom}” i CSS `text-transform`. |
| `main.level.xp` | {xp} / {xp_max} XP | {xp} / {xp_max} XP | |
| `main.level.xp-max` | {xp} XP | {xp} XP | Najwyższy poziom. |
| `main.level.to-next` | Jeszcze {km} km do poziomu {poziom} | Jeszcze {km} km do poziomu {poziom} | |
| `main.level.highest` | Najwyższy poziom. Szacunek. | Najwyższy poziom. Szacunek. | |
| `main.level.counter` | {liczba}/{razem} | {liczba}/{razem} | Liczba osiągnięć przy pucharze. |
| `main.level.hint` | {ranga}: {opis_rangi} | {ranga}: {opis_rangi} | |
| `main.level.simulator` | (nowy) | Poziomy rosną tylko za kilometry na prawdziwej bieżni. | Pokazać na karcie, gdy włączony jest symulator. Dziś brak informacji, dlaczego XP nie rośnie. |

## 6. Ekran główny: wskaźnik prędkości

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.gauge.aria` | Prędkość taśmy | Prędkość taśmy | |
| `main.gauge.unit` | km/h taśmy | km/h | Pod liczbą. „taśmy” jest w nazwie karty. |
| `main.gauge.about-aria` | {kmh} km/h, {podpis} | {kmh} km/h, {podpis} | |
| `main.gauge.disabled` | Wyłączone - {klawisz_wlaczania} włącza | Sterowanie wyłączone. {klawisz_wlaczania} włącza. | |
| `main.gauge.no-data` | Brak danych z bieżni | Brak danych z bieżni | Tryb Chodzenie, bieżnia niepołączona. |
| `main.gauge.waiting` | Czekam na dane | Czekam na dane z bieżni… | |
| `main.gauge.walking.standing` | Stoisz | Stoisz | |
| `main.gauge.walking.walk` | Chód · gra dostaje {klawisz_chodu} | Chód · gra dostaje {klawisz_chodu} | |
| `main.gauge.walking.run` | Bieg · gra dostaje {klawisz_biegu} + {klawisz_chodu} | Bieg · gra dostaje {klawisz_biegu} + {klawisz_chodu} | |
| `main.gauge.walking.trial` | {podpis} (podgląd) | Chód · tryb próbny, gra nic nie dostaje | Zastępuje dopisek „(podgląd)”. Dla biegu: „Bieg · tryb próbny, gra nic nie dostaje”. |
| `main.gauge.keys.none` | Bez klawisza · taśma {kmh} km/h | Bez klawisza · taśma {kmh} km/h | |
| `main.gauge.keys.walk` | Chód · {klawisz_chodu} · taśma {kmh} km/h | Chód · {klawisz_chodu} · taśma {kmh} km/h | |
| `main.gauge.keys.run` | Bieg · {klawisz_chodu} + {klawisz_biegu} · taśma {kmh} km/h | Bieg · {klawisz_chodu} + {klawisz_biegu} · taśma {kmh} km/h | |
| `main.gauge.pad.none` | Brak pada - {tasma} | Nie widać pada · {tasma} | `{tasma}` = `main.gauge.belt-stopped` albo `main.gauge.belt-kmh`. |
| `main.gauge.pad.state` | Gałka {procent}% - skok {stopien} - {tasma} | Gałka {procent}% · stopień {stopien} · {tasma} | |
| `main.gauge.belt-stopped` | taśma stoi | taśma stoi | |
| `main.gauge.belt-kmh` | taśma {kmh} km/h | taśma {kmh} km/h | |
| `main.gauge.training` | Trening · poziom {poziom} · taśma {kmh} km/h | Trening · poziom {poziom} · taśma {kmh} km/h | |

### 6.1. Żetony stref pod wskaźnikiem

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.zones.standing` | Stoisz / poniżej {kmh} | Stoisz / poniżej {kmh} km/h | |
| `main.zones.walk` | Chód · {klawisz_chodu} / od {kmh} km/h | Chód · {klawisz_chodu} / od {kmh} km/h | |
| `main.zones.run` | Bieg · {klawisz_biegu}+{klawisz_chodu} / od {kmh} km/h | Bieg · {klawisz_biegu} + {klawisz_chodu} / od {kmh} km/h | Spacje wokół „+” jak wszędzie indziej. |
| `main.zones.no-key` | Bez klawisza / {kmh} km/h | Bez klawisza / {kmh} km/h | Tryb Klawisze. |
| `main.zones.key` | {klawisz_chodu} / {kmh} km/h | {klawisz_chodu} / {kmh} km/h | |
| `main.zones.key-run` | {klawisz_biegu} + {klawisz_chodu} / {kmh} km/h | {klawisz_chodu} + {klawisz_biegu} / {kmh} km/h | Ta sama kolejność co we wskaźniku trybu Klawisze. |
| `main.zones.level` | Poziom {poziom} / {kmh} km/h | Poziom {poziom} / {kmh} km/h | Trening. |
| `main.zones.released` | Puszczona / {kmh} km/h | Gałka puszczona / {kmh} km/h | Pad, przy 5 stopniach skrót „0%”. |
| `main.zones.gear` | {procent}% / {kmh} km/h | od {procent}% / {kmh} km/h | |
| `main.zones.stop` | stop | stop | Wartość, gdy puszczona gałka zatrzymuje taśmę. |

### 6.2. Pasek treningu

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.training.level` | {poziom}\n{kmh} km/h | {poziom}\n{kmh} km/h | Przycisk poziomu. |
| `main.training.level-aria` | Poziom {poziom}: {kmh} km/h | Poziom {poziom}: {kmh} km/h. Kliknij, żeby ustawić. | |
| `main.training.stop` | Stop | Stop | |
| `main.training.stop-aria` | Stop - zatrzymaj taśmę | Zatrzymaj taśmę | |

## 7. Ekran główny: liczniki

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.counter.steps` | Kroki | Kroki | |
| `main.counter.cadence` | Kroki/min | Kroki na minutę | „Kroki/min” w kafelku, pełna nazwa dla czytnika ekranu. |
| `main.counter.distance` | Dystans | Dystans | |
| `main.counter.time` | Czas ruchu | Czas ruchu | |
| `main.counter.none` | - | – | Brak wartości. |
| `main.counter.km` | {km} km | {km} km | |

## 8. Ekran główny: karta sterowania

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.control.profile` | {profil} | {profil} | Nazwa profilu gry, z rozwijaną listą, gdy profili jest więcej. |
| `main.control.profile-aria` | Profil: {profil}. Kliknij, żeby zmienić | Profil gry: {profil}. Kliknij, żeby zmienić. | |
| `main.control.no-profile` | Sterowanie | Sterowanie | Gdy nie ma jeszcze osoby. |
| `main.control.manage` | Zarządzaj profilami | Zarządzaj profilami gier | Otwiera Ustawienia > Gry i sterowanie. |
| `main.control.switch` | Sterowanie w grze | Sterowanie | Przełącznik. W trybie Trening gra nic nie dostaje, więc „w grze” mylił. |
| `main.control.key-aria` | Klawisz włączania sterowania - kliknij, żeby zmienić | Klawisz włączania: {klawisz_wlaczania}. Kliknij, żeby zmienić. | |
| `main.control.key-hint` | Kliknij, żeby zmienić klawisz | Kliknij, żeby zmienić klawisz | |
| `main.control.about.belt` | uruchamia i zatrzymuje taśmę | uruchamia i zatrzymuje taśmę | Podpis przy klawiszu, gdy start i stop taśmy jest włączony. |
| `main.control.about.without-belt` | włącza i wyłącza sterowanie | włącza i wyłącza sterowanie | |
| `main.control.about.with-pad` | (albo pad: {przycisk_pada}) {opis} | {opis} · na padzie: {przycisk_pada} | Nawias na początku zdania był nieczytelny. |
| `main.control.about.training` | {opis} · {klawisz_szybciej} szybciej, {klawisz_wolniej} wolniej | {opis} · {klawisz_szybciej} szybciej, {klawisz_wolniej} wolniej | |
| `main.control.about.keys` | {opis} · {klawisz_chodu} przyspiesza | {opis} · {klawisz_chodu} przyspiesza | |
| `main.control.about.pad` | {opis} · gałka ustawia tempo | {opis} · gałka ustawia tempo | |
| `main.control.about.walking` | {opis} · działa też w grze | {opis} · działa też w grze | |

### 8.1. Kafelki trybów

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `mode.walking.name` | Chodzenie | Chodzenie | |
| `mode.walking.about` | ruch = W w grze | idziesz, postać idzie | Zapis z „=” był zagadką. Klawisz może nie być W. |
| `mode.keys.name` | Klawisze | Klawisze | |
| `mode.keys.about` | W rusza taśmę | {klawisz_chodu} rusza taśmę | Z prawdziwym klawiszem. |
| `mode.pad.name` | Pad | Pad | |
| `mode.pad.about` | gałka = tempo | gałka ustawia tempo | |
| `mode.training.name` | Trening | Trening | |
| `mode.training.about` | 4 poziomy tempa | 4 stałe tempa, bez gry | |
| `mode.aria` | Tryb: {tryb} - {opis} | Tryb {tryb}: {opis} | |
| `mode.selected` | {tryb} (wybrany). {opis} | {tryb}, wybrany. {opis} | |

### 8.2. Podpowiedź pod kafelkami trybów

To tu w 0.5.1 był tekst „Podgląd: nic nie jest naciskane - Klawiatura w Ustawieniach.”.
W 0.5.2 tryb Trening pokazywał podpowiedź trybu Chodzenie (błąd w `render_output_hint`: brak gałęzi
dla Treningu), dlatego dochodzi osobny tekst.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.hint.walking` | Gdy idziesz, aplikacja trzyma {klawisz_chodu} w aktywnym oknie gry, a przy szybszym chodzie {klawisz_biegu} + {klawisz_chodu}. | Idź po bieżni, a postać pójdzie razem z Tobą: gra dostaje {klawisz_chodu}, a przy szybszym tempie {klawisz_biegu} + {klawisz_chodu}. Okno gry musi być na wierzchu. | Ostatnie zdanie to częsta przyczyna „postać nie idzie”. |
| `main.hint.walking-trial` | Tryb próbny: aplikacja nie naciska klawiszy w grze. Żeby postać szła, w Ustawieniach > Gry i sterowanie ustaw Wyjście na Klawiatura. | Tryb próbny: gra nie dostaje klawiszy, więc postać stoi. Żeby szła, włącz Ustawienia > Gry i sterowanie > Sterowanie > Klawisze w grze. | Nazwa opcji zgodna z `settings.walking.keys-in-game`. |
| `main.hint.keys` | Trzymaj {klawisz_chodu}, żeby przyspieszyć, {klawisz_chodu} + {klawisz_biegu} - bieg. | Trzymaj {klawisz_chodu}, a taśma przyspieszy. {klawisz_chodu} + {klawisz_biegu} to bieg. Puść klawisz, a taśma zwolni. | |
| `main.hint.pad` | Wychyl lewą gałkę - im dalej, tym szybciej. Skoki zmienisz w Ustawieniach. | Wychyl lewą gałkę: im dalej, tym szybciej jedzie taśma. Stopnie ustawisz w Ustawienia > Gry i sterowanie > Sterowanie. | |
| `main.hint.training` | (nowy; dziś tekst trybu Chodzenie) | Kliknij poziom albo użyj {klawisz_szybciej} i {klawisz_wolniej}. Gra nie dostaje klawiszy. | |

## 9. Ustawienia: kategorie i ścieżki

Nazwy kategorii i kart są celem ścieżek „Ustawienia > …” we wszystkich tekstach.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.title` | Ustawienia | Ustawienia | |
| `path.settings` | Ustawienia | Ustawienia | |
| `settings.category.people.name` | Konto i osoby | Konto i osoby | |
| `settings.category.people.about` | Osoby, konto online, kto widzi wyniki | Osoby, konto online, kto widzi wyniki | |
| `settings.category.control.name` | Gry i sterowanie | Gry i sterowanie | |
| `settings.category.control.about` | Profile gier, tryb sterowania, klawisz włączania | Profile gier, tryb sterowania, klawisz włączania | |
| `settings.category.treadmill.name` | Bieżnia | Bieżnia | |
| `settings.category.treadmill.about` | Start i stop taśmy, symulator, obsługiwane modele | Twoja bieżnia, start i stop taśmy, symulator | |
| `settings.category.levels.name` | Poziomy i powiadomienia | Poziomy i powiadomienia | |
| `settings.category.levels.about` | Popupy osiągnięć nad grą, dźwięk | Powiadomienia o osiągnięciach nad grą, dźwięk | |
| `settings.category.appearance.name` | Wygląd i okno | Wygląd i okno | |
| `settings.category.appearance.about` | Motyw, kolor, tekst, okno, przycisk na ekranie | Motyw, kolor, wielkość tekstu, okno, przycisk na ekranie | Język był tu w 0.6.4, od 0.6.5 ma własną kategorię. |
| `language.category.name` | (nowy) | Język | Od 0.6.5: kategoria tuż po „Wygląd i okno”. Cel ścieżek „Ustawienia > Język”. Samo słowo, bez „Language”: poza angielskim interfejs sam dopisuje „ · Language” (docs/i18n.md, „Droga powrotu”). |
| `language.category.about` | (nowy) | {jezyk} · wybór i pobieranie języków | Opis pod nazwą kategorii. `{jezyk}` to nazwa wybranego języka w nim samym („Polski”, „English”). |
| `settings.category.data.name` | Dane i kopia | Dane i kopia | |
| `settings.category.data.about` | Eksport, import, folder danych | Kopia danych, przeniesienie na inny komputer | |
| `settings.category.help.name` | Pomoc i diagnostyka | Pomoc i diagnostyka | |
| `settings.category.help.about` | Zgłoś problem, logi, aktualizacje | Zgłoś problem, dziennik, aktualizacje | |
| `settings.value.people` | {osoba} · konto {pseudonim} | {osoba} · konto {pseudonim} | Wartość przy zwiniętej kategorii. |
| `settings.value.control` | {profil} · {tryb} · {klawisz_wlaczania} | {profil} · {tryb} · {klawisz_wlaczania} | |
| `settings.value.treadmill-simulator` | symulator | symulator | |
| `settings.value.treadmill-none` | nie wybrano | nie wybrano | |
| `settings.value.treadmill` | {nazwa_bt} | {model} | Nazwa modelu zamiast nazwy Bluetooth. |
| `settings.value.levels-on` | popupy włączone | powiadomienia włączone | |
| `settings.value.levels-off` | bez popupów | powiadomienia wyłączone | |
| `settings.value.theme` | jak Windows / jasny / ciemny | jak Windows / jasny / ciemny | |
| `settings.value.help` | wersja {wersja} | wersja {wersja} | |

## 10. Ustawienia > Konto i osoby > Osoby

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.people.title` | Osoby | Osoby | |
| `settings.people.about` | Każda osoba ma swoje profile gier, ustawienia i historię kroków. | Każda osoba ma własne profile gier, ustawienia i historię kroków. | |
| `settings.people.row` | {liczba} prof. gier · dziś {kroki} kroków · konto {pseudonim} | {liczba} {liczba, plural, one {profil gry} few {profile gier} many {profili gier} other {profile gier}} · dziś {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · konto {pseudonim} | Bez skrótu „prof.”, z odmianą. Część „· konto …” tylko z kontem. |
| `settings.people.add` | Dodaj osobę | Dodaj osobę | |
| `settings.people.add-with-account` | Dodaj osobę z kontem online | Dodaj osobę z kontem online | |
| `settings.people.edit` | Edytuj: {osoba} | Edytuj: {osoba} | Ikona ołówka w wierszu. |

## 11. Ustawienia > Gry i sterowanie > Profile gier oraz edycja profilu

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.profiles.title` | Profile gier · {osoba} | Profile gier · {osoba} | |
| `settings.profiles.about` | Ustawienia sterowania i kolor zapisują się w zaznaczonym profilu. | Sterowanie i kolor zapisują się w zaznaczonym profilu gry. | |
| `settings.profiles.new` | Nowy profil | Nowy profil gry | |
| `settings.profiles.summary.pad` | Pad · {liczba} skoki · do {kmh} km/h | Pad · {liczba} {liczba, plural, one {stopień} few {stopnie} many {stopni} other {stopnie}} · do {kmh} km/h | Dziś zawsze „skoki”, także przy 5. |
| `settings.profiles.summary.keys` | Klawisze · {kmh} / {kmh_bieg} km/h | Klawisze · chód {kmh} km/h, bieg {kmh_bieg} km/h | |
| `settings.profiles.summary.training` | Trening · {min_kmh}-{max_kmh} km/h | Trening · {min_kmh}–{max_kmh} km/h | |
| `settings.profiles.summary.walking` | Chodzenie · chód od {kmh} km/h | Chodzenie · chód od {kmh} km/h | |
| `profile.title-edit` | Edytuj profil | Edytuj profil gry | |
| `profile.title-new` | Nowy profil | Nowy profil gry | |
| `profile.game` | Gra | Gra | |
| `profile.browse-folder` | Wskaż folder gry | Wskaż folder gry… | Otwiera okno wyboru. |
| `profile.browse-file-dialog` | Wskaż plik gry | Wskaż plik gry | Tytuł okna systemowego. |
| `profile.file-filter` | Gry (*.exe *.lnk);;Wszystkie pliki (*) | Gry (*.exe, *.lnk) / Wszystkie pliki | Filtr okna wyboru (format zależny od API Tauri). |
| `profile.browse-about` | Wskaż folder gry - aplikacja weźmie z pliku gry nazwę, ikonę i kolor. | Wskaż folder gry, a WalkLevel weźmie z niej nazwę, ikonę i kolor. | |
| `profile.browse-hint` | Wybierz plik .exe albo skrót | Wybierz plik gry (.exe) albo jej skrót. | |
| `profile.from-game` | Ikona i kolor wzięte z pliku gry - możesz je zmienić niżej. | Ikona i kolor są z pliku gry. Możesz je zmienić niżej. | |
| `profile.change` | Zmień | Zmień | |
| `profile.no-file` | Nie znalazłem pliku gry w tym miejscu. | Nie ma pliku gry w tym folderze. Wskaż folder z plikiem .exe gry. | Bez rodzaju i z działaniem. |
| `profile.name` | Nazwa profilu | Nazwa profilu | |
| `profile.name-example` | Nazwa gry, np. Cyberpunk 2077 | Np. Cyberpunk 2077 | Placeholder. |
| `profile.online` | Pokazuj tę grę na koncie online | Pokazuj tę grę na koncie online | |
| `profile.online-about` | Gdy wyłączone, sesje idą na konto bez nazwy gry | Gdy wyłączone, sesje trafiają na konto bez nazwy gry. | |
| `profile.color` | Kolor | Kolor | |
| `profile.icon` | Ikona | Ikona | |
| `profile.duplicate` | Duplikuj | Duplikuj | |
| `profile.remove` | Usuń profil | Usuń profil | Przycisk z przytrzymaniem. |
| `profile.start-from` | Zacznij od | Zacznij od | |
| `profile.start-copy` | Kopia obecnego | Kopii obecnego | Druga forma pasuje do „Zacznij od”. |
| `profile.start-default` | Domyślne | Ustawień domyślnych | |
| `profile.start-about` | Kopia obecnego bierze tryb, klawisze, skoki pada i prędkości z profilu {profil}. | Kopia przejmie tryb, klawisze, stopnie pada i prędkości z profilu {profil}. | |
| `profile.create` | Utwórz i włącz profil | Utwórz profil i przełącz na niego | |
| `profile.default-name` | Profil | Profil | Nazwa nowego profilu, gdy pole puste. |
| `profile.default` | Domyślny | Domyślny | Nazwa pierwszego profilu. |
| `profile.copy-name` | {profil} (kopia) | {profil} (kopia) | |
| `profile.icon.pad` | Pad | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.shield` | Tarcza | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.fire` | Ogień | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.star` | Gwiazda | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.auto` | Auto | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.plane` | Samolot | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.world` | Świat | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.flag` | Flaga | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.robot` | Robot | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.brick` | Klocek | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.sparkles` | Iskry | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |
| `profile.icon.heart` | Serce | bez zmian | Nazwy ikon dla czytnika ekranu: `Ikona {nazwa}`. |

### 11.1. Wybór koloru

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `color.button` | Kolor | Kolor | Otwiera 20 kolorów. |
| `color.aria` | Kolor profilu: {kolor} | Kolor profilu: {kolor} | |
| `color.swatch` | Kolor {kolor} | Kolor {kolor} | |
| `color.from-icon` | · dobrany z ikony gry | · dobrany z ikony gry | |
| `color.manual` | · wybrany ręcznie (z ikony: {kolor}) | · wybrany ręcznie (z ikony: {kolor}) | |
| `settings.appearance.color` | Kolor · zapisuje się w profilu {profil} | Kolor · zapisuje się w profilu gry {profil} | |

## 12. Ustawienia > Gry i sterowanie > Sterowanie

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.control.title` | Sterowanie · {profil} | Sterowanie · {profil} | |
| `settings.control.choice` | Ustawienia trybu | Tryb | Nazwa przełącznika trybów dla czytnika ekranu. |
| `settings.control.active` | ✓ to aktywny tryb. Wybierz inny, żeby ustawić go zawczasu. | Ten tryb działa teraz. Możesz też wybrać inny i ustawić go na później. | Bez znaku ✓ w treści (ikona w przełączniku wystarczy). |
| `settings.control.inactive` | Aktywny jest tryb {tryb} - te ustawienia zadziałają po zmianie trybu. | Teraz działa tryb {tryb_aktywny}. Te ustawienia zadziałają po przełączeniu na tryb {tryb}. | |
| `settings.control.enable-mode` | Włącz {tryb} | Przełącz na {tryb} | |

### 12.1. Tryb Chodzenie

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.walking.walk-key` | Chód | Klawisz chodu | Rola przycisku przypisywania. |
| `settings.walking.run-key` | Bieg | Klawisz biegu | |
| `settings.walking.keys-in-game` | Wyjście: Podgląd / Klawiatura | Klawisze w grze: Włączone / Tryb próbny | Główna zmiana zgłoszona przez Damiana. „Wyjście” i „Podgląd” nic nie mówiły graczowi. |
| `settings.walking.keys-in-game-about` | (nowy) | Tryb próbny: aplikacja pokazuje, co by nacisnęła, ale gra nic nie dostaje. Do sprawdzenia progów bez ruszania postacią. | Pod przełącznikiem. |
| `settings.walking.walk-from` | Chód od | Chód od | Pole z km/h. |
| `settings.walking.run-from` | Bieg od | Bieg od | |
| `settings.walking.hysteresis` | Bieg wyłącza się {kmh} km/h niżej, żeby Shift nie migał. | Bieg wyłącza się {kmh} km/h poniżej progu, żeby {klawisz_biegu} nie włączał się i nie wyłączał co chwilę. | Z prawdziwym klawiszem zamiast „Shift”. |
| `settings.walking.quick-stop` | Szybkie zatrzymanie postaci | Szybkie zatrzymanie postaci | |
| `settings.walking.quick-stop-about` | Gdy taśma gwałtownie hamuje | Postać staje od razu, gdy taśma gwałtownie zwalnia. | |
| `settings.walking.quick-stop-aria` | Szybkie zatrzymanie | Szybkie zatrzymanie postaci | |

### 12.2. Tryb Klawisze

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.keys.walk-key` | Chód | Klawisz chodu | |
| `settings.keys.run-key` | Bieg | Klawisz biegu | |
| `settings.keys.none` | Bez klawisza / taśma zwalnia do | Bez klawisza / Tempo, gdy nie trzymasz klawisza i po wyłączeniu sterowania. | Pole z km/h przy „Klawisz puszczony: Wolne tempo” (0.6.1). |
| `settings.keys.walk` | {klawisz_chodu} / chód | {klawisz_chodu} / tempo chodu | |
| `settings.keys.run` | {klawisz_biegu} + {klawisz_chodu} / bieg | {klawisz_chodu} + {klawisz_biegu} / tempo biegu | |
| `settings.keys.about` | (nowy) | Trzymany klawisz ustawia prędkość taśmy. Gra też dostaje te klawisze. | Dziś tryb nie ma żadnego opisu w Ustawieniach. Jeśli gra nie dostaje klawiszy w tym trybie, drugie zdanie usunąć (sprawdzić w kodzie 0.6.0). |

### 12.3. Tryb Pad

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.pad.none` | Nie widzę pada. Podłącz DualSense albo pada Xbox (kablem albo Bluetooth). | Nie widać pada. Podłącz DualSense, DualShock 4 albo pad Xbox kablem lub przez Bluetooth. | |
| `settings.pad.state` | {pad}: wychylenie {procent}%, skok {stopien}. | {pad}: wychylenie {procent}%, stopień {stopien}. | |
| `settings.pad.ladder-about` | Przeciągnij kółka, żeby zmienić, od jakiego wychylenia działa skok. Trójkąt to gałka teraz. | Przeciągnij kółko, żeby ustawić, od jakiego wychylenia gałki zaczyna się stopień. Trójkąt pokazuje, gdzie jest gałka teraz. | |
| `settings.pad.ladder-aria` | Progi skoków pada | Progi stopni pada | |
| `settings.pad.count` | Liczba skoków | Liczba stopni | |
| `settings.pad.released` | Gałka puszczona | Gałka puszczona | |
| `settings.pad.released.stop` | Taśma staje | Taśma staje | |
| `settings.pad.released.slow` | Skok 1 | Tempo stopnia 1 | Taśma jedzie dalej najwolniejszym tempem. |
| `settings.pad.released.zero` | 0 km/h (test) | 0 km/h (próba) | |
| `settings.pad.countdown` | Ta bieżnia po zatrzymaniu rusza dopiero po ok. {sekundy} s odliczania. „Skok 1” trzyma taśmę w ruchu - gałka działa od razu. | Ta bieżnia po zatrzymaniu rusza dopiero po ok. {sekundy} s. Wybierz „Tempo stopnia 1”, żeby taśma nie stawała i gałka działała od razu. | |
| `settings.pad.gear` | Skok {stopien} / od {procent}% wychylenia | Stopień {stopien} / od {procent}% wychylenia | |
| `settings.pad.gear-released` | Gałka puszczona | Gałka puszczona | Pierwszy wiersz listy prędkości. |

### 12.4. Tryb Trening

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.training.about` | Zwykłe sterowanie bieżnią z komputera. {klawisz_wlaczania} rusza i zatrzymuje, {klawisz_szybciej} i {klawisz_wolniej} zmieniają poziom, a na ekranie głównym poziom wybierzesz kliknięciem. Gra nie dostaje klawiszy. | Sterowanie bieżnią z komputera, bez gry. {klawisz_wlaczania} uruchamia i zatrzymuje taśmę, {klawisz_szybciej} i {klawisz_wolniej} zmieniają poziom. Poziom wybierzesz też kliknięciem na ekranie głównym. | |
| `settings.training.level` | Poziom {poziom} | Poziom {poziom} | Pole z km/h. |

### 12.5. Pole liczby (wspólne)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `field.less` | {nazwa}: mniej | {nazwa}: mniej | Dostępność. |
| `field.more` | {nazwa}: więcej | {nazwa}: więcej | |
| `field.type` | {nazwa}: wpisz wartość | {nazwa}: wpisz wartość | |
| `field.type-hint` | Kliknij i wpisz wartość, np. 2,3 | Kliknij i wpisz wartość, np. 2,3 | |
| `field.kmh` | {kmh} km/h | {kmh} km/h | |

## 13. Ustawienia > Gry i sterowanie > Klawisz włączania sterowania

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.toggle.title` | Klawisz włączania sterowania | Klawisz włączania sterowania | |
| `settings.toggle.role` | Start/stop | Klawisz włączania | Rola przycisku przypisywania. |
| `settings.toggle.about` | Kliknij i naciśnij klawisz albo kombinację, np. Ctrl+Shift+F8. Działa też w grze. Bez skrótów Windows (Win, Alt+Tab, Alt+F4) i nakładek (Shift+Tab, Alt+Z). | Kliknij przycisk niżej i naciśnij klawisz albo kombinację, np. Ctrl+Shift+F8. Działa też w trakcie gry. Skróty Windows i nakładek (np. Alt+Tab, Shift+Tab) nie zadziałają. | |
| `settings.toggle.pad-heading` | Albo przycisk na padzie (DualSense, DualShock, Xbox) | Albo przycisk na padzie (DualSense, DualShock, Xbox) | |
| `settings.toggle.pad-assign` | Przypisz przycisk pada | Przypisz przycisk pada | |
| `settings.toggle.pad-waiting` | Naciśnij przycisk na padzie… | Naciśnij przycisk na padzie… | |
| `settings.toggle.pad-hint` | Przycisk pada działa jak klawisz włączania - też w grze. Najlepiej taki, którego gra nie używa: panel dotykowy, Create albo kliknięcie gałki. | Przycisk pada działa jak klawisz włączania, także w trakcie gry. Wybierz taki, którego gra nie używa, np. panel dotykowy, Create albo wciśnięcie gałki. | |
| `settings.toggle.pad-remove` | Usuń | Usuń | |
| `settings.toggle.pad-warning` | {przycisk_pada} to w wielu grach skok albo akcja - rozważ inny przycisk. | {przycisk_pada} w wielu grach to skok albo akcja. Lepiej wybierz inny przycisk. | Komunikat po przypisaniu Krzyżyka/Kółka/A/B. |
| `settings.pace.title` | (nowy) | Klawisze szybciej i wolniej | Karta pod kartą klawisza włączania. |
| `settings.pace.about` | (nowy) | W trybie Trening zmieniają poziom, z symulatorem jego prędkość. Działają też w trakcie gry. Kombinacje są dozwolone, np. Ctrl+F7. | |
| `settings.pace.faster` | (nowy) | Szybciej | Rola przycisku przypisywania („Szybciej: F7”). |
| `settings.pace.slower` | (nowy) | Wolniej | Jw. („Wolniej: F6”). |
| `settings.toggle.profile-switch` | Zmiana profilu na karcie sterowania | Zmiana profilu gry na ekranie głównym | |
| `settings.toggle.profile-switch-about` | Lista profili po kliknięciu nazwy (przy jednym profilu i tak jej nie ma) | Kliknięcie nazwy profilu otwiera listę profili. Działa, gdy profili jest więcej niż jeden. | |

### 13.1. Przycisk przypisywania klawisza (wspólny)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `key.button` | {rola}: {klawisz} | {rola}: {klawisz} | |
| `key.waiting` | {rola}: naciśnij klawisz… | {rola}: naciśnij klawisz… | |
| `key.waiting-combination` | {rola}: {wcisniete}+… | {rola}: {wcisniete}+… | Trzymane modyfikatory. |
| `key.hint` | Kliknij i naciśnij nowy klawisz (Esc anuluje) | Kliknij i naciśnij nowy klawisz. Esc anuluje. | |
| `key.aria` | {rola}: {klawisz}. Kliknij, żeby zmienić klawisz | {rola}: {klawisz}. Kliknij, żeby zmienić. | |

### 13.2. Klawisze, których nie da się użyć (`klawisze.py`)

Format całego komunikatu: `key.error.generic` z jednym powodem.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `key.error.generic` | Nie można użyć tego klawisza: {powod}. | Tego klawisza nie da się użyć: {powod}. Wybierz inny. | |
| `key.reason.slower` | F6 to skrót symulatora | {klawisz_wolniej} zwalnia symulator i trening | Klawisz wolniej z Ustawień (domyślnie F6). Do 0.6.0 klucz `klawisz.powod.f6` ze stałym F6. |
| `key.reason.faster` | F7 to skrót symulatora | {klawisz_szybciej} przyspiesza symulator i trening | Jw. dla klawisza szybciej (domyślnie F7). |
| `key.reason.esc` | Esc anuluje wybór klawisza | Esc anuluje wybór klawisza | |
| `key.reason.f12` | F12 jest zarezerwowany przez Windows | F12 jest zajęty przez Windows | |
| `key.reason.print-screen` | Print Screen robi zrzut ekranu w Windows | Print Screen robi zrzut ekranu | |
| `key.reason.alt-tab` | Alt+Tab przełącza okna | Alt+Tab przełącza okna | |
| `key.reason.alt-f4` | Alt+F4 zamyka okno | Alt+F4 zamyka okno | |
| `key.reason.alt-esc` | Alt+Esc przełącza okna | Alt+Esc przełącza okna | |
| `key.reason.alt-space` | Alt+Spacja otwiera menu okna | Alt+Spacja otwiera menu okna | |
| `key.reason.alt-enter` | Alt+Enter przełącza pełny ekran w grach | Alt+Enter przełącza pełny ekran w grach | |
| `key.reason.alt-z` | Alt+Z otwiera nakładkę NVIDIA | Alt+Z otwiera nakładkę NVIDIA | |
| `key.reason.alt-f1` | Alt+F1 to zrzut ekranu NVIDIA | Alt+F1 robi zrzut ekranu w NVIDIA | |
| `key.reason.alt-f9` | Alt+F9 nagrywa w NVIDIA | Alt+F9 nagrywa w NVIDIA | |
| `key.reason.alt-f10` | Alt+F10 zapisuje powtórkę NVIDIA | Alt+F10 zapisuje powtórkę w NVIDIA | |
| `key.reason.shift-tab` | Shift+Tab otwiera nakładkę Steam | Shift+Tab otwiera nakładkę Steam | |
| `key.reason.ctrl-esc` | Ctrl+Esc otwiera menu Start | Ctrl+Esc otwiera menu Start | |
| `key.reason.ctrl-shift-esc` | Ctrl+Shift+Esc otwiera Menedżer zadań | Ctrl+Shift+Esc otwiera Menedżera zadań | Dopełniacz. |
| `key.reason.ctrl-alt-del` | Ctrl+Alt+Delete to skrót systemowy | Ctrl+Alt+Delete jest zajęty przez Windows | |
| `key.reason.ctrl-c` | Ctrl+C kopiuje | Ctrl+C kopiuje | Analogicznie Ctrl+V wkleja, Ctrl+X wycina, Ctrl+Z cofa, Ctrl+Y ponawia, Ctrl+A zaznacza wszystko, Ctrl+S zapisuje. |
| `key.error.win` | Skróty z klawiszem Windows są zarezerwowane przez system. | Skrótów z klawiszem Windows nie da się użyć. Wybierz inną kombinację. | |
| `key.error.single` | Wybierz klawisz razem z Ctrl, Alt albo Shift, np. Ctrl+Shift+F8. | Ten klawisz zadziała tylko z Ctrl, Alt albo Shift, np. Ctrl+Shift+F8. | |
| `key.error.taken` | {powod} - wybierz inną kombinację. | {powod}. Wybierz inną kombinację. | |
| `key.error.altgr` | {klawisz} to AltGr - pisze polskie znaki. Wybierz inną kombinację. | {klawisz} działa jak AltGr i pisze polskie znaki. Wybierz inną kombinację. | |
| `key.error.shift-letter` | Shift + litera pisze wielką literę - dodaj Ctrl albo Alt, np. Ctrl+Shift. | Shift z literą pisze wielką literę. Dodaj Ctrl albo Alt, np. Ctrl+Shift+K. | |
| `key.error.same` | Chód i bieg muszą mieć różne klawisze. | Chód i bieg muszą mieć różne klawisze. | |
| `key.error.toggle-collides` | Start/stop musi mieć inny klawisz niż chód i bieg. | Klawisz włączania musi być inny niż klawisze chodu i biegu. | |
| `key.error.toggle-forbidden` | Tego klawisza nie da się użyć jako start/stop - wybierz inny. | Tego klawisza nie da się użyć jako klawisza włączania. Wybierz inny. | |
| `key.error.pace-same` | (nowy) | Szybciej i wolniej muszą mieć różne klawisze. | |
| `key.error.pace-collides` | (nowy) | Klawisze szybciej i wolniej muszą być inne niż klawisze włączania, chodu i biegu. | Ten sam klawisz z innym modyfikatorem też się liczy. |
| `key.error.pace-forbidden` | (nowy) | Tego klawisza nie da się użyć do zmiany prędkości. Wybierz inny. | Klawisz bez kodu wirtualnego. |
| `key.error.walk-with-modifier` | Chód i bieg to pojedyncze klawisze - bez Ctrl, Alt i Shift. | Chód i bieg to pojedyncze klawisze, bez kombinacji z Ctrl, Alt albo Shift. | Sam Shift jako klawisz biegu jest dozwolony (domyślny), zabronione są tylko kombinacje. Stare zdanie sugerowało, że Shift w ogóle odpada. |
| `key.code` | Kod {liczba} | Klawisz nr {liczba} | Klawisz bez nazwy. |

## 14. Ustawienia > Bieżnia

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.treadmill.title` | Taśma i połączenie | Twoja bieżnia | |
| `settings.treadmill.about` | {model} ({nazwa_bt})\n{min_kmh}-{max_kmh} km/h · rozruch ok. {sekundy} s · firmware {wersja_bt} | {model}\nTaśma {min_kmh}–{max_kmh} km/h · start ok. {sekundy} s · oprogramowanie {wersja_bt} | Nazwę Bluetooth pokazać w podpowiedzi po najechaniu, nie w treści. |
| `settings.treadmill.simulator-about` | Symulator bieżni · {min_kmh}-{max_kmh} km/h | Symulator bieżni · {min_kmh}–{max_kmh} km/h | |
| `settings.treadmill.none` | Brak zapamiętanej bieżni | Nie wybrano bieżni. Kliknij Szukaj bieżni na ekranie głównym. | |
| `settings.treadmill.start-stop` | Klawisz uruchamia i zatrzymuje taśmę | {klawisz_wlaczania} uruchamia i zatrzymuje taśmę | |
| `settings.treadmill.start-stop-about` | Wyłącz, jeśli wolisz startować tylko pilotem | Wyłącz, jeśli taśmę uruchamiasz tylko pilotem. | |
| `settings.treadmill.start-stop-aria` | Start i stop bieżni | Start i stop taśmy | |
| `settings.treadmill.simulator` | Symulator bieżni | Symulator bieżni | |
| `settings.treadmill.simulator-switch-about` | Bez bieżni: {klawisz_wolniej} wolniej, {klawisz_szybciej} szybciej | Próba bez bieżni: {klawisz_szybciej} przyspiesza, {klawisz_wolniej} zwalnia. Sesje z symulatora nie dają XP i nie trafiają na konto online. | Gracz nie wiedział, czemu nie rośnie poziom. |
| `settings.treadmill.models` | Obsługiwane bieżnie… | Obsługiwane bieżnie… | |
| `settings.treadmill.models-hint` | Lista modeli, pobieranie nowych i dodawanie profilu z pliku | Lista modeli, pobieranie nowych i dodawanie profilu bieżni z pliku | |
| `settings.treadmill.forget` | Zapomnij bieżnię | Zapomnij bieżnię | Przycisk z przytrzymaniem. |

### 14.1. Ekran „Obsługiwane bieżnie”

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `models.title` | Obsługiwane bieżnie | Obsługiwane bieżnie | |
| `models.about` | Bieżnię rozpoznajemy po nazwie Bluetooth. Profil modelu to dane: zakres prędkości, odliczanie przy starcie, nazwa - nie program. Nowy model tego samego rodzaju działa od razu po pobraniu profilu. | WalkLevel rozpoznaje bieżnię po nazwie Bluetooth. Profil bieżni opisuje zakres prędkości i czas startu. Nowy model działa od razu po pobraniu jego profilu. | Zdanie „nie program” to wiedza dla programisty. |
| `models.kind.kingsmith` | KingSmith | KingSmith | |
| `models.kind.ftms` | Bluetooth FTMS | Standard Bluetooth FTMS | |
| `models.built-in` | w aplikacji | wbudowany | |
| `models.range` | {min_kmh}-{max_kmh} km/h | {min_kmh}–{max_kmh} km/h | |
| `models.brand-others` | pozostałe modele marki | pozostałe modele marki | |
| `models.start-delay` | rozruch ok. {sekundy} s | start ok. {sekundy} s | |
| `models.names` | nazwy {lista} | nazwy Bluetooth: {lista} | |
| `models.yours` | {model} · Twoja bieżnia | {model} · Twoja bieżnia | |
| `models.remove` | Usuń | Usuń | |
| `models.remove-aria` | Usuń profil {model} | Usuń profil bieżni {model} | |
| `models.add` | Dodaj z pliku… | Dodaj z pliku… | |
| `models.add-hint` | Profil .json od autora albo innego użytkownika | Plik profilu bieżni od autora albo innej osoby | |
| `models.add-dialog` | Dodaj profil bieżni | Dodaj profil bieżni | Tytuł okna systemowego. |
| `models.add-filter` | Profil bieżni (*.json) | Profil bieżni (*.json) | |
| `models.check` | Sprawdź nowe modele | Sprawdź nowe modele | |
| `models.checking` | Sprawdzam listę modeli na GitHubie… | Sprawdzam listę modeli… | |
| `models.error` | Nie udało się pobrać listy modeli. | Nie udało się pobrać listy modeli. {powod} | `{powod}` z `models.reason.*`. |
| `models.new` | Nowe modele: {lista} | Nowe modele: {lista}. | |
| `models.updated` | Zaktualizowane: {lista} | Zaktualizowane: {lista}. | |
| `models.rejected` | Odrzucone (nie przeszły sprawdzenia): {liczba}. | Pominięte, bo plik był uszkodzony: {liczba}. | |
| `models.up-to-date` | Masz wszystkie znane modele. | Masz wszystkie znane modele. | |
| `models.added` | Dodano: {model}. | Dodano profil bieżni {model}. | |
| `models.removed` | Profil usunięty. | Usunięto profil bieżni. | |
| `models.reason.address` | Nieoczekiwany adres - przerwano dla bezpieczeństwa. | Pobieranie przerwane dla bezpieczeństwa (nieznany adres). | |
| `models.reason.redirect` | Serwer przekierował poza GitHub - przerwano. | Pobieranie przerwane dla bezpieczeństwa (nieznany adres). | Jeden tekst dla obu przypadków. |
| `models.reason.no-list` | Lista modeli nie jest jeszcze opublikowana - spróbuj po aktualizacji aplikacji. | Lista modeli jest jeszcze niedostępna. Spróbuj po aktualizacji WalkLevel. | |
| `models.reason.code` | Serwer odpowiedział błędem {kod}. | Serwer nie odpowiada poprawnie. Spróbuj później. (kod {kod}) | |
| `models.reason.internet` | Brak internetu albo GitHub nie odpowiada. | Brak połączenia z internetem. Sprawdź połączenie i spróbuj ponownie. | |
| `models.reason.too-large` | Plik jest za duży jak na profil bieżni - odrzucono. | To nie jest profil bieżni: plik jest za duży. | |
| `models.reason.format` | Nieznany format listy modeli - zaktualizuj aplikację. | Ta lista modeli wymaga nowszej wersji. Zaktualizuj WalkLevel. | |
| `models.reason.bad-entry` | Lista modeli zawiera niepoprawny wpis - przerwano. | Lista modeli jest uszkodzona. Spróbuj później. | |
| `models.file.unreadable` | Nie da się odczytać pliku. | Nie da się odczytać tego pliku. | Dodawanie z pliku. |
| `models.file.too-large` | Plik jest za duży jak na profil bieżni. | To nie jest profil bieżni: plik jest za duży. | |
| `models.file.wrong` | To nie jest poprawny profil bieżni: {szczegoly} | To nie jest poprawny profil bieżni. ({szczegoly}) | Szczegóły z walidacji (`sterowniki/profile.py`) zostają techniczne, w nawiasie. |

## 15. Ustawienia > Poziomy i powiadomienia

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.levels.title` | Popupy osiągnięć i awansów | Powiadomienia o osiągnięciach i awansach | |
| `settings.levels.enable` | Popupy na ekranie | Powiadomienia nad grą | |
| `settings.levels.enable-about` | Osiągnięcia i awanse w prawym dolnym rogu, także nad grą. Nie zabierają fokusu, kliknięcia przechodzą do gry | Pojawiają się w prawym dolnym rogu, także nad grą. Nie przerywają gry: klawisze i kliknięcia dalej trafiają do gry. | Bez słowa „fokus”. |
| `settings.levels.sound` | Dźwięk przy popupie | Dźwięk powiadomienia | |
| `settings.levels.sound-about` | Krótki dźwięk przy zdobyciu | Krótki dźwięk przy nowym osiągnięciu i awansie. | |
| `settings.levels.sample-popup` | Pokaż przykładowy popup | Pokaż przykładowe powiadomienie | |

## 16. Ustawienia > Wygląd i okno

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.appearance.title` | Motyw i okno | Motyw i okno | |
| `settings.appearance.theme` | Motyw | Motyw | |
| `settings.appearance.theme.system` | Jak Windows | Jak Windows | |
| `settings.appearance.theme.light` | Jasny | Jasny | |
| `settings.appearance.theme.dark` | Ciemny | Ciemny | |
| `settings.appearance.large-text` | Duży tekst | Duży tekst | |
| `settings.appearance.large-text-about` | Wszystkie napisy większe o 15% | Wszystkie napisy są o 15% większe. | |
| `settings.appearance.on-top` | Zawsze na wierzchu | Zawsze na wierzchu | |
| `settings.appearance.on-top-about` | Okno nie chowa się pod grą | Okno WalkLevel nie chowa się pod grą. | |
| `settings.appearance.on-top-error` | (tylko log) | Nie udało się ustawić okna na wierzchu. | Komunikat, gdy Windows odmówi. |
| `settings.appearance.button` | Przycisk na ekranie | Przycisk na ekranie | |
| `settings.appearance.button-about` | Klik włącza i wyłącza sterowanie, prawy przycisk otwiera okno | Mały przycisk nad grą. Kliknięcie włącza i wyłącza sterowanie, prawy przycisk myszy otwiera okno WalkLevel. | |
| `settings.appearance.person-switch` | Zmiana osoby na pasku | Zmiana osoby na pasku | |
| `settings.appearance.person-switch-about` | Awatar z listą osób (przy jednej osobie i tak go nie ma) | Awatar na górnym pasku otwiera listę osób. Widać go, gdy osób jest więcej niż jedna. | |

### 16.1. Przycisk na ekranie (dymek nad grą)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `bubble.window-title` | WalkLevel - sterowanie | WalkLevel · sterowanie | |
| `bubble.aria` | Sterowanie w grze: {stan} | Sterowanie: {stan} | `{stan}` = włączone / wyłączone. |
| `bubble.hint` | Sterowanie: {stan}\nKliknij - {wyłącz/włącz}\nPrawy przycisk - okno Bieżni\nPrzeciągnij - przesuń | Sterowanie {stan}\nKliknij, żeby {akcja}\nPrawy przycisk otwiera okno WalkLevel\nPrzeciągnij, żeby przesunąć | Usunięta stara nazwa „okno Bieżni”. |
| `bubble.state.on` | włączone | włączone | |
| `bubble.state.off` | wyłączone | wyłączone | |

## 17. Ustawienia > Dane i kopia, eksport i import

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.data.title` | Kopia danych | Kopia danych | |
| `settings.data.about` | Przenieś osoby, profile gier i wyniki na inny komputer albo zrób kopię. | Zapisz osoby, profile gier i wyniki do pliku, żeby mieć kopię albo przenieść je na inny komputer. | |
| `settings.data.export` | Eksportuj… | Zapisz kopię… | Prostsze słowa. |
| `settings.data.import` | Importuj… | Wczytaj kopię… | |
| `settings.data.restore` | Przywróć dane sprzed ostatniego importu | Przywróć dane sprzed ostatniego wczytania kopii | Przycisk z przytrzymaniem. |
| `settings.data.folder` | Folder danych | Otwórz folder danych | |
| `settings.data.folder-hint` | Osoby, profile, historia i ustawienia na tym komputerze | Tu WalkLevel trzyma osoby, profile, historię i ustawienia. | |

### 17.1. Zapis kopii (eksport)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `backup.export.title` | Eksport danych | Zapis kopii danych | |
| `backup.export.people` | Osoby i profile gier | Osoby i profile gier | |
| `backup.export.selected-profiles` | {liczba} z {razem} profili gier | {liczba} z {razem} profili gier | |
| `backup.export.what` | Co zapisać | Co zapisać | |
| `backup.export.settings` | Ustawienia i profile gier / tryby, klawisze, skoki pada, prędkości, ikony, kolory | Ustawienia i profile gier / tryby, klawisze, stopnie pada, prędkości, ikony, kolory | |
| `backup.export.results` | Wyniki / historia kroków: sesje, kroki, dystans, czas | Wyniki / historia kroków: sesje, kroki, dystans, czas | |
| `backup.export.logs` | Logi / dziennik aplikacji i Bluetooth - do zgłoszenia problemu | Dziennik / zapis działania aplikacji i Bluetooth, przydaje się przy zgłoszeniu problemu | |
| `backup.export.range` | Zakres wyników | Zakres wyników | |
| `backup.export.range.all` | Wszystko | Wszystko | |
| `backup.export.range.year` | Rok | Ostatni rok | |
| `backup.export.range.30` | 30 dni | Ostatnie 30 dni | |
| `backup.export.summary` | Plik: {liczba} os., {profile} profili gier, {sesje} sesji | W pliku: {liczba} {liczba, plural, one {osoba} few {osoby} many {osób} other {osoby}}, {profile} {profile, plural, one {profil gry} few {profile gier} many {profili gier} other {profile gier}}, {sesje} {sesje, plural, one {sesja} few {sesje} many {sesji} other {sesje}} | Bez skrótu „os.”, z odmianą. |
| `backup.export.save` | Zapisz plik kopii… | Zapisz plik kopii… | |
| `backup.export.file-description` | Plik .bieznia to archiwum ZIP z danymi w JSON - można je otworzyć i sprawdzić. | Plik kopii możesz otworzyć jak zwykłe archiwum ZIP i sprawdzić, co jest w środku. | Patrz uwaga o rozszerzeniu niżej. |
| `backup.export.dialog` | Zapisz kopię danych | Zapisz kopię danych | Tytuł okna systemowego. |
| `backup.filter` | Kopia Bieżni (*.bieznia) | Kopia WalkLevel (*.walklevel, *.bieznia) | Stara nazwa. Decyzja dla Damiana: nowe pliki z rozszerzeniem `.walklevel`, wczytywanie obu. Jeśli rozszerzenie zostaje, filtr „Kopia WalkLevel (*.bieznia)”. |
| `backup.export.done` | Zapisano: {liczba} os., {profile} profili, {sesje} sesji. | Zapisano kopię: {liczba} {liczba, plural, one {osoba} few {osoby} many {osób} other {osoby}}, {profile} {profile, plural, one {profil gry} few {profile gier} many {profili gier} other {profile gier}}, {sesje} {sesje, plural, one {sesja} few {sesje} many {sesji} other {sesje}}. | |
| `backup.error.no-person` | Zaznacz co najmniej jedną osobę. | Zaznacz co najmniej jedną osobę. | |
| `backup.error.no-content` | Zaznacz, co zapisać: ustawienia, wyniki albo logi. | Zaznacz, co zapisać: ustawienia, wyniki albo dziennik. | |

### 17.2. Wczytanie kopii (import)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `backup.import.dialog` | Wybierz kopię danych | Wybierz plik kopii | |
| `backup.import.title` | Import danych | Wczytanie kopii danych | |
| `backup.import.file` | Plik | Plik | |
| `backup.import.file-about` | z wersji {wersja} · {liczba} os. · {profile} profili · {sesje} sesji | z wersji {wersja} · {liczba} {liczba, plural, one {osoba} few {osoby} many {osób} other {osoby}} · {profile} {profile, plural, one {profil gry} few {profile gier} many {profili gier} other {profile gier}} · {sesje} {sesje, plural, one {sesja} few {sesje} many {sesji} other {sesje}} | |
| `backup.import.what` | Co zaimportować | Co wczytać | |
| `backup.import.person-exists` | już jest na tym komputerze | już jest na tym komputerze | |
| `backup.import.person-new` | nowa osoba | nowa osoba | |
| `backup.import.person-about` | {stan} · {profile} prof. · {sesje} sesji | {stan} · {profile} {profile, plural, one {profil} few {profile} many {profili} other {profile}} · {sesje} {sesje, plural, one {sesja} few {sesje} many {sesji} other {sesje}} | |
| `backup.import.settings` | Ustawienia i profile gier / tryby, klawisze, prędkości, ikony, kolory | Ustawienia i profile gier / tryby, klawisze, prędkości, ikony, kolory | |
| `backup.import.results` | Wyniki / historia kroków | Wyniki / historia kroków | |
| `backup.import.conflict` | {osoba} już jest | Osoba {osoba} już jest na tym komputerze | |
| `backup.import.conflict-aria` | Konflikt osoby | Co zrobić z osobą {osoba} | |
| `backup.import.merge` | Połącz | Połącz | |
| `backup.import.as-new` | Dodaj jako nową | Dodaj jako nową osobę | |
| `backup.import.merge-about` | Połącz: wyniki się dodają (bez dublowania tych samych sesji), profile o tej samej nazwie dostają ustawienia z pliku, nowe profile dochodzą. | Połącz: wyniki z pliku się dodadzą (te same sesje nie powtórzą się), profile o tej samej nazwie dostaną ustawienia z pliku, a nowe profile dojdą. | |
| `backup.import.keep` | Zachowaj moje ustawienia profili / Z pliku weź tylko nowe profile i wyniki | Zachowaj moje ustawienia profili / Z pliku weź tylko nowe profile i wyniki | |
| `backup.import.load` | Importuj | Wczytaj | |
| `backup.import.backup-before` | Przed importem aplikacja robi kopię obecnych danych - można ją przywrócić w Ustawieniach. | Przed wczytaniem WalkLevel zapisze kopię obecnych danych. Przywrócisz ją w Ustawienia > Dane i kopia. | |
| `backup.import.done` | Zaimportowano: nowe osoby {liczba}, połączone {razem}, profile +{profile}, sesje +{sesje}. | Wczytano kopię. Nowe osoby: {liczba}, połączone: {razem}, nowe profile: {profile}, nowe sesje: {sesje}. | |
| `backup.import.error` | Import nie powiódł się: {szczegoly} | Nie udało się wczytać kopii. {powod} | `{powod}` z `backup.error.*`. Dane na komputerze zostają bez zmian (sprawdzić w kodzie). |
| `backup.import.restored` | Przywrócono dane sprzed importu. | Przywrócono dane sprzed wczytania kopii. | |
| `backup.error.no-file` | Plik nie istnieje albo jest za duży. | Tego pliku nie ma albo jest za duży na kopię WalkLevel. | |
| `backup.error.unknown-files` | To nie jest plik kopii Bieżni (nieznane pliki w środku). | To nie jest plik kopii WalkLevel. | Stara nazwa usunięta. |
| `backup.error.not-backup` | To nie jest plik kopii Bieżni. | To nie jest plik kopii WalkLevel. | |
| `backup.error.newer` | Plik pochodzi z nowszej wersji aplikacji - zaktualizuj Bieżnię. | Ta kopia pochodzi z nowszej wersji WalkLevel. Zaktualizuj aplikację i spróbuj ponownie. | |
| `backup.error.corrupt` | Plik kopii jest uszkodzony. | Plik kopii jest uszkodzony. Spróbuj innej kopii. | |
| `backup.duplicate-name` | {nazwa} {liczba} | {nazwa} {liczba} | Gdy nazwa osoby albo profilu się powtarza. |

## 18. Ustawienia > Pomoc i diagnostyka

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.help.title` | Diagnostyka | Pomoc | |
| `settings.help.report` | Zgłoś problem… | Zgłoś problem… | |
| `settings.help.bt-logs` | Szczegółowe logi Bluetooth | Szczegółowy dziennik Bluetooth | |
| `settings.help.bt-logs-about` | Rozmowa z bieżnią w logach - pomaga naprawić połączenie. Bez klawiszy i danych z gier. | Zapisuje dokładnie, co aplikacja wymienia z bieżnią. Włącz, gdy połączenie sprawia kłopoty, i wyślij zgłoszenie. Klawisze i dane z gier nie są zapisywane. | |
| `settings.help.recording` | Nagrywaj przejścia | Nagrywaj odczyty z bieżni | Funkcja dla autora. Rozważyć ukrycie w wersji instalowanej. |
| `settings.help.recording-about` | Odczyty trafiają do folderu nagrania | Zapisuje prędkość i kroki do pliku w folderze nagrania. Potrzebne tylko na prośbę autora. | |
| `settings.help.log` | Dziennik | Dziennik zdarzeń | |
| `settings.help.logs-folder` | Folder logów | Otwórz folder dziennika | |
| `settings.help.updates-title` | Aktualizacje i o aplikacji | Aktualizacje i informacje | |
| `settings.help.check` | Sprawdź aktualizacje | Sprawdź aktualizacje | |

### 18.1. Aktualizacje (`aktualizacje.py` i pasek)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `update.checking` | Sprawdzam aktualizacje… | Sprawdzam aktualizacje… | |
| `update.downloading` | Pobieram {nowa_wersja}: {procent}% | Pobieram wersję {nowa_wersja}: {procent}% | |
| `update.available-short` | Dostępna wersja {nowa_wersja} | Dostępna wersja {nowa_wersja} | Pod nazwą na pasku. |
| `update.available` | Dostępna nowa wersja {nowa_wersja} - kliknij Aktualizuj. | Jest nowa wersja {nowa_wersja}. Kliknij Aktualizuj na górnym pasku. | Ikona pobierania ma podpis „Aktualizuj”. |
| `update.latest-short` | Masz najnowszą wersję | Masz najnowszą wersję | |
| `update.latest` | Masz najnowszą wersję ({wersja}). | Masz najnowszą wersję ({wersja}). | |
| `update.failed-short` | Aktualizacja nieudana | Aktualizacja się nie udała | Pod nazwą na pasku; pełny powód w Ustawienia > Pomoc i diagnostyka. |
| `update.installing` | Instaluję {nowa_wersja} - uruchomię się ponownie | Instaluję wersję {nowa_wersja}. WalkLevel za chwilę uruchomi się ponownie. | |
| `update.installer-error` | Nie udało się uruchomić instalatora | Nie udało się uruchomić instalatora. Pobierz go ze strony autora. | |
| `update.reason.address` | Nieoczekiwany adres pobierania - przerwano dla bezpieczeństwa. | Pobieranie przerwane dla bezpieczeństwa (nieznany adres). | |
| `update.reason.number` | Wydanie na GitHubie nie ma poprawnego numeru wersji. | Nowa wersja jest źle opisana na serwerze. Spróbuj później. | |
| `update.reason.checksum-missing` | Wydanie nie ma sumy kontrolnej - nie instaluję. | Nowej wersji nie da się sprawdzić, więc nie zostanie zainstalowana. Spróbuj później. | |
| `update.reason.no-installer` | Wydanie nie zawiera instalatora. | Nowa wersja nie ma jeszcze instalatora. Spróbuj później. | |
| `update.reason.no-releases` | Na GitHubie nie ma jeszcze żadnego wydania. | Brak wersji do pobrania. | |
| `update.reason.code` | GitHub odpowiedział błędem {kod} - spróbuj później. | Serwer aktualizacji nie odpowiada poprawnie. Spróbuj później. (kod {kod}) | |
| `update.reason.internet` | Nie udało się sprawdzić aktualizacji - sprawdź internet. | Nie udało się sprawdzić aktualizacji. Sprawdź połączenie z internetem. | |
| `update.reason.response` | Nieoczekiwana odpowiedź GitHuba. | Serwer aktualizacji odpowiedział niezrozumiale. Spróbuj później. | |
| `update.reason.too-large` | Plik aktualizacji jest większy niż zapowiadany - przerwano. | Pobrany plik się nie zgadza, więc został odrzucony. Spróbuj ponownie. | Oba przypadki tym samym tekstem. |
| `update.reason.checksum` | Suma kontrolna się nie zgadza - plik odrzucony. | Pobrany plik się nie zgadza, więc został odrzucony. Spróbuj ponownie. | |
| `update.reason.interrupted` | Pobieranie przerwane - spróbuj ponownie. | Pobieranie zostało przerwane. Spróbuj ponownie. | |
| `update.reason.system` | Aktualizacja działa tylko na Windows. | Aktualizacja działa tylko w Windows. | |
| `update.reason.signature-missing` | (nowy) | Nowa wersja nie ma podpisu autora, więc nie zostanie zainstalowana. Spróbuj później. | Od 0.6.4: wydanie bez pliku `.sig` obok instalatora. |
| `update.reason.signature-invalid` | (nowy) | Podpis nowej wersji się nie zgadza, więc nie zostanie zainstalowana. Zgłoś to w Ustawienia > Pomoc i diagnostyka. | Od 0.6.4: podpis innym kluczem, innego pliku albo innej wersji. |
| `update.updated` | (tylko log: Zaktualizowano z {wersja} do {nowa_wersja}) | Zaktualizowano WalkLevel do wersji {nowa_wersja}. | Komunikat po pierwszym uruchomieniu nowej wersji. |

### 18.2. Dziennik zdarzeń

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `log.title` | Dziennik | Dziennik zdarzeń | |
| `log.about` | Gdy coś nie działa: zapisz raport diagnostyczny i wyślij plik z folderu logs. | Gdy coś nie działa, najprościej użyć Ustawienia > Pomoc i diagnostyka > Zgłoś problem. Raport diagnostyczny pomaga, gdy bieżnia się nie łączy. | Zamiast „wyślij plik z folderu logs” (nie wiadomo, dokąd). |
| `log.aria` | Dziennik zdarzeń | Dziennik zdarzeń | |
| `log.folder` | Otwórz folder logów | Otwórz folder dziennika | |
| `log.report` | Zapisz raport diagnostyczny | Zapisz raport diagnostyczny | |
| `log.report-busy` | Zbieram raport (ok. 30 s)… | Zbieram raport, to potrwa ok. 30 s… | |
| `log.report-ready` | Raport: Raport gotowy | Raport zapisany. Dołączy się sam do następnego zgłoszenia. | Dziś „Raport: Raport gotowy” (zdublowane słowo). |
| `log.report-error` | Raport: Raport diagnostyczny nie powiódł się | Nie udało się zebrać raportu. Sprawdź, czy Bluetooth jest włączony. | |
| `log.report-no-treadmill` | (treść raportu: Nie znaleziono bieżni - brak połączenia do zbadania.) | Raport nie znalazł bieżni. Włącz ją i zamknij jej aplikację w telefonie. | Ostatni wiersz raportu widoczny jako stan. |

### 18.3. Zgłoś problem (`app.py`, `zgloszenia.py`)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `report.title` | Zgłoś problem | Zgłoś problem | |
| `report.intro` | Opisz, co się stało. Razem z opisem trafią logi, żeby autor mógł szybko znaleźć przyczynę. | Opisz, co się stało. Razem z opisem wyślemy dziennik aplikacji, żeby autor szybciej znalazł przyczynę. | „wyślemy” jest bez rodzaju. |
| `report.about-label` | Co się stało? | Co się stało? | |
| `report.about-example` | Np. bieżnia rozłącza się po kilku minutach albo postać nie biegnie w grze. | Np. bieżnia rozłącza się po kilku minutach albo postać nie biegnie w grze. | |
| `report.about-aria` | Opis problemu | Opis problemu | |
| `report.error.empty` | Opisz, co się stało - wystarczy jedno zdanie. | Opisz, co się stało. Wystarczy jedno zdanie. | Pod polem. |
| `report.error.too-short` | Opis jest za krótki - dopisz jeszcze {liczba} {znak/znaki/znaków}, np. co poszło nie tak. | Opis jest za krótki. Dopisz jeszcze {liczba} {liczba, plural, one {znak} few {znaki} many {znaków} other {znaki}}, np. co poszło nie tak. | |
| `report.contact-label` | Kontakt (opcjonalnie) | Kontakt (opcjonalnie) | |
| `report.contact-example` | Np. nick na Discordzie albo e-mail | Np. nick na Discordzie albo e-mail | |
| `report.contact-aria` | Kontakt | Kontakt | |
| `report.period-label` | Logi z okresu | Kiedy był problem | |
| `report.period-aria` | Okres logów w zgłoszeniu | Z jakiego okresu dołączyć dziennik | |
| `report.period.1h` | 1 godzina | W ciągu godziny | |
| `report.period.6h` | 6 godzin | W ciągu 6 godzin | |
| `report.period.24h` | 24 godziny | W ciągu doby | |
| `report.period.7d` | 7 dni | W ciągu tygodnia | |
| `report.period-about` | Wybierz, kiedy wystąpił problem. Paczka ma najwyżej 2 MB - przy dłuższym okresie i dużych logach trafia do niej najnowsza część. | Paczka ma najwyżej 2 MB. Przy dłuższym okresie trafi do niej najnowsza część dziennika. | |
| `report.included-title` | Co zostanie dołączone | Co zostanie dołączone | |
| `report.included-1` | - logi aplikacji i Bluetooth z wybranego okresu i ich podsumowanie, | dziennik aplikacji i Bluetooth z wybranego okresu, | Lista punktowana w HTML zamiast myślników w tekście. |
| `report.included-2` | - ostatni raport diagnostyczny, jeśli go zapisano, | ostatni raport diagnostyczny, jeśli jest, | |
| `report.included-3` | - wersja aplikacji i Windows, ustawienia (progi, wybrana bieżnia). | wersja aplikacji i Windows, ustawienia sterowania i model bieżni. | |
| `report.not-included` | Bez haseł, plików z komputera, wciśniętych klawiszy i historii kroków. Ścieżki z nazwą użytkownika Windows i adresy innych urządzeń Bluetooth są usuwane. | Nie dołączamy haseł, plików z komputera, naciśniętych klawiszy ani historii kroków. Nazwa użytkownika Windows i adresy innych urządzeń Bluetooth są usuwane. | |
| `report.route` | Zgłoszenie idzie przez serwer bieznia.damnit-live.pl prosto na skrzynkę autora; serwer nie zachowuje treści ani paczki. | Zgłoszenie trafia przez serwer {serwer} prosto na skrzynkę autora. Serwer niczego nie przechowuje. | Adres serwera jako zmienna (konfiguracja). |
| `report.send` | Wyślij zgłoszenie | Wyślij zgłoszenie | |
| `report.prepare-email` | Przygotuj e-mail z logami | Przygotuj e-mail ze zgłoszeniem | Gdy brak serwera zgłoszeń. |
| `report.save` | Zapisz paczkę na dysk | Zapisz paczkę na dysk | |
| `report.save-hint` | Paczka z logami do wysłania samodzielnie, np. e-mailem | Zapisuje paczkę z dziennikiem do pliku, żeby wysłać ją samodzielnie, np. e-mailem. | |
| `report.preparing` | Przygotowuję paczkę z logami… | Przygotowuję zgłoszenie… | |
| `report.sent` | Wysłano zgłoszenie nr {numer} - dziękuję! Autor dostał opis i logi. | Wysłano zgłoszenie nr {numer}. Dziękujemy, autor dostał opis i dziennik. | Bez wykrzyknika. Bez numeru: „Wysłano zgłoszenie. Dziękujemy, autor dostał opis i dziennik.” |
| `report.email-ready` | Gotowe: otworzył się e-mail do autora i folder z paczką {plik}. Przeciągnij plik do wiadomości i wyślij. | Otworzył się e-mail do autora i folder z paczką {plik}. Przeciągnij plik do wiadomości i wyślij ją. | |
| `report.saved` | Zapisano paczkę {plik} (folder dane/zgloszenia otworzył się obok). Możesz ją wysłać e-mailem na {email_autora}. | Zapisano paczkę {plik}. Folder z nią otworzył się obok. Wyślij ją e-mailem na {email_autora}. | |
| `report.no-description` | (bez opisu) | (bez opisu) | Treść zgłoszenia, gdy zapis paczki bez opisu. |
| `report.error.package` | Nie udało się przygotować paczki: {szczegoly} | Nie udało się przygotować zgłoszenia. Spróbuj ponownie. ({szczegoly}) | |
| `report.error.too-large` | Paczka z logami jest za duża - usuń stare logi i spróbuj ponownie. | Paczka jest za duża. Wybierz krótszy okres w polu Kiedy był problem i spróbuj ponownie. | Gracz nie wie, jak „usunąć stare logi”. |
| `report.error.address` | Adres zgłoszeń musi zaczynać się od https:// | Adres serwera zgłoszeń w konfiguracji jest błędny. | Błąd konfiguracji, rzadki. |
| `report.error.rejected` | Serwer odrzucił zgłoszenie (kod {kod}). | Serwer nie przyjął zgłoszenia. Zapisz paczkę na dysk i wyślij ją e-mailem. (kod {kod}) | |
| `report.error.too-large-server` | Paczka jest za duża dla serwera - zapisz ją na dysk. | Paczka jest za duża, żeby ją wysłać. Zapisz ją na dysk i wyślij e-mailem. | |
| `report.error.limit` | Za dużo zgłoszeń naraz - spróbuj za godzinę albo zapisz paczkę. | Wysłano już dużo zgłoszeń. Spróbuj za godzinę albo zapisz paczkę na dysk. | |
| `report.error.mail` | Serwer nie wysłał teraz maila. Zapisz paczkę na dysk i wyślij ją e-mailem na {email_autora}. | Serwer nie mógł teraz wysłać zgłoszenia. Zapisz paczkę na dysk i wyślij ją e-mailem na {email_autora}. | |
| `report.error.internet` | Nie udało się wysłać - sprawdź internet albo zapisz paczkę. | Nie udało się wysłać zgłoszenia. Sprawdź połączenie z internetem albo zapisz paczkę na dysk. | |
| `report.email.subject` | {app} {wersja} - zgłoszenie problemu | WalkLevel {wersja}: zgłoszenie problemu | |
| `report.email.body` | {opis}\n\nPaczka z logami do dołączenia: {plik}\n(folder otworzył się obok - przeciągnij plik do tej wiadomości) | {opis}\n\nPaczka do dołączenia: {plik}\nFolder z paczką otworzył się obok. Przeciągnij plik do tej wiadomości. | |

## 19. Kreator osoby i edycja osoby

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `wizard.step` | Krok {liczba} z 3 | Krok {liczba} z 3 | |
| `wizard.back` | Wstecz | Wstecz | |
| `wizard.cancel` | Anuluj | Anuluj | |
| `wizard.next` | Dalej | Dalej | |
| `wizard.done` | Gotowe | Gotowe | |
| `wizard.name.title-migration` | WalkLevel ma teraz osoby | WalkLevel ma teraz osoby | Po aktualizacji z bardzo starej wersji (0.2). |
| `wizard.name.about-migration` | Każda osoba ma swoje profile gier i kroki. Nazwij siebie - Twoje dotychczasowe ustawienia trafią do tej osoby. | Każda osoba ma własne profile gier i kroki. Wpisz swoją nazwę, a dotychczasowe ustawienia trafią do Twojej osoby. | |
| `wizard.name.title` | Jak się nazywasz? | Jak się nazywasz? | |
| `wizard.name.about` | Nazwa osoby na tej bieżni. Wylosowaliśmy jedną - możesz losować dalej albo wpisać swoją. | Ta nazwa będzie widoczna w aplikacji. Jest wylosowana: losuj dalej albo wpisz własną. | Bez „wylosowaliśmy”. |
| `wizard.name.field` | Nazwa osoby | Nazwa osoby | |
| `wizard.name.random` | Losuj inną nazwę | Losuj inną nazwę | |
| `wizard.name.suggestions` | Albo jedna z tych: | Albo jedna z tych: | |
| `wizard.name.color` | Kolor osoby | Kolor osoby | |
| `wizard.name.default` | Gracz | Gracz | Gdy pole puste. |
| `wizard.game.title` | Pierwszy profil gry | Pierwszy profil gry | |
| `wizard.game.about` | Profil to ustawienia sterowania dla jednej gry. Kolejne dodasz kiedy chcesz. | Profil gry to ustawienia sterowania dla jednej gry. Kolejne dodasz w dowolnej chwili. | |
| `wizard.game.browse` | Wskaż folder gry / Nazwa, ikona i kolor wezmą się z pliku gry | Wskaż folder gry / Nazwę, ikonę i kolor WalkLevel weźmie z pliku gry | |
| `wizard.game.change` | Zmień | Zmień | |
| `wizard.game.name` | Nazwa profilu - wpisz dowolną | Nazwa profilu, dowolna | Placeholder. |
| `wizard.game.name-aria` | Nazwa profilu gry | Nazwa profilu gry | |
| `wizard.game.color-from-icon` | Kolor {kolor} dobrany z ikony. Przycisk Kolor otwiera 20 kolorów. | Kolor {kolor} jest z ikony gry. Inny wybierzesz przyciskiem Kolor. | |
| `wizard.game.keep` | Zostaw moje obecne ustawienia / Profil Domyślny z dotychczasowymi ustawieniami | Zostaw moje obecne ustawienia / Profil Domyślny z dotychczasowymi ustawieniami | Migracja. |
| `wizard.game.default` | Profil Domyślny / Dla dowolnej gry - nazwę i ikonę zmienisz później | Profil Domyślny / Dla dowolnej gry. Nazwę i ikonę zmienisz później. | |
| `wizard.game.copy` | Skopiuj moje profile gier | Skopiuj moje profile gier | |
| `wizard.game.copy-from` | Skopiuj profile gier: {osoba} | Skopiuj profile gier osoby {osoba} | |
| `wizard.game.copy-about` | Z ikonami i ustawieniami. Historia kroków nowej osoby zaczyna się od zera. | Z ikonami i ustawieniami. Historia kroków nowej osoby zacznie się od zera. | |
| `wizard.game.no-file` | Nie znalazłem pliku gry w tym miejscu. | Nie ma pliku gry w tym folderze. Wskaż folder z plikiem .exe gry. | |
| `wizard.mode.title` | Jak sterujesz? | Jak chcesz sterować? | |
| `wizard.mode.about` | Dla profilu {profil}. Wszystko zmienisz później w Ustawieniach. | Dla profilu {profil}. Zmienisz to w Ustawienia > Gry i sterowanie. | |
| `wizard.mode.keys` | Klawisze / Trzymasz W - taśma przyspiesza, puszczasz - zwalnia | Klawisze / Trzymasz W, a taśma przyspiesza. Puszczasz, a zwalnia. | |
| `wizard.mode.pad` | Pad / Wychylenie gałki ustawia prędkość taśmy skokami | Pad / Wychylenie gałki ustawia prędkość taśmy w kilku stopniach. | |
| `wizard.mode.walking` | Chodzenie / Chodzisz po bieżni - gra dostaje W, szybciej W + Shift | Chodzenie / Chodzisz po bieżni, a postać idzie w grze. Gra dostaje W, przy szybszym tempie W + Shift. | |
| `wizard.mode.training` | – | Trening / Cztery stałe tempa bez gry. Poziom wybierasz kliknięciem albo F7 i F6. | Nowy (26.11): w 0.5 tryb Trening nie był do wyboru w kreatorze. |
| `wizard.mode.selected` | {tryb} (wybrane) | {tryb}, wybrany | Dostępność. |
| `person.edit.title` | Edytuj osobę | Edytuj osobę | |
| `person.edit.name` | Nazwa | Nazwa | |
| `person.edit.color` | Kolor osoby | Kolor osoby | |
| `person.edit.remove-about` | Usunięcie osoby usuwa jej profile gier. Jej wyniki zostają w historii jako „Usunięte osoby”. | Usunięcie osoby usuwa jej profile gier. Jej wyniki zostaną w historii pod nazwą „Usunięte osoby”. | |
| `person.edit.remove` | Usuń osobę | Usuń osobę | Przycisk z przytrzymaniem. |
| `person.removed` | Usunięte osoby | Usunięte osoby | Nazwa w historii. |

## 20. Historia kroków

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `history.title` | Historia kroków | Historia kroków | |
| `history.no-person` | Historia pojawi się po utworzeniu pierwszej osoby. | Historia pojawi się, gdy dodasz pierwszą osobę. | |
| `history.unavailable` | (tylko log: Historia kroków niedostępna) | Historia kroków jest chwilowo niedostępna. Uruchom WalkLevel ponownie. Jeśli to nie pomoże, zgłoś problem. | Baza zablokowana albo uszkodzona. Dziś gracz nic nie widzi, a sesje się nie zapisują. |
| `history.whose` | Czyja historia | Czyja historia | |
| `history.whose.mine` | Moja | Moja | |
| `history.whose.everyone` | Wszyscy | Wszystkie osoby | |
| `history.range` | Zakres | Zakres | |
| `history.range.today` | Dziś | Dziś | |
| `history.range.7` | 7 dni | Ten tydzień | 0.6.2: tydzień od poniedziałku (kalendarzowy, strefa komputera). |
| `history.range.30` | 30 dni | Ten miesiąc | 0.6.2: od 1. dnia miesiąca. |
| `history.range.all` | Wszystko | Wszystko | |
| `history.totals.steps` | Kroki | Kroki | |
| `history.totals.distance` | Dystans | Dystans | |
| `history.totals.time` | Czas ruchu | Czas ruchu | |
| `history.totals.average` | Średnio | Średnie tempo | |
| `history.chart.day` | Kroki w ciągu dnia | Kroki w ciągu dnia | |
| `history.chart.days` | Kroki dziennie | Kroki dziennie | |
| `history.chart.thousands` | {liczba} tys. | {liczba} tys. | Oś wykresu. |
| `history.chart.today` | dziś | dziś | |
| `history.empty` | Brak kroków w tym okresie. Wejdź na bieżnię - wyniki pojawią się tu same. | Brak kroków w tym okresie. Wejdź na bieżnię, a wyniki pojawią się tu same. | |
| `history.breakdown.people` | Osoby | Osoby | |
| `history.breakdown.profiles` | Profile gier | Profile gier | |
| `history.breakdown.row` | {kroki} kroków / {km} km · {czas} · {procent}% | {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} / {km} km · {czas} · {procent}% | |
| `history.sessions.title` | Ostatnie sesje | Ostatnie sesje | |
| `history.sessions.today` | Dziś | Dziś | |
| `history.sessions.yesterday` | Wczoraj | Wczoraj | |
| `history.sessions.row` | {dzien} {godzina} · {osoba} · {profil} / {kroki} kroków · {czas} · {kmh} km/h | {dzien} {godzina} · {osoba} · {profil} / {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · {czas} · {kmh} km/h | |
| `history.sessions.aria` | Sesja {dzien} {godzina} - szczegóły | Sesja {dzien} {godzina}. Kliknij, żeby zobaczyć szczegóły. | |
| `history.sessions.empty` | (nowy) | Jeszcze nie ma sesji. Pierwsza zapisze się sama po kilku krokach na bieżni. | Pusta lista sesji. |
| `history.time.hours` | {godziny} h {minuty} min | {godziny} h {minuty} min | |
| `history.time.minutes` | {minuty} min | {minuty} min | |

### 20.1. Szczegóły sesji

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `session.title-aria` | Szczegóły sesji | Szczegóły sesji | |
| `session.title` | Sesja | Sesja | |
| `session.none` | Tej sesji już nie ma. | Tej sesji już nie ma. Mogła zostać usunięta. | |
| `session.when` | {data} · {godzina}-{godzina_koniec} | {data} · {godzina}–{godzina_koniec} | |
| `session.who` | {osoba} · {profil} | {osoba} · {profil} | |
| `session.steps` | Kroki | Kroki | |
| `session.distance` | Dystans | Dystans | |
| `session.time` | Czas ruchu | Czas ruchu | |
| `session.average` | Średnio | Średnie tempo | |
| `session.cadence` | Kroki/min | Kroki/min | |
| `session.chart` | Cała sesja | Cała sesja | |
| `session.source` | Skąd | Źródło | |
| `session.source.simulator` | Symulator bieżni | Symulator bieżni | |
| `session.source.treadmill` | Bieżnia | Bieżnia | Gdy model nieznany. |
| `session.source.firmware` | firmware {wersja_bt} | oprogramowanie bieżni {wersja_bt} | |
| `session.source.app` | aplikacja {wersja} | WalkLevel {wersja} | |
| `session.online.label` | Konto online: {stan} | Konto online: {stan} | |
| `session.online.hidden` | ukryta (tylko u Ciebie) | ukryta, widać ją tylko tutaj | |
| `session.online.sent` | na koncie | wysłana | |
| `session.online.pending` | czeka na wysyłkę | czeka na wysłanie | |
| `session.online.rejected` | (nowy) | serwer jej nie przyjął, WalkLevel spróbuje ponownie za dobę | Od 0.5.2 odrzucone sesje są ponawiane po dobie, ale gracz tego nie widzi. |
| `session.online.hide` | Ukryj online | Ukryj na koncie online | Podpowiedź ikony oka. |
| `session.online.show` | Ukryta online - kliknij, żeby pokazać | Ukryta na koncie online. Kliknij, żeby pokazać. | |
| `session.online.simulator` | Sesje z symulatora nie idą na konto online. | Sesje z symulatora nie trafiają na konto online. | |
| `session.remove.title` | Usuń | Usuń sesję | |
| `session.remove.about` | Usuwa sesję z historii na tym komputerze i z konta online. Tego nie da się cofnąć - przytrzymaj przycisk. | Sesja zniknie z historii na tym komputerze i z konta online. Tego nie da się cofnąć. Przytrzymaj przycisk, żeby usunąć. | Wariant bez konta: bez „i z konta online”. |
| `session.remove.button` | Usuń sesję | Usuń sesję | |
| `session.removed` | Sesja usunięta. | Usunięto sesję. | |

## 21. Poziomy i osiągnięcia

### 21.1. Ekran „Poziomy i osiągnięcia”

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `leveling.title` | Poziomy i osiągnięcia | Poziomy i osiągnięcia | |
| `leveling.heading` | POZIOM {poziom} | POZIOM {poziom} | |
| `leveling.xp` | {xp} / {xp_max} XP | {xp} / {xp_max} XP | |
| `leveling.to-next` | Jeszcze {km} km do poziomu {poziom} | Jeszcze {km} km do poziomu {poziom} | |
| `leveling.rank` | {ranga}: {opis_rangi} | {ranga}: {opis_rangi} | |
| `leveling.rank-aria` | Poziom {poziom}, ranga {ranga} | Poziom {poziom}, ranga {ranga} | |
| `leveling.rank-row` | Poziom {poziom} · {ranga} | Poziom {poziom} · {ranga} | |
| `leveling.achievements-title` | Osiągnięcia · {liczba} z {razem} | Osiągnięcia · {liczba} z {razem} | |
| `leveling.recent` | Ostatnio zdobyte | Ostatnio zdobyte | |
| `leveling.closest` | Najbliżej | Najbliżej zdobycia | |
| `leveling.remaining` | Pozostałe | Pozostałe | |
| `leveling.group-count` | {liczba} z {razem} | {liczba} z {razem} | |
| `leveling.no-achievements` | Jeszcze bez osiągnięć. | Jeszcze nie ma osiągnięć. Pierwsze wpadnie po 1 km na bieżni. | Pusty stan z podpowiedzią. |
| `leveling.show-all` | Pokaż wszystkie ({liczba}) | Pokaż wszystkie ({liczba}) | |
| `leveling.achievement.xp` | +{xp} XP | +{xp} XP | |
| `leveling.achievement.earned` | zdobyte {kiedy} | zdobyte {kiedy} | |
| `leveling.achievement.days-ago` | {dni} dni temu | {dni} {dni, plural, one {dzień} few {dni} many {dni} other {dni}} temu | Dla 1: „wczoraj”, dla 0: „dziś”. Powyżej 30 dni data „{data}”. |
| `leveling.achievement.aria` | {nazwa}: zdobyte/do zdobycia. {warunek} | {nazwa}: {stan}. {warunek} | |
| `leveling.achievement.to-earn` | do zdobycia | do zdobycia | |
| `leveling.progress.km` | {liczba} / {razem} KM | {liczba} / {razem} km | Jednostki małą literą; wersaliki przez CSS, jeśli styl tego wymaga. |
| `leveling.progress.steps` | {liczba} / {razem} KROKÓW | {liczba} / {razem} {razem, plural, one {krok} few {kroki} many {kroków} other {kroki}} | |
| `leveling.progress.days` | {liczba} / {razem} DNI | {liczba} / {razem} {razem, plural, one {dzień} few {dni} many {dni} other {dni}} | |
| `leveling.progress.games` | {liczba} / {razem} GRY | {liczba} / {razem} {razem, plural, one {gra} few {gry} many {gier} other {gry}} | Dziś zawsze „GRY”. |
| `leveling.simulator` | (nowy) | XP i osiągnięcia liczą się tylko z prawdziwej bieżni, bez symulatora. | Na dole ekranu. |

### 21.2. Szlak

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `trail.title` | Twój szlak | Twój szlak | |
| `trail.title-km` | Twój szlak · {km} km | Twój szlak · {km} km | |
| `trail.km` | {km} km | {km} km | |
| `trail.total` | przebyte łącznie · {liczba} z {razem} przystanków szlaku | przebyte łącznie · {liczba} z {razem} przystanków | |
| `trail.you-are-here` | TU JESTEŚ | TU JESTEŚ | |
| `trail.next` | następny przystanek za {km} km · ok. {dni} dni przy 5 km dziennie | następny przystanek za {km} km, to ok. {dni} {dni, plural, one {dzień} few {dni} many {dni} other {dni}} po 5 km dziennie | Odmiana. |

### 21.3. Powiadomienia (okienka w rogu ekranu)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `notification.window-title` | {tytul} - WalkLevel | {tytul} · WalkLevel | |
| `notification.aria` | Popup osiągnięcia | Powiadomienie o osiągnięciu | |
| `notification.achievement.kicker` | OSIĄGNIĘCIE · {rzadkosc} | OSIĄGNIĘCIE · {rzadkosc} | Wersaliki przez CSS. |
| `notification.achievement.line` | +{xp} XP  ·  {warunek} | +{xp} XP · {warunek} | Jedna spacja wokół kropki. |
| `notification.level-up.kicker` | AWANS · POZIOM {poziom} | AWANS · POZIOM {poziom} | |
| `notification.level-up.title` | Poziom {poziom} | Poziom {poziom} | Bez nowej rangi; z nową rangą tytułem jest `{ranga}`. |
| `notification.level-up.line` | Następny poziom za {km} km | Następny poziom za {km} km | |
| `notification.level-up.rank-line` | Nowa ranga · następny poziom za {km} km | Nowa ranga · następny poziom za {km} km | |
| `notification.many.kicker` | OSIĄGNIĘCIA | OSIĄGNIĘCIA | |
| `notification.many.title` | +{liczba} kolejnych | I {liczba} {liczba, plural, one {kolejne} few {kolejne} many {kolejnych} other {kolejne}} | „+1 kolejnych” było błędne. |
| `notification.many.line` | Wszystkie na liście osiągnięć | Wszystkie są w Poziomy i osiągnięcia. | Ścieżka do ekranu. |
| `notification.history.kicker` | Z TWOJEJ HISTORII | Z TWOJEJ HISTORII | Po pierwszym przeliczeniu historii. |
| `notification.history.title` | Poziom {poziom} · {ranga} | Poziom {poziom} · {ranga} | |
| `notification.history.line` | {liczba} {osiągnięcie/osiągnięcia/osiągnięć} · {km} km przebyte | {liczba} {liczba, plural, one {osiągnięcie} few {osiągnięcia} many {osiągnięć} other {osiągnięcia}} · {km} km za Tobą | |
| `notification.no-sound` | (tylko log) | bez tekstu | Brak dźwięku nie wymaga komunikatu. |

### 21.4. Rzadkość osiągnięć

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `rarity.common` | Pospolite | Pospolite | |
| `rarity.rare` | Rzadkie | Rzadkie | |
| `rarity.epic` | Epickie | Epickie | |
| `rarity.heroic` | Heroiczne | Heroiczne | |
| `rarity.legendary` | Legendarne | Legendarne | |

## 22. Konto online

### 22.1. Karta w Ustawienia > Konto i osoby

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `account.card.title` | Konto online · {osoba} (opcjonalne) | Konto online · {osoba} (opcjonalne) | |
| `account.card.about` | Bez konta wszystko działa na tym komputerze i nic nie jest wysyłane. Z kontem: wyniki online, znajomi, ranking i lista osób. Konto należy do jednej osoby - inne osoby mogą mieć swoje konta albo żadnego. | Bez konta wszystko działa na tym komputerze i nic nie jest wysyłane. Konto daje wyniki online, znajomych i ranking. Każda osoba może mieć własne konto albo żadnego. | |
| `account.card.sign-up` | Załóż konto | Załóż konto | |
| `account.card.sign-in` | Zaloguj się | Zaloguj się | |
| `account.card.open` | Znajomi, ranking i ustawienia konta | Znajomi, ranking i ustawienia konta | |
| `account.what-we-send.title` | Co trafia na serwer | Co trafia na serwer | |
| `account.what-we-send` | Na serwer trafia: e-mail, pseudonim i sesje jednej osoby z tego komputera (data, kroki, dystans, czas ruchu, model bieżni). Nie trafia: nazwy osób i gier, ustawienia, kolory, sesje z symulatora. Bez konta nic nie jest wysyłane. | Na serwer trafia: e-mail, pseudonim i sesje osoby, do której należy konto (data, kroki, dystans, czas ruchu, model bieżni, nazwa gry, jeśli jest pokazywana). Nie trafiają: nazwy osób, ustawienia, kolory i sesje z symulatora. | „nazwy gier” nie trafiają było nieaktualne od podziału na gry (0.5.0). Sprawdzić z regulaminem. |

### 22.2. Logowanie, rejestracja, hasło

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `account.sign-in.title` | Logowanie | Logowanie | |
| `account.sign-up.title` | Nowe konto | Nowe konto | |
| `account.reset.title` | Nie pamiętam hasła | Nie pamiętam hasła | |
| `account.confirm.title` | Potwierdź e-mail | Potwierdź e-mail | |
| `account.title-generic` | Konto | Konto | |
| `account.field.email` | E-mail | E-mail | |
| `account.field.password` | Hasło | Hasło | |
| `account.field.password-2` | Powtórz hasło | Powtórz hasło | |
| `account.field.nickname` | Pseudonim (widzą go znajomi) | Pseudonim (widzą go inni) | Widać go też w rankingu i na liście osób. |
| `account.field.code` | Kod zaproszenia | Kod zaproszenia | |
| `account.code-about` | Konta zakładamy na zaproszenie: kod dostaniesz od kogoś, kto już ma konto. | Konto założysz tylko z kodem zaproszenia. Kod da Ci ktoś, kto już ma konto. | |
| `account.new-person-about` | Konto będzie nową osobą w aplikacji (nazwa = pseudonim). | Konto będzie nową osobą w aplikacji, z nazwą taką jak pseudonim. | |
| `account.for-person` | Konto dla osoby: {osoba}. | Konto dla osoby {osoba}. | |
| `account.nickname-rules` | Pseudonim: 3-24 znaki - litery, cyfry, spacja, _, - i kropka. Nie wpisuj imienia i nazwiska. | Pseudonim: 3–24 znaki, litery, cyfry, spacja, podkreślnik, łącznik i kropka. Nie wpisuj imienia i nazwiska. | |
| `account.password-rules` | Hasło: co najmniej {liczba} znaków. | Hasło: co najmniej {liczba} {liczba, plural, one {znak} few {znaki} many {znaków} other {znaki}}. | |
| `account.remember` | Zapamiętaj logowanie | Zapamiętaj logowanie | |
| `account.remember-about` | Hasła nie zapisujemy - tylko bezpieczny token w Windows | Hasło nie jest zapisywane. Windows przechowuje tylko klucz logowania. | Bez słowa „token”. |
| `account.terms-consent` | Akceptuję regulamin i politykę prywatności | Akceptuję regulamin i politykę prywatności | |
| `account.terms-version` | Wersja z {data} | Wersja z {data} | |
| `account.terms-read` | Przeczytaj regulamin i politykę prywatności | Przeczytaj regulamin i politykę prywatności | |
| `account.button.sign-in` | Zaloguj się | Zaloguj się | |
| `account.button.sign-up` | Załóż konto | Załóż konto | |
| `account.busy.sign-in` | Loguję… | Loguję… | |
| `account.busy.signing-up` | Zakładam konto… | Zakładam konto… | |
| `account.busy.sending` | Wysyłam… | Wysyłam… | |
| `account.link.forgot-password` | Nie pamiętam hasła | Nie pamiętam hasła | |
| `account.link.sign-up` | Załóż konto | Nie masz konta? Załóż je | |
| `account.link.have-account` | Mam już konto - zaloguj się | Masz już konto? Zaloguj się | |
| `account.link.to-sign-in` | Wróć do logowania | Wróć do logowania | |
| `account.link.go` | Przejdź do logowania | Przejdź do logowania | |
| `account.sign-up.done` | Konto założone. Kliknij link w e-mailu, który właśnie wysłaliśmy (sprawdź też spam), a potem zaloguj się. Bez potwierdzenia funkcje online są zablokowane. | Konto założone. Otwórz e-mail od WalkLevel i kliknij link potwierdzający (sprawdź też spam). Do tego czasu funkcje online nie działają. | |
| `account.reset.about` | Wyślemy na Twój adres link do ustawienia nowego hasła (ważny 30 minut). Po zmianie hasła zalogujesz się od nowa na każdym komputerze. | Na Twój adres przyjdzie link do ustawienia nowego hasła. Link działa 30 minut. Po zmianie hasła trzeba zalogować się ponownie na każdym komputerze. | |
| `account.reset.send` | Wyślij link | Wyślij link | |
| `account.reset.sent` | Jeśli konto z tym adresem istnieje, wysłaliśmy wiadomość z linkiem. Sprawdź też spam. | Jeśli konto z tym adresem istnieje, przyjdzie na nie e-mail z linkiem. Sprawdź też spam. | |
| `account.error.passwords-differ` | Hasła różnią się. | Hasła się różnią. Wpisz to samo hasło w obu polach. | |
| `account.error.terms` | Zaakceptuj regulamin, żeby założyć konto. | Zaznacz akceptację regulaminu, żeby założyć konto. | |
| `account.signed-in` | Zalogowano jako {pseudonim}. | Zalogowano jako {pseudonim}. | |
| `account.signed-out` | Wylogowano. | Wylogowano. | |
| `account.removed` | Konto usunięte. | Usunięto konto. | |
| `account.expired` | Logowanie konta osoby {osoba} wygasło (albo hasło zostało zmienione) - zaloguj się ponownie. | Logowanie osoby {osoba} wygasło albo hasło zostało zmienione. Zaloguj się ponownie w Ustawienia > Konto i osoby. | |
| `account.linked` | To konto jest już przypięte do osoby {osoba} - wybierz ją. | To konto należy już do osoby {osoba} na tym komputerze. Przełącz się na nią. | |
| `account.linked-unknown` | ? | inna osoba | Gdy nazwy nie da się ustalić (dziś „?”). |

### 22.3. Potwierdzenie adresu e-mail

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `account.email.unconfirmed` | Adres niepotwierdzony - bez tego nie odzyskasz hasła, gdy je zapomnisz. | Adres e-mail nie jest potwierdzony. Bez tego nie odzyskasz hasła. | |
| `account.email.send-link` | Wyślij link potwierdzający | Wyślij link potwierdzający | |
| `account.email.sent-toast` | Wysłaliśmy link potwierdzający na {email} - kliknij go w wiadomości (sprawdź też spam). | Link potwierdzający jest w drodze na {email}. Kliknij go w wiadomości (sprawdź też spam). | |
| `account.email.sent` | Wysłano link potwierdzający - sprawdź skrzynkę. | Wysłano link potwierdzający. Sprawdź skrzynkę. | |
| `account.email.already` | Adres e-mail jest już potwierdzony. | Adres e-mail jest już potwierdzony. | |
| `account.email.confirmed` | Adres e-mail potwierdzony - możesz odzyskać hasło, gdy je zapomnisz. | Potwierdzono adres e-mail. | Krótko; reszta wynika z kontekstu. |

### 22.4. Regulamin

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `account.terms.change-title` | Zaktualizowaliśmy regulamin konta | Regulamin konta się zmienił | Bez „zaktualizowaliśmy”. |
| `account.terms.change-about` | Przeczytaj zmiany i zaakceptuj, żeby korzystać z nowych funkcji (np. podziału wyników na gry). Do tego czasu nowe dane nie są wysyłane. | Przeczytaj zmiany i zaakceptuj je, żeby korzystać z nowych funkcji: podziału wyników na gry, poziomów i osiągnięć widocznych dla znajomych. Do tego czasu sesje wysyłają się jak dotąd, bez nazw gier i trybu. | 0.6.2: sesje bez akceptacji idą jak dotąd (bez pól gier) - stare „czekają na komputerze” było nieprawdą. |
| `account.terms.read` | Przeczytaj | Przeczytaj | |
| `account.terms.accept` | Akceptuję | Akceptuję | |
| `account.terms.thanks` | Dziękujemy - regulamin zaakceptowany. | Dziękujemy. Regulamin zaakceptowany. | |

### 22.5. Ekran „Znajomi i ranking”: zakładki

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `online.title` | Konto online · {pseudonim} | Konto online · {pseudonim} | |
| `online.title-generic` | Konto online | Konto online | |
| `online.tab.friends` | Znajomi | Znajomi | |
| `online.tab.ranking` | Ranking | Ranking | |
| `online.tab.people` | Osoby | Osoby z kontem | „Osoby” myliło się z osobami na komputerze. |
| `online.tab.account` | Konto | Moje konto | |
| `online.loading` | Ładuję… | Wczytuję… | |
| `online.load-error` | (nowy; dziś zostaje „Ładuję…” albo pusto) | (0.6.2: zastąpione kartą błędu `online.error.*`) | Nie udało się wczytać danych. {powod} | Zostaje dla zgodności; ekrany używają `KartaBledu` z tytułem `online.error.*` i powodem z `account.error.*`. |
| `online.retry` | (nowy) | Spróbuj ponownie | |

### 22.6. Zakładka Znajomi

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `friends.my-profile` | Mój profil - jak widzą mnie inni | Mój profil oczami innych | Przycisk i podpowiedź. |
| `friends.my-results` | Moje wyniki online · ten tydzień | Moje wyniki online · ten tydzień | |
| `friends.my-results-row` | {kroki} kroków · {km} km · {czas} | {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · {km} km · {czas} | |
| `friends.breakdown-show` | Pokaż podział na gry | Pokaż podział na gry | |
| `friends.breakdown-hide` | Ukryj podział na gry | Ukryj podział na gry | |
| `friends.received-invitations` | Zaproszenia do Ciebie | Zaproszenia do Ciebie | |
| `friends.decline` | Odrzuć | Odrzuć | |
| `friends.accept` | Przyjmij | Przyjmij | |
| `friends.list` | Znajomi | Znajomi | |
| `friends.empty` | Jeszcze nikogo. Zaproś znajomego po pseudonimie albo zaproś do WalkLevel kogoś, kto nie ma konta. | Lista znajomych jest pusta. Zaproś kogoś po pseudonimie albo daj kod na nowe konto komuś, kto konta nie ma. | |
| `friends.walking-now` | idzie teraz {kmh} km/h · {kroki} kroków | idzie teraz {kmh} km/h · {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} | |
| `friends.week` | tydzień: {kroki} kroków · {czas} | w tym tygodniu: {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · {czas} | |
| `friends.remove` | Usuń | Usuń ze znajomych | Przycisk z przytrzymaniem. |
| `friends.add` | Dodaj znajomego | Dodaj znajomego | |
| `friends.add-about` | Wpisz pseudonim osoby, która ma konto. Zaproszenie musi przyjąć. | Wpisz pseudonim osoby, która ma konto. Ta osoba musi przyjąć zaproszenie. | |
| `friends.add-field` | Pseudonim znajomego | Pseudonim | |
| `friends.invite` | Zaproś | Zaproś | |
| `friends.sent` | Wysłane - czekają na odpowiedź | Wysłane zaproszenia, czekają na odpowiedź | |
| `friends.withdraw` | Wycofaj | Wycofaj | |
| `friends.invited` | Wysłano zaproszenie do {pseudonim}. | Wysłano zaproszenie do {pseudonim}. | |
| `friends.accepted` | {pseudonim} jest teraz Twoim znajomym. | {pseudonim} jest teraz na liście Twoich znajomych. | Bez rodzaju. |
| `friends.answered` | Gotowe. | Zapisano odpowiedź. | „Gotowe.” po przyjęciu albo odrzuceniu niczego nie mówiło. Lepiej osobno: „Przyjęto zaproszenie.” / „Odrzucono zaproszenie.” |
| `friends.removed` | Usunięto ze znajomych. | Usunięto ze znajomych. | |
| `friends.code.title` | Zaproś do WalkLevel | Zaproś do WalkLevel | |
| `friends.code.about` | Dla kogoś bez konta: kod do wpisania przy zakładaniu konta. Ta osoba od razu będzie Twoim znajomym. | Dla kogoś bez konta: kod do wpisania przy zakładaniu konta. Ta osoba od razu trafi na Twoją listę znajomych. | Bez rodzaju. |
| `friends.code.show` | Pokaż kod na nowe konto | Pokaż kod na nowe konto | |
| `friends.code.code` | Kod na nowe konto: {kod} | Kod na nowe konto: {kod} | |
| `friends.code.rules` | Działa raz, przez 14 dni. Ta osoba od razu będzie Twoim znajomym. | Kod działa raz, przez 14 dni. | Druga część jest już w opisie. |
| `friends.code.another` | Kolejny kod | Nowy kod | |
| `friends.code.copy` | (nowy) | Kopiuj kod | Przycisk; po kliknięciu „Skopiowano kod.” (`friends.code.copied`). |

### 22.7. Zakładka Ranking

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `ranking.range` | Zakres rankingu | Zakres rankingu | |
| `ranking.range.week` | Tydzień | Ten tydzień | |
| `ranking.range.month` | Miesiąc | Ten miesiąc | |
| `ranking.range.all-time` | Od początku | Od początku | |
| `ranking.range.levels` | Poziomy | Poziomy | |
| `ranking.title.levels` | Ranking poziomów | Ranking poziomów | |
| `ranking.title.steps-all-time` | Ranking kroków · od początku | Ranking kroków · od początku | |
| `ranking.title.steps` | Ranking kroków | Ranking kroków | |
| `ranking.empty` | Na razie nikt nie ma wyników w tym okresie. | W tym okresie nikt nie ma jeszcze wyników. | |
| `ranking.place` | {liczba}. | {liczba}. | |
| `ranking.row.level` | {km} km łącznie | {km} km łącznie | |
| `ranking.row.steps` | {kroki} kroków · {km} km | {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · {km} km | |
| `ranking.about.levels` | Ranking poziomów liczy wszystko od początku konta (tylko sesje wysłane na bieżąco). Tydzień i miesiąc to rankingi „na teraz”. | Ranking poziomów liczy kilometry od założenia konta. Ten tydzień liczy się od poniedziałku, ten miesiąc od 1. dnia (czas polski). | Nawias „tylko sesje wysłane na bieżąco” był niezrozumiały. Jeśli to ważne (sesje sprzed konta się nie liczą), napisać wprost: „Sesje sprzed założenia konta się nie liczą.” |
| `ranking.about.rules` | W rankingu są tylko sesje z bieżni (bez symulatora) widoczne dla wszystkich albo dla znajomych. Ukryte sesje i profil ukryty nie wchodzą do rankingu. | W rankingu liczą się sesje z prawdziwej bieżni, widoczne dla znajomych albo wszystkich. Sesje i profile ukryte nie są liczone. | |

### 22.8. Zakładka Osoby z kontem

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `online-people.search-field` | Szukaj po pseudonimie | Szukaj po pseudonimie | |
| `online-people.search` | Szukaj | Szukaj | |
| `online-people.title` | Osoby z kontem | Osoby z kontem | |
| `online-people.previous` | Poprzednie | Poprzednia strona | |
| `online-people.next` | Następne | Następna strona | |
| `online-people.page` | strona {liczba} | strona {liczba} | |
| `online-people.empty` | Nikogo nie znaleziono. | Nie ma nikogo o takim pseudonimie. Sprawdź pisownię. | Wariant bez wyszukiwania: „Na liście nie ma jeszcze nikogo.” (`online-people.empty-list`). |
| `online-people.row` | tydzień: {kroki} kroków · {liczba}. miejsce | w tym tygodniu: {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · {liczba}. miejsce | |
| `online-people.invite` | Zaproś | Zaproś | |
| `online-people.about` | Na liście są tylko osoby, które same ustawiły profil jako widoczny dla wszystkich. E-maili nikt nie widzi. | Na liście są tylko osoby, które pokazują swój profil wszystkim. Adresów e-mail nikt nie widzi. | |

### 22.9. Zakładka Moje konto

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `my-account.results.title` | Moje wyniki na koncie | Moje wyniki na koncie | |
| `my-account.results.upload` | Wysyłaj moje sesje | Wysyłaj moje sesje | |
| `my-account.results.upload-about` | Co 2 minuty i po każdej sesji | Co 2 minuty i po każdej sesji. | |
| `my-account.results.who` | Kto widzi moje sesje | Kto widzi moje sesje | |
| `my-account.visibility.me` | Tylko ja | Tylko ja | |
| `my-account.visibility.friends` | Znajomi | Znajomi | |
| `my-account.visibility.everyone` | Wszyscy | Wszyscy | |
| `my-account.results.one-session` | Pojedynczą sesję ukryjesz w Historii kroków (zostaje tylko u Ciebie). | Pojedynczą sesję ukryjesz w Historia kroków > szczegóły sesji. Zostanie wtedy tylko na tym komputerze. | Pełna ścieżka. |
| `my-account.send-now` | Wyślij teraz | Wyślij teraz | |
| `my-account.profile.title` | Mój profil - jak widzą mnie inni | Mój profil oczami innych | |
| `my-account.profile.label` | Profil | Profil | |
| `my-account.profile.nickname` | Pseudonim | Pseudonim | |
| `my-account.profile.save` | Zapisz pseudonim | Zapisz pseudonim | |
| `my-account.profile.saved` | Zapisano. | Zapisano. | |
| `my-account.profile.list` | Mój profil na liście osób z kontem | Kto widzi mój profil | |
| `my-account.profile.list-aria` | Widoczność profilu | Widoczność profilu | |
| `my-account.profile.hidden` | Ukryty | Nikt | Opcje: Nikt / Znajomi / Wszyscy (dziś Ukryty / Znajomi / Wszyscy). |
| `my-account.games.who` | Podział wyników na gry widzą | Kto widzi wyniki w poszczególnych grach | |
| `my-account.games.who-aria` | Podział na gry widzą | Kto widzi podział na gry | |
| `my-account.games.about` | Domyślnie inni widzą sumę kroków, a po kliknięciu - wyniki w poszczególnych grach. Pojedynczą grę ukryjesz w jej profilu (Pokazuj tę grę na koncie online). | Inni widzą sumę kroków, a po kliknięciu także wyniki w poszczególnych grach. Pojedynczą grę ukryjesz w Ustawienia > Gry i sterowanie > Profile gier > (profil) > Pokazuj tę grę na koncie online. | |
| `my-account.password.title` | Hasło | Hasło | |
| `my-account.password.current` | Obecne hasło | Obecne hasło | |
| `my-account.password.new` | Nowe hasło | Nowe hasło | |
| `my-account.password.new-2` | Powtórz nowe hasło | Powtórz nowe hasło | |
| `my-account.password.change` | Zmień hasło | Zmień hasło | |
| `my-account.password.mismatch` | Nowe hasła różnią się. | Nowe hasła się różnią. Wpisz to samo w obu polach. | |
| `my-account.password.about` | Zmiana hasła wylogowuje Cię na innych komputerach (jak „wyloguj wszędzie”). | Po zmianie hasła inne komputery zostaną wylogowane. | |
| `my-account.password.changed` | Hasło zmienione - inne urządzenia zostały wylogowane. | Zmieniono hasło. Inne komputery zostały wylogowane. | |
| `my-account.account.title` | Konto | Konto | |
| `my-account.account.remember` | Zapamiętaj logowanie | Zapamiętaj logowanie | |
| `my-account.account.remember-off` | Wyłączone - wylogowanie przy zamknięciu | Gdy wyłączone, zamknięcie WalkLevel wyloguje z konta. | |
| `my-account.account.download` | Pobierz moje dane | Pobierz moje dane z serwera | |
| `my-account.account.downloading` | Pobieram do {plik}… | Pobieram dane do {plik}… | |
| `my-account.account.downloaded` | Zapisano Twoje dane z serwera: {plik} | Zapisano Twoje dane z serwera w pliku {plik}. | |
| `my-account.account.sign-out` | Wyloguj | Wyloguj się | |
| `my-account.account.remove-about` | Usunięcie konta kasuje je z serwera razem z wynikami i znajomościami. Wyniki na tym komputerze zostają. Wpisz hasło i przytrzymaj przycisk. | Usunięcie konta kasuje je z serwera razem z wynikami i znajomymi. Wyniki na tym komputerze zostaną. Wpisz hasło i przytrzymaj przycisk. | |
| `my-account.account.remove-password` | Hasło | Hasło | |
| `my-account.account.remove` | Usuń konto | Usuń konto | Przycisk z przytrzymaniem. |
| `my-account.account.remove-no-password` | Wpisz hasło, żeby usunąć konto. | Wpisz hasło, żeby usunąć konto. | |

### 22.10. Profil osoby (widok jak u innych)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `online-profile.title` | Profil | Profil | |
| `online-profile.show` | Pokaż profil | Pokaż profil | |
| `online-profile.my-about` | To Twój profil w takim widoku, jaki dostają inni. Kto go widzi, ustawiasz w zakładce Ja (widoczność profilu i sesji). | Tak widzą Twój profil inni. Kto go widzi, ustawisz w zakładce Moje konto. | Zakładka „Ja” nie istnieje od 0.5.0 (nazywa się „Konto”). |
| `online-profile.since` | W WalkLevel od {data} | W WalkLevel od {data} | |
| `online-profile.treadmill` | Bieżnia: {model} | Bieżnia: {model} | |
| `online-profile.friend` | Znajomy | Na liście znajomych | Bez rodzaju. |
| `online-profile.stranger` | Nie jesteście znajomymi | Nie jesteście znajomymi | |
| `online-profile.7-days` | Ostatnie 7 dni | Ten tydzień | 0.6.2: serwer liczy tydzień od poniedziałku. |
| `online-profile.total` | Razem | Od początku | |
| `online-profile.row` | {kroki} kroków · {km} km · {czas} | {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · {km} km · {czas} | |
| `online-profile.sessions` | sesje: {liczba} | {liczba} {liczba, plural, one {sesja} few {sesje} many {sesji} other {sesje}} | |
| `online-profile.games` | Gry · razem | Gry · razem | |
| `online-profile.games-hidden` | Ta osoba nie pokazuje podziału na gry. | Ta osoba nie pokazuje wyników w poszczególnych grach. | |
| `online-profile.no-games` | Brak danych o grach. | Brak danych o grach. | |
| `online-profile.no-game` | bez gry | bez nazwy gry | |
| `online-profile.game-row` | {kroki} kroków · {km} km · {czas} | {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · {km} km · {czas} | |
| `online-profile.mine-hidden` | Sesje ukryte („Tylko ja”) nie wchodzą do wyników widocznych dla innych. | Sesje ukryte („Tylko ja”) nie liczą się w wynikach widocznych dla innych. | |
| `online-profile.others-hidden` | Widać tylko sesje, które ta osoba pokazuje Tobie (bez ukrytych). | Widać tylko sesje, które ta osoba Ci pokazuje. | |

### 22.11. Błędy konta (`konto/__init__.py`, `konto/api.py`, `konto/sejf.py`)

Teksty z serwera (pole `message` z tras `/api/bieznia/*`) przychodzą gotowe i są poza tym słownikiem.
Trzeba je przejrzeć osobno w kodzie serwera według tych samych zasad.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `account.error.nickname-spaces` | Pseudonim: bez spacji na początku i na końcu. | Pseudonim nie może zaczynać się ani kończyć spacją. | |
| `account.error.nickname-length` | Pseudonim: od {min} do {max} znaków. | Pseudonim musi mieć od {min} do {max} znaków. | |
| `account.error.nickname-characters` | Pseudonim: litery, cyfry, spacja, _, - i kropka. | Pseudonim może mieć tylko litery, cyfry, spację, podkreślnik, łącznik i kropkę. | |
| `account.error.nickname-reserved` | Ten pseudonim jest zarezerwowany - wybierz inny. | Ten pseudonim jest zajęty. Wybierz inny. | |
| `account.error.code` | Wpisz kod zaproszenia (dostaniesz go od znajomego). | Wpisz kod zaproszenia. Da Ci go ktoś, kto już ma konto. | |
| `account.error.email` | Wpisz poprawny adres e-mail. | Wpisz poprawny adres e-mail, np. imie@poczta.pl. | |
| `account.error.password-short` | Hasło: co najmniej {liczba} znaków. | Hasło musi mieć co najmniej {liczba} {liczba, plural, one {znak} few {znaki} many {znaków} other {znaki}}. | |
| `account.error.internet` | Brak połączenia z serwerem kont - sprawdź internet. | Brak połączenia z internetem. Sprawdź sieć. Wyniki zostają na komputerze i wyślą się później. | 0.6.2: zrozumiale dla każdego (zgłoszenie Damiana). |
| `account.error.400` | Serwer nie przyjął danych. | Serwer nie przyjął tych danych. Sprawdź pola i spróbuj ponownie. | |
| `account.error.403` | Brak dostępu - potwierdź adres e-mail (link w wiadomości). | Najpierw potwierdź adres e-mail: kliknij link w wiadomości od WalkLevel. Nowy link wyślesz w zakładce Moje konto. | |
| `account.error.404` | Nie znaleziono. | Tego nie ma już na serwerze. Odśwież listę. | |
| `account.error.404-feature` | Ta funkcja będzie dostępna wkrótce. | Ta funkcja jeszcze nie działa na serwerze. Spróbuj później. | |
| `account.error.413` | Za dużo danych naraz. | Za dużo danych naraz. Spróbuj ponownie za chwilę. | |
| `account.error.429` | Za dużo prób - odczekaj chwilę i spróbuj ponownie. | Za dużo prób. Odczekaj chwilę i spróbuj ponownie. | |
| `account.error.429-sign-in` | Za dużo prób - spróbuj za minutę. | Za dużo prób logowania. Spróbuj za minutę. | |
| `account.error.sign-in` | Nieprawidłowy e-mail lub hasło. | Nieprawidłowy e-mail lub hasło. | |
| `account.error.500` | Serwer kont ma chwilowy problem - spróbuj później. | Serwer kont chwilowo nie odpowiada. Wyniki zostają na komputerze i wyślą się później. | |
| `account.error.other-code` | Serwer odpowiedział błędem {kod}. | Serwer kont chwilowo nie działa poprawnie. Wyniki zostają na komputerze. Spróbuj później. | Bez kodu dla gracza (kod jest w dzienniku). |
| `account.error.signed-out` | Zaloguj się, żeby korzystać z funkcji online. | Zaloguj się, żeby korzystać z funkcji online. | |
| `account.error.session-expired` | Sesja wygasła - zaloguj się ponownie. | Logowanie wygasło. Zaloguj się ponownie w Ustawienia > Konto i osoby. | „Sesja” znaczy w aplikacji co innego (sesja chodzenia). |
| `account.error.update` | (tekst z serwera przy kodzie 426) | Ta wersja WalkLevel jest za stara dla konta online. Zaktualizuj aplikację: kliknij Aktualizuj na górnym pasku. | Tekst zastępczy, gdy serwer nie poda własnego. |
| `account.error.redirect` | Serwer przekierował na inny adres - przerwano. | Połączenie z serwerem kont przerwano dla bezpieczeństwa. Jeśli sieć wymaga logowania (np. Wi-Fi w hotelu), zaloguj się w przeglądarce i spróbuj ponownie. | |
| `account.error.response-too-large` | Odpowiedź serwera jest za duża - przerwano. | Serwer odpowiedział niezrozumiale. Spróbuj później. | Trzy rzadkie przypadki jednym tekstem. |
| `account.error.format` | Serwer odpowiedział w nieznanym formacie. | Serwer odpowiedział niezrozumiale. Spróbuj później. | |
| `account.error.address-https` | Adres serwera kont musi zaczynać się od https:// | Adres serwera kont w konfiguracji jest błędny. | Błąd konfiguracji. |
| `account.error.address` | Niepoprawny adres serwera kont. | Adres serwera kont w konfiguracji jest błędny. | |
| `account.error.vault` | Menedżer poświadczeń niedostępny - logowanie tylko do zamknięcia | Nie da się zapamiętać logowania w tym Windows. Po zamknięciu WalkLevel trzeba będzie zalogować się ponownie. | Dziś tylko w logu. |
| `account.vault.about` | WalkLevel - logowanie do konta online | WalkLevel: logowanie do konta online | Opis wpisu w Menedżerze poświadczeń Windows. |

## 23. Nazwy przycisków pada (`pad.py`)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `pad.ps.cross` | Krzyżyk | Krzyżyk | |
| `pad.ps.circle` | Kółko | Kółko | |
| `pad.ps.square` | Kwadrat | Kwadrat | |
| `pad.ps.triangle` | Trójkąt | Trójkąt | |
| `pad.ps.create` | Create | Create | |
| `pad.ps.options` | Options | Options | |
| `pad.ps.touchpad` | Panel dotykowy | Panel dotykowy | |
| `pad.ps.l3` | L3 (lewa gałka) | L3 (wciśnięcie lewej gałki) | |
| `pad.ps.r3` | R3 (prawa gałka) | R3 (wciśnięcie prawej gałki) | |
| `pad.xbox.ls` | LS (lewa gałka) | LS (wciśnięcie lewej gałki) | |
| `pad.xbox.rs` | RS (prawa gałka) | RS (wciśnięcie prawej gałki) | |
| `pad.xbox.view` | View | bez zmian | |
| `pad.xbox.menu` | Menu | bez zmian | |
| `pad.xbox.xbox` | Xbox | bez zmian | |
| `pad.xbox.a` | A | bez zmian | |
| `pad.xbox.b` | B | bez zmian | |
| `pad.xbox.x` | X | bez zmian | |
| `pad.xbox.y` | Y | bez zmian | |
| `pad.xbox.lb` | LB | bez zmian | |
| `pad.xbox.rb` | RB | bez zmian | |
| `pad.arrows` | Strzałka w górę / w dół / w lewo / w prawo | bez zmian | |
| `pad.button-number` | Przycisk {liczba} | Przycisk {liczba} | Nieznany pad. |
| `pad.name.xbox` | Pad Xbox (XInput {liczba}) | Pad Xbox {liczba} | Bez „XInput”. |
| `pad.name.ps` | Pad PlayStation | Pad PlayStation | |
| `pad.name.ps-model` | {model} (Bluetooth/USB) | {model} (Bluetooth/USB) | DualSense, DualSense Edge, DualShock 4. |
| `pad.name.generic` | Pad {liczba} | Pad {liczba} | |
| `pad.none` | brak | brak | Gdy nie przypisano przycisku. |

## 24. Nazwy klawiszy (`klawisze.py`)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `keyboard.arrow-up` | Strzałka w górę | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.arrow-down` | Strzałka w dół | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.arrow-left` | Strzałka w lewo | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.arrow-right` | Strzałka w prawo | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.shift` | Shift | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.right-shift` | Prawy Shift | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.ctrl` | Ctrl | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.right-ctrl` | Prawy Ctrl | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.alt` | Alt | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.right-alt` | Prawy Alt | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.space` | Spacja | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.tab` | Tab | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.caps-lock` | Caps Lock | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.enter` | Enter | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.backspace` | Backspace | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.insert` | Insert | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.delete` | Delete | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.home` | Home | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.end` | End | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.page-up` | Page Up | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.page-down` | Page Down | bez zmian | Nazwy jak na klawiaturze. |
| `keyboard.win` | Win | bez zmian | Nazwy jak na klawiaturze. |

## 25. Elementy wspólne

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `common.confirm` | – | Na pewno? Kliknij jeszcze raz | Napis groźnego przycisku po pierwszym kliknięciu (26.11: zamiast przytrzymania, które nic nie zapowiadało). Po 4 s wraca. |
| `common.confirm-aria` | – | {tekst} - kliknij dwa razy, żeby potwierdzić | Nazwa dostępna groźnego przycisku. |
| `common.checked` | zaznaczone / niezaznaczone / częściowo | zaznaczone / niezaznaczone / zaznaczone częściowo | Dostępność pola wyboru. |
| `common.edit` | Edytuj | Edytuj | |
| `common.edit-what` | Edytuj: {nazwa} | Edytuj: {nazwa} | |
| `common.selected` | {nazwa} (wybrany). {opis} | {nazwa}, wybrany. {opis} | |
| `common.cancel` | Anuluj | Anuluj | |
| `common.remove` | Usuń | Usuń | |
| `common.change` | Zmień | Zmień | |
| `common.unknown-error` | (nowy) | Coś poszło nie tak. Spróbuj ponownie, a jeśli to wraca, zgłoś problem w Ustawienia > Pomoc i diagnostyka. | Ostatnia deska dla nieprzewidzianych błędów z Rust. Nigdy surowy komunikat wyjątku. |

## 26. Instalator (`packaging/installer.iss`)

Instalator Inno Setup nie czyta pakietów językowych: teksty są w `[Messages]` i `[CustomMessages]`
pliku `packaging/installer.iss` (po angielsku i po polsku), a tu są dla tłumaczy. Zmiana tekstu
tutaj wymaga tej samej zmiany w `installer.iss`. Pozostałe teksty instalatora (okno wyboru języka,
przyciski, pasek postępu) są z plików językowych Inno Setup.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `installer.title` | Instalacja WalkLevel | Instalacja WalkLevel | |
| `installer.done-1` | WalkLevel {wersja} by damnit.com.pl zostanie zainstalowany na tym komputerze. | WalkLevel {wersja} zostanie zainstalowany na tym komputerze. | „by damnit.com.pl” to wtrącenie po angielsku; autor jest w danych wydawcy. |
| `installer.done-2` | Kliknij Instaluj. Nie są potrzebne uprawnienia administratora, a po instalacji aplikacja otworzy się sama. | Kliknij Instaluj. Uprawnienia administratora nie są potrzebne, a po instalacji WalkLevel otworzy się sam. | |
| `installer.shortcut` | WalkLevel | WalkLevel | Skrót w menu Start i na pulpicie. Instalator nadal usuwa stare skróty „Bieżnia” i „Bieżnia Gamingowa” (to nazwy plików, nie tekst dla gracza). |
| `installer.languages` | (nowy) | Wybierz języki WalkLevel. Angielski jest wbudowany. Język zmienisz później w Ustawienia > Język. | Od 0.6.4: nad listą języków aplikacji, przed `installer.done-2`. |
| `installer.english-built-in` | (nowy) | English (wbudowany) | Od 0.6.4: stała pozycja listy języków. Inne języki mają na liście swoją nazwę z `locales/languages.json`. |
| `installer.languages-type` | (nowy) | Wybrane języki | Od 0.6.4: jedyny typ instalacji; Inno go nie pokazuje, gdy typ jest jeden. |
| `installer.webview2-missing` | (nowy) | Brakuje składnika Microsoft Edge WebView2, z którego korzysta okno WalkLevel. Zainstaluj go ze strony https://developer.microsoft.com/microsoft-edge/webview2/ i uruchom WalkLevel ponownie. | Okno po instalacji, gdy w Windows nie ma WebView2. |

## 27. Domyślne nazwy i losowanie nazw

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `names.default-person` | Gracz | Gracz | |
| `names.default-profile` | Domyślny | Domyślny | |
| `names.profile` | Profil | Profil | |
| `nazwy.losowe` | (`nazwy.py`: przymiotnik + rzeczownik w dwóch rodzajach, np. Szybki Biegacz, Szybka Biegaczka) | bez zmian | To nazwy do wyboru, nie zwroty do gracza. Rodzaj jest tu zamierzony i gracz wybiera sam. Zarezerwowana nazwa „bieżnia” zostaje. |

## 28. Treści z `bieznia/poziomy/definicje.json`

Rangi (40 pozycji: `nazwa`, `opis`) i osiągnięcia (`nazwa`, `klimat`, `warunek`) zostają w
`definicje.json`, bo plik jest wspólny dla aplikacji i serwera. Interfejs Svelte czyta je z tego
pliku, nie z tego słownika. Przegląd według tych samych zasad:

| Miejsce | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| zwracanie się do gracza | „twoimi nogami”, „twoje ślady”, „twojego zaproszenia”, „za tobą”, „znają cię” | „Twoimi nogami”, „Twoje ślady”, „Twojego zaproszenia”, „za Tobą”, „znają Cię” | Jednolicie z interfejsem (wielka litera). Zmiana tekstu nie zmienia progów, więc nie wymaga nowej `wersja`. |
| `warunek` serii | Chodź min. 2 km dziennie przez 3 dni z rzędu (1 dzień wolny na 7 nie przerywa serii). | Chodź co najmniej 2 km dziennie przez 3 dni z rzędu. Jeden dzień przerwy na tydzień nie przerywa serii. | Bez skrótu „min.” i bez nawiasu. Tak samo dla 7, 28, 80 i 365 dni. |
| `polecenie.warunek` | Ktoś założy konto z twoim kodem. | Ktoś założy konto z Twoim kodem zaproszenia. | |
| `znajomy.klimat` | Do drużyny dołączył pierwszy kompan. | bez zmian | Rodzaj dotyczy postaci z gry, nie gracza. Do decyzji Damiana, ewentualnie „W drużynie jest już pierwsza osoba.” |
| rangi | np. „Hobbit z Shire”, „Szary Pielgrzym” | bez zmian | Nazwy postaci, rodzaj jest częścią postaci. |
| pozostałe `klimat` i `warunek` | | bez zmian | Bez wykrzykników i bez rodzaju gracza, krótkie. |

## 29. Poza słownikiem (świadomie)

- **Wpisy dziennika (`log.info`, `log.warning`)** w `bieznia/ble/`, `bieznia/sterowniki/`,
  `bieznia/konto/`, `bieznia/historia.py` itd. Czyta je autor, gracz widzi je tylko na ekranie
  Dziennik zdarzeń. Zostają techniczne, po polsku. Wyjątki, które mają być też komunikatem dla
  gracza, są w słowniku (np. `ble.stop-unconfirmed`, `ble.speed-refused`,
  `history.unavailable`, `account.error.vault`).
- **Raport diagnostyczny** (`ble/diagnostics.py`): plik tekstowy dla autora (skan, usługi,
  charakterystyki). Bez zmian. Gracz widzi tylko stan z `dziennik.raport_*`.
- **Opisy błędów walidacji profilu bieżni** (`sterowniki/profile.py`, np. „speed_min musi być
  mniejsze od speed_max”): trafiają do `{szczegoly}` w `models.file.wrong`.
- **Komunikaty protokołu FTMS** (`sterowniki/ftms/protokol.py`: „przyjęte”, „nieobsługiwane”,
  „zatrzymana kluczem bezpieczeństwa”): tylko dziennik.
- **Teksty serwera kont** (`message` z `/api/bieznia/*`) i maile: osobny
  przegląd po stronie serwera.

## 30. Najważniejsze problemy znalezione w 0.5.2

1. **Tryb próbny niezrozumiały.** „Wyjście: Podgląd / Klawiatura” i dopisek „(podgląd)” nie
   mówiły, że postać nie pójdzie. Zmiana: `settings.walking.keys-in-game`,
   `main.hint.walking-trial`, `main.gauge.walking.trial`.
2. **Tryb Trening pokazywał podpowiedź trybu Chodzenie** (brak gałęzi w `render_output_hint`).
   Nowy tekst `main.hint.training`.
3. **Stara nazwa w trzech miejscach:** „Prawy przycisk - okno Bieżni” (dymek), „Kopia Bieżni
   (*.bieznia)”, „To nie jest plik kopii Bieżni”, „zaktualizuj Bieżnię”. Do decyzji: rozszerzenie
   plików kopii `.walklevel` (z wczytywaniem `.bieznia`).
4. **Stan połączenia mylący:** podtytuł „Bieżnia włączona, telefon rozłączony” wyglądał jak stan,
   a był warunkiem; po połączeniu pokazywał opis techniczny sterownika; w trakcie skanowania
   przycisk „Szukaj bieżni” zamiast „Anuluj”; brak stanu „rozłączono, połącz ponownie”.
5. **Żargon:** fokus, token, firmware, dBm, JSON/ZIP, popup, „Nagrywaj przejścia”, „XInput”.
6. **Rodzaj gramatyczny:** „Nie znalazłem pliku gry”, „jest teraz Twoim znajomym”, „będzie Twoim
   znajomym”, „Znajomy” w profilu, „Wylosowaliśmy”, „Wysłaliśmy”, „Zaktualizowaliśmy”.
7. **Komunikaty bez działania:** m.in. „Serwer nie przyjął danych.”, „Nie znaleziono.”, „Gotowe.”
   po odpowiedzi na zaproszenie, „Raport: Raport gotowy”, „Wyślij plik z folderu logs”.
8. **Nieaktualne odwołania:** „w zakładce Ja” (zakładka nazywa się Konto), „Nie trafia: nazwy gier”
   (od 0.5.0 nazwy gier mogą trafiać na konto).
9. **Brak odmiany liczebników:** „dziś 1 kroków”, „5 skoki”, „+1 kolejnych”, „1 / 3 GRY”,
   „ok. 1 dni”.
10. **Brakujące stany:** błąd wczytywania danych online (zostawało „Ładuję…”), pusta lista sesji,
    niedostępna historia, sesja odrzucona przez serwer, brak XP z symulatora, niepotwierdzony
    stop taśmy (tylko w dzienniku).
11. **Jeden wykrzyknik:** „dziękuję!” po wysłaniu zgłoszenia.

## Dodatki: Główny

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.people.list` | (nowy) | Osoby na tym komputerze | Nazwa listy rozwijanej osób (czytnik ekranu). |
| `main.control.list` | (nowy) | Profile gier | Nazwa listy rozwijanej profili (czytnik ekranu). |
| `main.control.modes` | (nowy) | Tryb sterowania | Nazwa grupy kafelków trybu (czytnik ekranu). |
| `main.counter.cadence-short` | Kroki/min | Kroki/min | Tytuł kafelka; pełna nazwa dla czytnika ekranu to `main.counter.cadence`. |
| `main.zones.released-short` | 0% | 0% | Nazwa pierwszego żetonu trybu Pad przy 5 stopniach (krótsza niż „Gałka puszczona”). |
| `mode.walking.about-trial` | (nowy) | tryb próbny, postać stoi | Opis kafelka Chodzenie w trybie próbnym (gra nie dostaje klawiszy). |
## Dodatki: Ustawienia

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.people.row-no-account` | (nowy) | {liczba} {liczba, plural, one {profil gry} few {profile gier} many {profili gier} other {profile gier}} · dziś {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} | Wiersz osoby bez konta online (`settings.people.row` bez części „· konto …”). |
| `settings.control.active-mode` | (nowy) | aktywny tryb | Podpowiedź przy kropce przed nazwą trybu, który działa teraz (zamiast „✓”). |
| `settings.toggle.pad-role` | (nowy) | Przycisk pada | Rola przycisku pada: „Przycisk pada: Panel dotykowy”. |
## Dodatki: historia

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `history.sessions.row-mine` | (nowy) | {dzien} {godzina} · {profil} / {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} · {czas} · {kmh} km/h | Wiersz sesji w historii jednej osoby (bez nazwy osoby). |
| `history.chart.now` | teraz | teraz | Oś wykresu godzinowego, bieżąca godzina. W 0.5.2 wpisane w kod. |
| `history.chart.weekdays` | pn wt śr cz pt sb nd | pn wt śr cz pt sb nd | Oś wykresu 7 dni. Skróty od poniedziałku, rozdzielone spacją. |
| `history.chart.column` | (nowy) | {kiedy} · {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} | Podpowiedź po najechaniu na słupek, np. „13:00 · 1 234 kroki”. |
| `history.chart.about` | (nowy) | Razem {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}}, najwięcej: {kiedy}. | Opis wykresu dla czytnika ekranu. |
| `session.online.who` | (nowy) | Kto ją widzi: {kto}. Zmienisz to w Konto online > Moje konto. | `{kto}` z `my-account.visibility.*`. Tylko dla wybranej osoby z kontem. |
| `session.remove.about-local` | (nowy) | Sesja zniknie z historii na tym komputerze. Tego nie da się cofnąć. Przytrzymaj przycisk, żeby usunąć. | Wariant `session.remove.about` dla osoby bez konta online. |
## Dodatki: Osiągnięcia i szlak

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `achievements.title` | (nowy) | Osiągnięcia | Tytuł ekranu (design.md 9.1: zmienna część w podpisie). |
| `achievements.caption` | (nowy) | {liczba} z {razem} zdobytych | Podpis pod tytułem. |
| `achievements.today` | dzisiaj | dziś | Do `leveling.achievement.earned`. |
| `achievements.yesterday` | wczoraj | wczoraj | Do `leveling.achievement.earned`. |
| `achievements.earned` | zdobyte | zdobyte | Stan dla czytnika ekranu. |
| `achievements.aria` | (nowy) | {nazwa}, {rzadkosc}, {stan}. {warunek} | Nazwa wiersza osiągnięcia dla czytnika ekranu (zastępuje `leveling.achievement.aria`). |
| `achievements.rarity-aria` | (nowy) | {rzadkosc}: {liczba} z {razem} | Komórka paska rzadkości dla czytnika ekranu. |
| `achievements.rarity-list` | (nowy) | Zdobyte według rzadkości | Nazwa paska rzadkości dla czytnika ekranu. |
| `trail.end` | (nowy) | Cały szlak jest już za Tobą. | Wiersz „TU JESTEŚ” po ostatnim przystanku. |
| `trail.stops` | (nowy) | Przystanki szlaku | Nazwa listy dla czytnika ekranu. |
## Dodatki: online

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `online.show-password` | (nowy) | Pokaż hasło | Przycisk z okiem w polu hasła (logowanie, rejestracja, Moje konto). |
| `ranking.you` | (nowy) | (Ty) | Dopisek przy własnym pseudonimie w rankingu i na liście osób. |
| `online.level-hidden` | (nowy) | Poziom ukryty | Podpowiedź przy inicjale nicku zamiast odznaki poziomu (znajomi, ranking, osoby z kontem) i wiersz w profilu osoby: serwer nie podaje poziomu bez zgody tej osoby. |
| `ranking.row.steps-word` | (nowy) | {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} | Słowo pod liczbą kroków w kolumnie statystyk (liczba osobno, krojem liczb). |
| `ranking.row.km` | (nowy) | {km} km | Druga linia statystyk w wierszu rankingu i gry. |
| `ranking.row.total` | (nowy) | łącznie | Słowo przy kilometrach w rankingu poziomów. |
| `friends.code.copied` | (nowy) | Skopiowano kod. | Toast po „Kopiuj kod”. |
| `online-people.empty-list` | (nowy) | Na liście nie ma jeszcze nikogo. | Lista osób bez wyszukiwania. |
| `online-people.row-no-place` | (nowy) | w tym tygodniu: {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} | Osoba bez miejsca w rankingu tygodnia. |
| `online-people.sent` | (nowy) | Wysłano | Napis przycisku „Zaproś” po wysłaniu zaproszenia (lista osób, profil). |
| `my-account.sent` | (nowy) | Wysłano {liczba} {liczba, plural, one {sesję} few {sesje} many {sesji} other {sesje}}. | Toast po „Wyślij teraz”. |
| `my-account.sent-nothing` | (nowy) | Wszystkie sesje są już na serwerze. | Toast po „Wyślij teraz”, gdy nie było czego wysłać. |
| `my-account.pending` | (nowy) | Na wysłanie {liczba, plural, one {czeka} few {czekają} many {czeka} other {czekają}} {liczba} {liczba, plural, one {sesja} few {sesje} many {sesji} other {sesje}}. | Pod „Wyślij teraz”, gdy coś czeka. |
| `my-account.account.address` | (nowy) | Adres e-mail: {email} | Karta Konto w zakładce Moje konto. |
| `my-account.account.terms-version` | (nowy) | Zaakceptowany regulamin: wersja z {data}. | Karta Konto, obok linku do regulaminu. |
| `online-profile.no-achievements` | (nowy) | Jeszcze bez osiągnięć. | Profil osoby bez zdobytych osiągnięć. |
| `online-profile.earned-today` | (nowy) | dziś | „zdobyte dziś” w wierszu osiągnięcia na profilu. |
| `online-profile.earned-yesterday` | (nowy) | wczoraj | „zdobyte wczoraj” w wierszu osiągnięcia na profilu. |
## Dodatki: Zgłoś problem

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `report.route-generic` | (nowy) | Zgłoszenie trafia przez serwer WalkLevel prosto na skrzynkę autora. Serwer niczego nie przechowuje. | Zamiast `report.route`, dopóki rdzeń nie podaje adresu serwera zgłoszeń (w `statics` nie ma takiego pola). |
| `report.route-email` | (nowy) | Otworzy się e-mail do autora i folder z paczką. Wystarczy przeciągnąć plik do wiadomości. | Gdy brak serwera zgłoszeń (`app.reportEndpoint = false`), przy przycisku „Przygotuj e-mail ze zgłoszeniem”. |

## Dodatki: Dziennik zdarzeń

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `log.caption` | (nowy) | Na żywo · {liczba} {liczba, plural, one {wpis} few {wpisy} many {wpisów} other {wpisy}} | Podpis tytułu strony; najwyżej 500 ostatnich wpisów. |
| `log.empty` | (nowy) | Dziennik jest pusty. Wpisy pojawią się tutaj, gdy coś się wydarzy. | W miejscu listy wpisów. |
| `log.copy` | (nowy) | Kopiuj dziennik | Przycisk: wszystkie wpisy z listy do schowka. |
| `log.copied` | (nowy) | Skopiowano dziennik. Możesz go wkleić do wiadomości. | Komunikat na dole okna. |
| `log.copy-error` | (nowy) | Nie udało się skopiować dziennika. Zaznacz wpisy myszą i naciśnij Ctrl+C. | Komunikat na dole okna, gdy schowek jest niedostępny. |
## Dodatki: Kopia danych

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `backup.import.choose` | (nowy) | Wybierz plik kopii… | Ekran wczytania bez wybranego pliku (okno wyboru zamknięte bez wyboru). |
| `backup.import.choose-about` | (nowy) | Wybierz plik kopii WalkLevel zapisany na tym albo innym komputerze. Przed wczytaniem zobaczysz, co jest w środku. | |
| `backup.import.other-file` | (nowy) | Inny plik… | Przy nazwie wybranego pliku. |
| `backup.import.people-exist` | (nowy) | Osoby, które już są na tym komputerze | Tytuł karty, gdy w pliku jest więcej niż jedna taka osoba (dla jednej: `backup.import.conflict`). |
| `backup.import.as-new-about` | (nowy) | Dodaj jako nową osobę: osoba z pliku pojawi się obok obecnej, z numerem przy nazwie i z własnymi profilami gier oraz wynikami. | Pod `backup.import.merge-about`. |
| `backup.import.result.title` | (nowy) | Wczytano kopię | Karta po wczytaniu (zamiast samego komunikatu). |
| `backup.import.result.new-people` | (nowy) | Nowe osoby | Kafelek. |
| `backup.import.result.merged` | (nowy) | Połączone osoby | Kafelek. |
| `backup.import.result.new-profiles` | (nowy) | Nowe profile gier | Kafelek. |
| `backup.import.result.new-sessions` | (nowy) | Nowe sesje | Kafelek. |
| `backup.import.finish` | (nowy) | Gotowe | Powrót do Ustawień po wczytaniu. |
| `backup.import.before.title` | (nowy) | Dane sprzed wczytania kopii | Karta z przywracaniem (gdy jest kopia `przed-importem-*`). |
| `backup.import.before.about` | (nowy) | Zapisano je przed ostatnim wczytaniem kopii. Przywrócenie cofa to wczytanie i wszystko, co zmieniło się od tamtej chwili, także nowe sesje. | Pod nim przycisk z przytrzymaniem `backup.import.before.restore`. |
| `backup.import.before.restore` | (nowy) | Przywróć te dane | Przycisk z przytrzymaniem w karcie `backup.import.before.title` (pełny napis `settings.data.restore` nie mieści się w wąskim oknie). |
| `backup.import.person-exists-title` | (nowy) | Ta osoba już jest na tym komputerze | Tytuł karty, gdy w pliku jest jedna taka osoba (tytuł w jednej linii, nazwa osoby w wierszu pod opisem). Zastępuje `backup.import.conflict` w tytule karty. |
## Dodatki: bieznie

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `treadmill.signal.strong` | (nowy) | silny | `{sygnal}` w wierszu urządzenia, rssi ≥ -60. |
| `treadmill.signal.medium` | (nowy) | średni | rssi od -61 do -75. |
| `treadmill.signal.weak` | (nowy) | słaby | rssi poniżej -75. |
| `treadmill.list.yours-caption` | (nowy) | {model} · Twoja bieżnia · sygnał {sygnal} | Wiersz zapamiętanej bieżni na liście wyników skanowania. |
| `models.extra` | dodany | dodatkowy | Profil bieżni spoza aplikacji (pobrany albo dodany z pliku), można go usunąć. |
## Dodatki: Profil gry

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `profile.browse-file` | (nowy) | Wskaż plik gry… | Drugi przycisk obok „Wskaż folder gry…”: plik .exe albo skrót (podpowiedź `profile.browse-hint`). |
| `profile.game-folder` | (nowy) | …\{folder} | Pod nazwą pliku gry: folder, w którym leży. |
| `profile.icon-aria` | (nowy) | Ikona {nazwa} | Nazwa pola w siatce ikon dla czytnika ekranu (nazwy w `profile.icon.*`). |
| `profile.start-default-about` | (nowy) | Tryb, klawisze, stopnie pada i prędkości będą takie jak po instalacji. | Pod „Zacznij od”, gdy wybrane „Ustawień domyślnych”. |

## Dodatki: Edycja osoby

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `person.edit.account` | (nowy) | Konto online | Tytuł karty konta osoby. |
| `person.edit.has-account` | (nowy) | Ta osoba ma konto online {pseudonim}. | |
| `person.edit.no-account` | (nowy) | Ta osoba nie ma konta online. Bez konta wszystko działa na tym komputerze. | |
| `person.edit.choose-account` | (nowy) | Kontem online zarządzasz, gdy ta osoba jest wybrana. | Edycja osoby, która nie jest teraz wybrana. |
| `person.edit.choose` | (nowy) | Wybierz tę osobę | Przełącza aplikację na tę osobę. |
## Dodatki: okna

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `bubble.hint-on` | (nowy) | Sterowanie włączone\nKliknij, żeby wyłączyć\nPrawy przycisk otwiera okno WalkLevel\nPrzeciągnij, żeby przesunąć | Gotowa forma `bubble.hint` dla włączonego sterowania (`{wyłączyć/włączyć}` nie jest zmienną słownika). |
| `bubble.hint-off` | (nowy) | Sterowanie wyłączone\nKliknij, żeby włączyć\nPrawy przycisk otwiera okno WalkLevel\nPrzeciągnij, żeby przesunąć | Jw. dla wyłączonego sterowania. |
| `bubble.training.higher` | (nowy) | Poziom wyżej ({klawisz_szybciej}) | Przycisk + przy kółku w trybie Trening (nazwa i podpowiedź). |
| `bubble.training.lower` | (nowy) | Poziom niżej ({klawisz_wolniej}) | Przycisk − w trybie Trening. |
| `bubble.training.level` | (nowy) | Poziom {poziom} z {liczba} | Numer poziomu między + i − (czytnik ekranu i podpowiedź). |
| `bubble.training.stop` | (nowy) | Stop | Przycisk pod kółkiem w trybie Trening. |
| `bubble.training.stop-aria` | (nowy) | Zatrzymaj taśmę i wyłącz sterowanie | |

## Dodatki: rdzeń

Teksty składane w Rust (`walklevel_core::texts::t`, ten sam słownik co interfejs), które nie miały
wcześniej wpisu.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `main.gauge.walking.trial-run` | (nowy) | Bieg · tryb próbny, gra nic nie dostaje | Wariant `main.gauge.walking.trial` dla biegu. |
| `report.sent-no-number` | Wysłano zgłoszenie - dziękuję! Autor dostał opis i logi. | Wysłano zgłoszenie. Dziękujemy, autor dostał opis i dziennik. | `report.sent`, gdy serwer nie podał numeru. |
| `report.error.mail-server` | {powod} Zapisz paczkę na dysk i wyślij ją e-mailem na {email_autora}. | {powod} Zapisz paczkę na dysk i wyślij ją e-mailem na {email_autora}. | `report.error.mail`, gdy serwer podał własny powód. |
| `report.busy` | Zgłoszenie już się przygotowuje. | Zgłoszenie już się przygotowuje… | Drugie kliknięcie w trakcie. |
| `settings.pad.error.count` | Od 2 do 5 skoków. | Liczba stopni pada: od 2 do 5. | Ochrona komendy; interfejs nie pozwala na inne. |
| `settings.pad.error.none` | Nie ma takiego skoku. | Nie ma takiego stopnia pada. | Jw. |
| `settings.pad.error.thresholds` | Skoki: pierwszy od 0%, kolejne co najmniej 5 punktów dalej, najwyżej 100%, prędkość 0,5-12 km/h. | Stopnie pada: pierwszy od 0%, kolejne co najmniej 5 punktów dalej, najwyżej 100%. Prędkość 0,5–12 km/h. | Jw. |
| `settings.training.speed-error` | Prędkość poziomu: 0,5-20 km/h. | Prędkość poziomu treningu: 0,5–20 km/h. | Jw. |
| `key.error.unknown` | Tego klawisza nie da się użyć - wybierz inny. | Tego klawisza nie da się użyć. Wybierz inny. | Klawisz bez kodu Windows. |
| `people.unreadable` | (nowy) | Nie da się odczytać pliku z osobami i ustawieniami ({powod}). Kopia pliku jest w {kopia}. WalkLevel się zamknie, żeby go nie nadpisać. Uruchom go ponownie za chwilę. | Okno błędu przy starcie (0.6.3). Wcześniej pokazywał się kreator, który nadpisywał plik. |
| `people.unreadable-no-copy` | (nowy) | Nie da się odczytać pliku z osobami i ustawieniami ({powod}). WalkLevel się zamknie, żeby go nie nadpisać. Uruchom go ponownie za chwilę. Jeśli to nie pomoże, przywróć dane z kopii. | Jw., gdy nie udało się też zrobić kopii pliku. |
| `key.reason.ctrl-v` | Ctrl+V wkleja | Ctrl+V wkleja | Rodzeństwo `key.reason.ctrl-c`. |
| `key.reason.ctrl-x` | Ctrl+X wycina | Ctrl+X wycina | |
| `key.reason.ctrl-z` | Ctrl+Z cofa | Ctrl+Z cofa | |
| `key.reason.ctrl-y` | Ctrl+Y ponawia | Ctrl+Y ponawia | |
| `key.reason.ctrl-a` | Ctrl+A zaznacza wszystko | Ctrl+A zaznacza wszystko | |
| `key.reason.ctrl-s` | Ctrl+S zapisuje | Ctrl+S zapisuje | |
| `update.busy` | Aktualizacja już trwa. | Aktualizacja już trwa. | |
| `account.error.busy` | To zadanie już trwa - chwilę. | WalkLevel już to robi. Poczekaj chwilę. | 0.6.2: wczytywanie danych już tego nie pokazuje (drugie wczytanie czeka na pierwsze). |
| `account.error.save` | Nie udało się zapisać danych konta na tym komputerze. | Nie udało się zapisać danych konta na tym komputerze. | |
| `online-profile.no-person` | Nie znalazłem tej osoby. | Nie ma już tej osoby na liście. Odśwież listę. | |
| `friends.invitation-accepted` | Gotowe. | Przyjęto zaproszenie. | Za `friends.answered` (uwaga tam). |
| `friends.invitation-declined` | Gotowe. | Odrzucono zaproszenie. | |
| `friends.withdrawn` | Gotowe. | Wycofano zaproszenie. | |
| `backup.error.no-selection` | Najpierw wskaż plik kopii. | Najpierw wybierz plik kopii. | |
| `backup.error.no-pre-import` | Nie ma kopii sprzed importu. | Nie ma danych sprzed wczytania kopii. | |
| `backup.error.no-data` | Brak danych do zapisania. | Nie ma jeszcze danych do zapisania. Najpierw dodaj osobę. | |
| `backup.error.merge` | Nie da się połączyć danych z kopią. | Nie udało się połączyć danych z kopią. Spróbuj ponownie. | |
| `profile.browse-folder-dialog` | Wskaż folder gry | Wskaż folder gry | Tytuł okna systemowego (`profile.browse-folder` to przycisk z „…”). |
| `profile.choose-again` | Wybierz grę jeszcze raz. | Wybierz grę jeszcze raz: wskaż jej folder albo plik. | Wybór gry wygasł. |
| `person.error.last` | Ostatniej osoby nie da się usunąć. | Ostatniej osoby nie da się usunąć. | |
| `person.error.none` | Najpierw utwórz osobę. | Najpierw dodaj osobę. | |
| `profile.error.none` | Nie ma takiego profilu. | Nie ma takiego profilu gry. | |
| `profile.error.last` | Ostatniego profilu nie da się usunąć. | Ostatniego profilu gry nie da się usunąć. | |
| `models.folder-error` | Brak folderu danych na profile bieżni. | Nie da się zapisać profilu bieżni: brak folderu danych. | |
| `models.save-error` | Nie da się zapisać profilu: {szczegoly} | Nie da się zapisać profilu bieżni. ({szczegoly}) | |
| `common.save-error` | Błąd zapisu na dysku: {szczegoly} | Nie udało się zapisać na dysku. Sprawdź, czy jest wolne miejsce, i spróbuj ponownie. ({szczegoly}) | |

## Dodatki: tryb Klawisze i przycisk na ekranie (0.6.1)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.keys.released` | (nowy) | Klawisz puszczony | Grupa z wyborem w trybie Klawisze (ustawienie `key_idle`). |
| `settings.keys.released.slow` | (nowy) | Wolne tempo | Taśma jedzie tempem „Bez klawisza” (jak do 0.6.0). |
| `settings.keys.released.stop` | (nowy) | Taśma staje | Puszczony klawisz zatrzymuje taśmę; wpisany też zamiast liczby w polu „Bez klawisza”. |
| `settings.keys.none-stops` | (nowy) | Puść klawisz, a taśma stanie. Wciśnij, a ruszy. | Opis pola „Bez klawisza” przy „Taśma staje”, bieżnia z rozruchem poniżej 2 s. |
| `settings.keys.none-stops-start-delay` | (nowy) | Puść klawisz, a taśma stanie. Wciśnij, a ruszy (rozruch ok. {sekundy} s). | Jw., rozruch bieżni od 2 s (`caps.startDelayS`). |
| `settings.keys.hold` | (nowy) | Przyspieszaj po przytrzymaniu | Grupa z wyborem (ustawienie `key_hold_s`). |
| `settings.keys.hold.immediately` | (nowy) | Od razu | Bez opóźnienia (jak do 0.6.0). |
| `settings.keys.hold.seconds` | (nowy) | {sekundy} s | 1, 2 albo 3 s. |
| `settings.keys.hold-about` | (nowy) | Taśma przyspiesza dopiero, gdy trzymasz klawisz tyle sekund - krótkie kliknięcie nic nie zmienia. Puszczenie działa od razu. Gra dostaje klawisze bez opóźnienia. | Pod wyborem. |
| `main.gauge.keys.stopped` | (nowy) | Bez klawisza · taśma stoi | Podpis wskaźnika przy „Taśma staje”. |
| `main.hint.keys-stop` | (nowy) | Trzymaj {klawisz_chodu}, a taśma ruszy. Puść, a stanie. | Podpowiedź karty sterowania przy „Taśma staje” (zamiast `main.hint.keys`). |
| `bubble.stop-aria` | (nowy) | Zatrzymaj taśmę | Stop pod kółkiem poza Treningiem, gdy taśma jedzie (napis jak `bubble.training.stop`). Włączone sterowanie się wyłącza. |

## Dodatki: pola konta online pod regulamin 2026-11-27 (0.6.1)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `online-profile.other-games` | (nowy) | Inne gry ({liczba}) | Ostatni wiersz podziału na gry w profilu osoby (`inne_gry`: gry bez nazw). |
| `achievements.player-percent` | (nowy) | Ma to {procent}% graczy | Stopka osiągnięcia na ekranie Osiągnięcia (konto online, od 25 kont). |

## Dodatki: podziękowania (0.6.2)

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.help.credits` | (nowy) | Pomysłodawca i główny tester: Velczer | Ustawienia > Pomoc i diagnostyka, pod wersją aplikacji; zwykły tekst --text-2, bez ikony i akcentu (decyzja Damiana). |

## Dodatki: panel znajomych (0.6.2)

Panel z boku okna (docs/design.md 8.20), status i opis dla znajomych, Ustawienia > Wygląd i okno.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `settings.appearance.panel` | (nowy) | Panel znajomych | Przełącznik (ustawienie `friends_panel`, domyślnie włączony). |
| `settings.appearance.panel-about` | (nowy) | Lista znajomych z boku okna: kto teraz chodzi, w co gra i jak rośnie mu poziom. | |
| `settings.appearance.panel-side` | (nowy) | Strona panelu | Wybór Z lewej / Z prawej (domyślnie z prawej). |
| `settings.appearance.panel-side.left` | (nowy) | Z lewej | |
| `settings.appearance.panel-side.right` | (nowy) | Z prawej | |
| `settings.appearance.panel-notify` | (nowy) | Powiadom, gdy znajomy zacznie chodzić | Domyślnie wyłączone. |
| `settings.appearance.panel-notify-about` | (nowy) | Krótki komunikat w oknie WalkLevel. Nad grą nic się nie pokazuje. | |
| `panel.title` | (nowy) | Znajomi | Nagłówek panelu i jego nazwa dostępna. |
| `panel.walking-count` | (nowy) | {liczba} z {razem} {liczba, plural, one {chodzi} few {chodzą} many {chodzi} other {chodzą}} teraz | Podpis nagłówka. |
| `panel.on-list` | (nowy) | Na liście: {liczba} | Podpis nagłówka, gdy nikt nie chodzi. |
| `panel.no-account` | (nowy) | bez konta online | Podpis nagłówka bez konta. |
| `panel.no-account-about` | (nowy) | Tu zobaczysz znajomych: kto teraz chodzi, w co gra i jak rośnie mu poziom. | |
| `panel.no-account-about-2` | (nowy) | Potrzebne konto online (darmowe, na kod zaproszenia). | |
| `panel.account` | (nowy) | Konto online | Przycisk w panelu bez konta. |
| `panel.search` | (nowy) | Szukaj albo zaproś znajomego | Podpowiedź ikony plusa. |
| `panel.collapse` | (nowy) | Zwiń do paska | Podpowiedź ikony; okno zwęża się razem z panelem. |
| `panel.expand` | (nowy) | Rozwiń panel | |
| `panel.field` | (nowy) | Pseudonim | Podpowiedź w polu. |
| `panel.field-aria` | (nowy) | Szukaj wśród znajomych albo zaproś po pseudonimie | |
| `panel.field-about` | (nowy) | Filtruje listę. Pseudonim spoza listy możesz od razu zaprosić. | |
| `panel.invite` | (nowy) | Zaproś „{pseudonim}” do znajomych | Pseudonim spoza listy, co najmniej 3 znaki. |
| `panel.nobody` | (nowy) | Nikt z listy nie pasuje do „{fraza}”. | |
| `panel.empty` | (nowy) | Lista znajomych jest pusta. Kliknij plus i wpisz pseudonim. | |
| `panel.invites` | (nowy) | zaprasza Cię | Wiersz zaproszenia do mnie. |
| `panel.walking-now` | (nowy) | Chodzą teraz · {liczba} | Nagłówek grupy. |
| `panel.others` | (nowy) | Pozostali · {liczba} | Nagłówek grupy (sortowani po krokach tygodnia). |
| `panel.game` | (nowy) | {gra} · {kmh} km/h | Czynność: gra z włączonym „Pokazuj tę grę na koncie online”. |
| `panel.training` | (nowy) | Trening · {kmh} km/h | |
| `panel.in-game` | (nowy) | W grze · {kmh} km/h | Gra ukryta. |
| `panel.walking-pace` | (nowy) | Chodzi · {kmh} km/h | Osoba bez regulaminu z grami (serwer nie podaje trybu). |
| `panel.week` | (nowy) | w tym tygodniu {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} | |
| `panel.xp-session` | (nowy) | +{xp} XP | Licznik przy pasku: XP z bieżącej sesji. |
| `panel.xp-percent` | (nowy) | {procent}% | Licznik przy pasku: postęp do następnego poziomu. |
| `panel.xp-aria` | (nowy) | {xp} XP, {procent}% do poziomu {nastepny} | |
| `panel.person` | (nowy) | {pseudonim} · poziom {poziom} · {ranga} | Podpowiedź wiersza i komunikat awansu w panelu. |
| `panel.started-walking` | (nowy) | {pseudonim} zaczyna chodzić. | Komunikat w oknie WalkLevel przy „Powiadom, gdy znajomy zacznie chodzić”. |
| `panel.status` | (nowy) | Status dla znajomych | Nazwa dostępna menu statusu i tytuł wyboru w Moje konto. |
| `panel.status.all` | (nowy) | Pokazuj grę i tempo | |
| `panel.status.all-about` | (nowy) | Znajomi widzą, że chodzisz, jak szybko i w co grasz (gry z przełącznikiem). | |
| `panel.status.walking` | (nowy) | Pokazuj tylko, że chodzę | |
| `panel.status.walking-about` | (nowy) | Tempo i kroki tak, nazwa gry nie. | |
| `panel.status.invisible` | (nowy) | Niewidoczny | |
| `panel.status.invisible-about` | (nowy) | Znajomi nie widzą, że teraz chodzisz. Wyniki tygodnia zostają. | |
| `panel.about` | (nowy) | Opis dla znajomych (do {liczba} znaków) | Pole w menu statusu; Enter zapisuje. |
| `panel.about-hint` | (nowy) | np. Cel: 5 km dziennie | |
| `panel.menu.profile` | (nowy) | Profil | Menu prawego przycisku na znajomym. |
| `panel.menu.remove` | (nowy) | Usuń ze znajomych | |
| `panel.removed` | (nowy) | Usunięto {pseudonim} ze znajomych | Usunięcie idzie na serwer dopiero po zniknięciu komunikatu. |
| `panel.undo` | (nowy) | Cofnij | |
| `account.error.about-length` | (nowy) | Opis może mieć najwyżej {liczba} znaków. | Ten sam tekst zwraca serwer (400). |

## Dodatki: komunikaty błędów konta online (0.6.2)

Karta błędu (`error-card.svelte`, docs/design.md 8.17): tytuł mówi, czego nie udało się zrobić,
opis (z `account.error.*`) - co się stało i co zrobić. Odświeżenia w tle nigdy nie pokazują karty,
jeśli są już dane do pokazania.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `online.error.friends` | (nowy) | Nie udało się wczytać znajomych | Tytuł karty błędu (zakładka Znajomi, panel znajomych). |
| `online.error.ranking` | (nowy) | Nie udało się wczytać rankingu | |
| `online.error.people` | (nowy) | Nie udało się wczytać listy osób z kontem | |
| `online.next-retry` | (nowy) | Kolejna próba za {sekundy} s | Obok „Spróbuj ponownie”, gdy aplikacja ponawia sama. |

## Dodatki: dzisiaj i okresy kalendarzowe (0.6.2)

Serwer i Historia liczą okresy kalendarzowo: dzisiaj (doba), ten tydzień (od poniedziałku
0:00), ten miesiąc (od 1. dnia). Online - czas polski, Historia - strefa komputera.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `online-profile.today` | (nowy) | Dzisiaj | Karta nad „Ten tydzień” w profilu osoby; tylko gdy serwer podał `dzis`. |
| `panel.today-week` | (nowy) | dziś {dzis} {dzis, plural, one {krok} few {kroki} many {kroków} other {kroki}} · tydzień {tydzien} | Panel znajomych, „Pozostali”, gdy dziś > 0 (inaczej `panel.week`). |

## Dodatki: zwinięty pasek panelu znajomych (0.6.3)

Serwer podaje tylko „idzie teraz” (stan na żywo). Obecności w aplikacji nie ma, więc pasek jej
nie pokazuje. Podpowiedź awatara mówi tyle, ile serwer podał: przy chodzie dalej idzie czynność
(`panel.game`, `panel.training`, `panel.in-game`, bez trybu samo tempo `field.kmh`).

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `panel.bar-walking` | (nowy) | {pseudonim} · idzie teraz | Początek podpowiedzi awatara w pasku, gdy znajomy idzie: „Ola · idzie teraz · World of Warcraft · 3,4 km/h”. |
| `panel.bar-week` | (nowy) | {pseudonim} · w tym tygodniu {kroki} {kroki, plural, one {krok} few {kroki} many {kroków} other {kroki}} | Podpowiedź awatara w pasku, gdy znajomy nie idzie. |
| `panel.bar-count` | (nowy) | {liczba} {liczba, plural, one {osoba idzie} few {osoby idą} many {osób idzie} other {osoby idą}} teraz | Licznik pod przyciskiem rozwijania (kropka + liczba); nazwa dostępna i podpowiedź. Bez licznika, gdy nikt nie idzie. |

## Dodatki: języki (0.6.4)

Wybór języka w Ustawienia > Język (do 0.6.4 w Wygląd i okno). Lista pokazuje języki wbudowane, zainstalowane
instalatorem, pobrane i dostępne w repozytorium WalkLevel. Nowe klucze są po angielsku
(kebab-case), jak cały nowy kod. `{jezyk}` to nazwa języka w nim samym („English”, „Polski”).

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `language.title` | (nowy) | Język aplikacji | Tytuł karty w Ustawienia > Język (0.6.5: było „Język”, jak nazwa kategorii). |
| `language.description` | (nowy) | Język napisów w WalkLevel. Zmiana działa od razu, bez ponownego uruchomienia. | Pod tytułem karty. |
| `language.list` | (nowy) | Języki | Nazwa dostępności listy języków. |
| `language.installed` | (nowy) | Zainstalowany | Podpis języka, który jest na tym komputerze (wbudowany, z instalatora albo pobrany). |
| `language.download` | (nowy) | Do pobrania | Podpis języka z repozytorium, którego nie ma na komputerze. Kliknięcie pobiera i włącza. |
| `language.downloading` | (nowy) | Pobieranie… {procent}% | Podpis w trakcie pobierania. |
| `language.selected` | (nowy) | Wybrany | Podpis wybranego języka (zamiast „Zainstalowany”). |
| `language.in-progress` | (nowy) | tłumaczenie w toku | Dopisek po „ · ”, gdy część tekstów jest jeszcze po polsku. |
| `language.shown-instead` | (nowy) | Wybrany język nie jest jeszcze pobrany, więc teksty są po angielsku. | Pod listą, gdy wybranego języka nie ma na komputerze (np. bez internetu przy pierwszym starcie). |
| `language.downloaded` | (nowy) | Pobrano język: {jezyk} | Komunikat po pobraniu. |
| `language.error.title` | (nowy) | Nie udało się pobrać języka | Tytuł karty błędu. |
| `language.error.offline` | (nowy) | Brak połączenia z internetem. Sprawdź połączenie i spróbuj ponownie. | |
| `language.error.not-published` | (nowy) | Tego języka nie ma jeszcze w repozytorium WalkLevel. | |
| `language.error.status` | (nowy) | Serwer odpowiedział kodem {kod}. Spróbuj ponownie później. | |
| `language.error.address` | (nowy) | Pakiet języka może pochodzić tylko z repozytorium WalkLevel na GitHubie. | |
| `language.error.format` | (nowy) | Pobrany pakiet języka jest uszkodzony. Spróbuj ponownie później. | |
| `language.error.write` | (nowy) | Nie da się zapisać pakietu języka. ({szczegoly}) | |

## Dodatki: menu stopki panelu znajomych (0.6.6)

Menu otwierane ze stopki panelu znajomych (moja odznaka, pseudonim, status). Na górze pozycja
do własnego profilu, pod nią statusy (`panel.status.*`) i opis (`panel.about`).

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `panel.my-profile` | (nowy) | Mój profil | Pierwsza pozycja menu stopki panelu znajomych; otwiera ten sam widok co „Mój profil oczami innych” (`friends.my-profile`). |

## Dodatki: klawisz, który pisze znak (0.6.6)

Ostrzeżenie pod przyciskiem klawisza włączania oraz klawiszy szybciej i wolniej (Ustawienia > Gry
i sterowanie), dopóki wybrany klawisz pisze znak w układzie klawiatury tego komputera. Skróty
działają też w grze, więc taki klawisz przełącza sterowanie przy każdym pisaniu tego znaku, np.
w czacie. Rdzeń skleja dwa zdania: najpierw co klawisz pisze (`key.types-char`,
`key.types-char-other-layout` albo `key.types-space`), potem skutek i rada
(`key.types-toggle` albo `key.types-speed`). `{znak}` to znak w bieżącym układzie
(„ś”, „]”), `{inny_znak}` w innym układzie zainstalowanym w Windows.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `key.types-char` | (nowy) | Ten klawisz pisze znak „{znak}”. | |
| `key.types-char-other-layout` | (nowy) | Ten klawisz pisze znak „{znak}”, a w innym układzie klawiatury na tym komputerze „{inny_znak}”. | Np. „]” w układzie Polski (programisty) i „ś” w układzie Polski (214). |
| `key.types-space` | (nowy) | Ten klawisz pisze odstęp między wyrazami. | Spacja. |
| `key.types-toggle` | (nowy) | Przy każdym wpisaniu tego znaku, także w czacie gry, sterowanie się włączy albo wyłączy. Wybierz klawisz F1–F11 albo kombinację z Ctrl lub Alt. | Pod klawiszem włączania. F12 jest zajęty przez Windows. |
| `key.types-speed` | (nowy) | Przy każdym wpisaniu tego znaku, także w czacie gry, zmieni się poziom Treningu albo prędkość symulatora. Wybierz klawisz F1–F11 albo kombinację z Ctrl lub Alt. | Pod klawiszami szybciej i wolniej. |

## Dodatki: skrót na klawiszu, który ma już inną rolę (0.6.7)

Ostrzeżenie pod przyciskiem klawisza włączania oraz klawiszy szybciej i wolniej (Ustawienia > Gry
i sterowanie), dopóki ten sam fizyczny klawisz jest innym skrótem albo klawiszem chodu lub biegu
w którymś profilu gry (także innej osoby). Przy chodzeniu w takim profilu jedno naciśnięcie robi
dwie rzeczy, a klawisz chodu naciska też sama aplikacja. Rdzeń skleja zdania: najpierw z czym
klawisz się pokrywa (`key.collides-hotkey`, `key.collides-walk`, `key.collides-run`),
na końcu skutek i rada (`key.collides-effect`). `{profile}` to nazwy profili
(`key.collides-profile` albo `key.collides-profile-person`) rozdzielone przecinkami,
`{liczba}` to ich liczba. Gdy klawisz do tego pisze znak, oba ostrzeżenia stoją w jednym bloku.

| Klucz | Obecny tekst | Nowy tekst | Uwaga |
|---|---|---|---|
| `key.collides-hotkey` | (nowy) | To także klawisz {rola, select, toggle {włączania} faster {szybciej} other {wolniej}}. | Dwa skróty na tym samym klawiszu (np. z zapisu sprzed sprawdzania). |
| `key.collides-walk` | (nowy) | {liczba, plural, one {W profilu gry {profile}} few {W profilach gier {profile}} many {W profilach gier {profile}} other {W profilach gier {profile}}} to także klawisz chodu. | |
| `key.collides-run` | (nowy) | {liczba, plural, one {W profilu gry {profile}} few {W profilach gier {profile}} many {W profilach gier {profile}} other {W profilach gier {profile}}} to także klawisz biegu. | |
| `key.collides-profile` | (nowy) | „{profil}” | Nazwa profilu w ostrzeżeniu. |
| `key.collides-profile-person` | (nowy) | „{profil}” ({osoba}) | Profil innej osoby. |
| `key.collides-effect` | (nowy) | Jedno naciśnięcie zrobi wtedy dwie rzeczy naraz. Wybierz inny klawisz. | Na końcu ostrzeżenia. |
