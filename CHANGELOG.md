# Changelog — PulseDesk

Wszystkie istotne zmiany w projekcie **PulseDesk** są dokumentowane w tym pliku.

---

## [1.3.0] — Dokładny czas, prywatność i limity gier (2026-12-29)

Największa zmiana dotyczy tego, co w PulseDesk najważniejsze: **czas jest teraz liczony dokładnie**. Do tego dochodzi pytanie „Co robiłeś?” po powrocie do komputera, limity dla konkretnych gier i więcej kontroli nad prywatnością.

### ✨ Nowości

- **„Co robiłeś?” po powrocie:** po dłuższej nieobecności PulseDesk zapyta, co robiłeś. Możesz dopisać spotkanie, naukę lub telefon albo odrzucić ten czas. Próg ustawisz w *Ustawienia → Śledzenie*.
- **Limity dla konkretnych gier i aplikacji:** ustawisz je w szczegółach aplikacji. Ostrzeżenie z dźwiękiem pojawia się 10 minut przed końcem i po przekroczeniu limitu, także w trybie pełnoekranowym.
- **Zakładka „Nieprzypisane”:** pokazuje aplikacje bez kategorii. Jedno kliknięcie porządkuje też ich dotychczasową historię.
- **Prywatność:** możesz wyłączyć zapisywanie tytułów okien, dla wszystkich aplikacji lub tylko wybranych, oraz włączyć automatyczne usuwanie starej historii.
- **Rozszerzenie przeglądarki (opcjonalne):** rozpoznaje strony po domenie zamiast po tytule karty i łączy się tylko z Twoim komputerem. Domyślnie wyłączone, [instrukcja instalacji](https://github.com/Pietereq/PulseDesk/blob/main/extension/README.md).

### ⏱️ Dokładniejszy pomiar czasu

- **Koniec z czasem naliczanym na pulpicie:** pulpit Windows nie jest już traktowany jak pełny ekran, więc nie blokuje wykrywania AFK.
- **Sesja kończy się na ostatnim ruchu**, a nie dopiero po upływie progu AFK. Czas uśpienia komputera się nie liczy.
- **Każda sekunda liczy się raz:** sumy na Przeglądzie, w kategoriach, rankingu i celach są ze sobą zgodne, także dla starszej historii.
- **Aplikacje w tle** widać na osi czasu, ale nie zawyżają aktywnego użycia.
- **„Top projekty”** liczą czas każdego tytułu okna osobno.

### 🐛 Naprawione

- **Focus Timer** działa po zamknięciu okna i daje znać, gdy czas minie. Po ponownym uruchomieniu programu wraca wstrzymany.
- **Aktualizacje:** przed instalacją sprawdzany jest rozmiar i suma SHA-256 pliku, a informacja o nowej wersji czeka na otwarcie okna.
- **Przywracanie kopii:** gdy się nie powiedzie, dotychczasowe dane zostają na miejscu.
- **Codzienna kopia zapasowa** powstaje też wtedy, gdy program działa bez przerwy przez wiele dni.
- **Rozpoznawanie stron:** przypadkowe słowo w tytule karty nie przypisuje już strony do złego serwisu.

### 🔧 Dla programistów

- Podzielono `db.rs` i `SettingsPage.tsx` na mniejsze moduły, a logikę sesji wydzielono do `session_engine.rs`.
- Przybyło testów (z 7 do 45). Uruchamiają się przy każdym wypchnięciu i przed każdym wydaniem.
- Zmienna `PULSEDESK_DATA_DIR` uruchamia program na osobnym folderze danych.

### 📦 Przed aktualizacją

- Baza danych dostosuje się sama przy pierwszym uruchomieniu, a historia zostaje.
- Sumy za poprzednie dni mogą być **niższe niż wcześniej**, bo nakładające się sesje nie liczą się już podwójnie.
- Czasu, który starsze wersje naliczyły podczas nieobecności, nie da się odjąć automatycznie.

---

## [1.2.3] — Odświeżony, minimalistyczny interfejs Przeglądu i paska bocznego (2026-12-09)

### 🎨 Design i typografia

- **Nowy system tokenów kolorystycznych i typografii (`theme.css`):**
  - Zdefiniowano font monospaced `Cascadia Mono / Cascadia Code` dla wszystkich liczników czasu i statystyk.
  - Dodano stonowane tokeny semantyczne (`--pos`, `--warn`, `--neg`, z oddzielną paletą dla jasnego motywu *Daylight Paper*) oraz neutralną skalę wykresów (`--chart-n1`–`--chart-n4`) dopasowaną automatycznie do każdego motywu.
  - Dodano spójny focus ring (`:focus-visible`) dla nawigacji klawiaturą.
- **Odchudzony, spokojniejszy pasek boczny (`Sidebar.tsx`) i nagłówki (`App.tsx`):**
  - Krótsze, czytelniejsze tytuły zakładek (`Przegląd`, `Oś czasu`, `Statystyki`, `Gry i aplikacje`, `Tablica zadań`, `Ustawienia`) i jednolita wysokość przycisków nawigacji z cieńszymi ikonami (`strokeWidth={1.5}`).
  - Nowa sekcja *Podsumowania → Wrapped*, ulepszona karta aktywnej sesji (*Teraz / Bezczynność / Wstrzymano* z wyraźnym licznikiem `20px font-mono`) oraz czystszy przełącznik motywów z oznaczeniem połączenia Windhawk.
- **Przebudowany widok Przeglądu (`OverviewPage.tsx`):**
  - Wykres *Aktywność dzień po dniu* wyróżnia teraz produktywność kolorem akcentu (`--c1`) na tle neutralnej skali pozostałych aktywności, dzięki czemu od razu widać balans pracy i reszty dnia.
  - Spokojniejsze karty KPI, poprawna odmiana polskich liczebników (`blok / bloki / bloków`, `dzień / dni`), czystsze paski celów (*Cele na dziś*) oraz listy *Najczęściej używane* i *Otwarte zadania* z subtelnymi liniami podziału.

---

## [1.2.2] — Zero-WebView Tray Daemon (0 MB WebView2 RAM w zasobniku!) (2026-12-08)

### ⚡ Architektura Zero-WebView w tle

- **0 MB WebView2 RAM po zamknięciu do zasobnika (tray):**
  - Usunięto statycznie uruchamiane okna z `tauri.conf.json` (`windows: []`).
  - Zarówno główny dashboard (`main`), jak i pigułka przypomnień (`wellness-pill`) są **tworzone dynamicznie dopiero w momencie otwarcia** i **całkowicie niszczone (`destroy()`) przy zamknięciu/schowaniu do traya**.
  - Gdy PulseDesk pracuje w zasobniku systemowym (albo startuje z Windows z `--minimized`), **wszystkie 7 procesów `msedgewebview2.exe` znika całkowicie (0 MB RAM)** — w pamięci zostaje wyłącznie natywny demon Rust (`pulsedesk.exe`, ~10 MB RAM, 0% CPU), który śledzi czas, obsługuje tray, skrót globalny, Windhawk i harmonogram przypomnień.
  - Wyłączono też zbędne moduły Edge w otwartym WebView2 (`--disable-features=msSmartScreenProtection,msEdgeOnRamp,Translate --disable-background-networking --disable-sync`).

---

## [1.2.1] — Naprawa wycieku pamięci WebView2 (z ~3,2 GB do ~50–90 MB) i 0% CPU w trayu (2026-12-08)

### 🐛 Krytyczna optymalizacja RAM i CPU

- **Usunięcie wycieku pamięci i CPU w Recharts (`react-smooth`):**
  - Wyłączono ponowne animacje SVG (`isAnimationActive={false}`) na wykresach w *Przegląd* i *Statystyki*, dodano `React.memo` oraz `useMemo` na tablicach danych wykresów. Wcześniej ponowne renderowanie co 2 s przy ukrytym oknie kumulowało animacje w stercie V8 aż do limitu 3–4 GB RAM.
- **Odizolowanie licznika na żywo (`tracker:live-status`) od głównego drzewa UI:**
  - Zdarzenia co 2 s odbiera teraz wyłącznie komponent `Sidebar` — główne wykresy i zakładki przestały się przerenderowywać co 2 sekundy.
- **Pełne uśpienie UI i blokada IPC, gdy okno jest ukryte w zasobniku (tray):**
  - Backend Rust (`tracker.rs`, `lib.rs`) wysyła zdarzenia `tracker:live-status` oraz `theme:accent-updated` **wyłącznie do aktywnych, widocznych okien** (`is_window_active` + `emit_to`).
  - Po schowaniu okna do traya frontend zatrzymuje okresowe odświeżanie (`setInterval`) i zwalnia drzewo wykresów SVG, a po ponownym otwarciu okna natychmiast odświeża wszystkie dane.
  - Poprawiono czyszczenie asynchronicznych listenerów `listen(...)` w `App.tsx`, `Sidebar.tsx` i `pill-main.tsx`.

---

## [1.2.0] — PulseDesk Wrapped (Tygodniowy / Miesięczny / Roczny) i Centrum Powiadomień (2026-12-06)

### ✨ Nowe funkcje

- **PulseDesk Wrapped (w stylu Spotify Wrapped):**
  - Interaktywny 6-slajdowy raport podsumowujący aktywność za **Tydzień**, **Miesiąc** lub **Rok** (z przełączaniem wstecz na wcześniejsze okresy i nawigacją klawiaturą `←` / `→` / `Esc`).
  - Slajdy: *Łączny czas i trend %*, *Dominująca kategoria + Focus Score + bloki Deep Work*, *Podium Top 5 Aplikacji*, *Strefa Gier z okładkami Steam/Epic/Riot*, *Twój Chronotyp (Nocny Marek / Poranny Skowronek / Popołudniowy Sprinter / Wieczorny Strateg) i rekordy*, oraz *Karta Profilu (Archetyp)* z 1-klikowym kopiowaniem podsumowania **Markdown**.
  - Dostępny w dowolnym momencie z paska bocznego (*Podsumowania Wrapped*), dzwonka powiadomień oraz Palety Komend (`Ctrl+K`).
- **Centrum Powiadomień (ikona dzwonka w prawym górnym rogu):**
  - Automatycznie informuje z licznikiem nieprzeczytanych o gotowym raporcie tygodniowym (pod koniec tygodnia / po zamkniętym tygodniu), miesięcznym, rocznym oraz o dostępnych aktualizacjach z GitHub Releases.
  - Stan przeczytania powiadomień zapisywany jest lokalnie w SQLite (`notification_reads`).
- **Optymalizacja rozmiaru buildów lokalnych:**
  - Dodano `[profile.dev]` z `debug = 0` i `incremental = false` w `src-tauri/Cargo.toml`, redukując rozmiar folderu `target\debug` z ~10 GB do ułamka tego rozmiaru.

---

## [1.1.2] — Rejestrator skrótów klawiszowych (Click-to-Record) (2026-12-06)

### ✨ Ulepszenia

- **Rejestrator skrótów klawiszowych (`ShortcutRecorder`):**
  - Zamiast ręcznego wpisywania tekstu w *Ustawienia → Śledzenie i Cele*, wystarczy **kliknąć pole skrótu i nacisnąć wybraną kombinację klawiszy** (np. `Ctrl+Shift+P`, `Alt+Q`, `F9`).
  - Na czas nagrywania stary globalny skrót jest tymczasowo zawieszany (więc jego wciśnięcie nie chowa okna), a przechwytywanie używa fizycznych kodów klawiszy (`KeyboardEvent.code`, dzięki czemu `Ctrl+Alt+A` działa poprawnie również z polskim układem klawiatury).
  - Obsługa anulowania (`Esc`), przywracania domyślnego `Ctrl+Shift+Space`, wyłączania skrótu (`X`) oraz automatycznego cofnięcia UI, jeśli dany skrót jest już zajęty przez Windows.

---

## [1.1.1] — Niezawodność Przypomnień Wellness i Ustawień (2026-12-04)

### 🐛 Poprawki i ulepszenia

- **Naprawa funkcji „Drzemka (+10 min)” (Snooze):** kliknięcie drzemki wcześniej zerowało licznik i po 10 minutach odliczało od nowa cały interwał (np. 10 + 45 min); teraz po upływie 10 minut przypomnienie pojawia się natychmiast.
- **Naprawa wykrywania pełnego ekranu (DND) dla zmaksymalizowanych okien:** sprawdzanie `IsZoomed(hwnd) == 0` zapobiega fałszywemu traktowaniu zmaksymalizowanego Chrome, Discorda czy VS Code jako pełnego ekranu (np. przy ukrytym pasku zadań lub modach Windhawk), dzięki czemu przypomnienia nie są niepotrzebnie blokowane.
- **Eliminacja blokady pigułki (`current_pill` deadlock) i ochrona okna przed zamknięciem:**
  - Przechwytywanie `CloseRequested` (np. `Alt+F4`) na oknie `wellness-pill` — ukrywa okno i czyści stan zamiast trwale je niszczyć.
  - Automatyczna samonaprawa stanu w pętli trackera, jeśli okno pigułki stało się niewidoczne.
  - Podgląd testowy (**„Przetestuj pigułkę”**) nie może już przypadkowo wyciszyć prawdziwych przypomnień na cały dzień.
  - Poprawiono wybudzanie okna na wierzchu (`unminimize` + `set_always_on_top(true)` + ponowna emisja zdarzenia po wybudzeniu WebView2).
- **Koniec z „resetowaniem” ustawień i interwałów:**
  - `save_settings` nie modyfikuje rejestru autostartu bez potrzeby, a przełączenie motywu zawsze pobiera najświeższe ustawienia z backendu (brak nadpisywania ostatnio zmienionych opcji).
  - Kontrolowane pola interwałów przypomnień (`1–480 min` zamiast wymuszanego minimum `5 min`), zapisujące się na `Enter` i `onBlur` z potwierdzeniem toastem.
- **Podgląd na żywo w zakładce *Przypomnienia*:**
  - Pasek statusu (Aktywne / Wyciszone na dziś z przyciskiem **„Odcisz teraz”** / Wstrzymane przez pełny ekran) oraz licznik odliczający na żywo **„Za Xm Ys” / „Drzemka: Xm Ys”** przy każdym aktywnym przypomnieniu.

---

## [1.1.0] — Power-User Overhaul (2026-12-04)

Kompleksowy pakiet ulepszeń zaprojektowany na bazie krytycznego audytu UX/produktu dla wymagających użytkowników trackerów czasu.

### ✨ Nowe funkcje

- **Wygładzanie szybkiego Alt+Tab (`mergeGapSec`) i filtr mikro-sesji:**
  - Backend Rust (`tracker.rs`) automatycznie scala powroty do tej samej aplikacji w konfigurowalnym oknie czasu (domyślnie `25s`) i odrzuca przypadkowe `< 2s` przełączenia okien.
  - Oś czasu dnia posiada przełącznik **„Ukryj mikro-sesje (<15s)”** (włączony domyślnie).
- **Pełne zarządzanie sesjami i scalanie duplikatów aplikacji:**
  - Dodawanie sesji ręcznie (**„+ Dodaj sesję ręcznie”**) na osi czasu (np. czas offline, spotkania, czytanie).
  - Przycinanie czasu trwania (edycja inline) oraz usuwanie pojedynczych sesji na osi czasu i w oknie szczegółów aplikacji.
  - **Scalanie duplikatów aplikacji (`Scal duplikat`)** w oknie szczegółów — transakcyjne przeniesienie całej historii sesji z duplikatu do aplikacji docelowej.
- **Dwuwarstwowa Oś czasu dnia (Dual-Track):**
  - Sesje wykryte sprzed startu aplikacji (`Przed startem`) renderują się na osobnym, subtelnym dolnym torze zamiast zasłaniać aktywne sesje pierwszoplanowe, z własnym przełącznikiem widoczności.
- **Focus Score (0–100), Trendy Produktywności i Wnioski:**
  - Nowa karta KPI **Focus Score** uwzględniająca udział produktywności oraz liczbę bloków głębokiej pracy (`>= 25 min`), oddzielna delta produktywności oraz pasek automatycznych wniosków z okresu na stronie *Przegląd*.
- **Dzienne Cele, Limity Czasu i Passy (Streaks):**
  - Nowa tabela SQLite `goals` obsługująca cele minimalne (`min_daily`) oraz limity maksymalne (`max_daily`) z obliczaniem passy kolejnych dni (do 60 dni wstecz).
  - Podgląd pasków postępu i pass na stronie *Przegląd* + pełne zarządzanie w Ustawieniach + opcjonalny alert **Pigułką Wellness** po przekroczeniu limitu dziennego.
- **Focus / Pomodoro Timer połączony z tablicą Kanban:**
  - Przycisk **„▶ Pracuj”** na każdej karcie Kanban uruchamia pływający **FocusTimerBar** (`Pomodoro 25m` / `Deep 50m` / `Stoper`).
  - Po zakończeniu zapisuje przepracowany czas w kolumnie `kanban_cards.tracked_seconds` i wyświetla licznik `⏱` bezpośrednio na karcie oraz w jej edytorze.
- **Bezpieczeństwo i filtry w tablicy Kanban:**
  - Modal potwierdzający przed usunięciem kolumny z dokładną liczbą kart (ochrona przed przypadkowym `ON DELETE CASCADE`).
  - Pełna obsługa **Archiwizuj / Przywróć z archiwum** + pasek wyszukiwania i filtrowania (tekst, priorytet, etykieta).
- **Top Projekty / Tytuły okien w szczegółach aplikacji:**
  - Karta **„Top projekty / tytuły okien w zakresie”** agregująca czas spędzony w konkretnych plikach, repozytoriach, stronach lub projektach.
- **Paleta Komend (`Ctrl+K`) i skróty klawiszowe:**
  - Szybka paleta `Ctrl+K` (nawigacja między zakładkami, skok do dowolnej aplikacji, zmiana motywu, pauza trackera, skan gier/aplikacji, sprawdzanie aktualizacji).
  - Skróty `Ctrl+1..6` dla zakładek oraz `←` / `→` do zmiany dni na Osi czasu.
- **Dynamiczny Tooltip w zasobniku (System Tray):**
  - Ikona w trayu na bieżąco aktualizuje dymek: `PulseDesk • Dzisiaj: Xg Ym • Aktywne: <Aplikacja> (Zm)` (oraz stany `Wstrzymane` / `AFK`).
- **Biblioteka Aplikacji i Gier:**
  - Przełącznik **„Ukryj nieużywane (0s)”** (domyślnie włączony w *Wszystkie*, wyłączony w *Gry*, aby nowo zeskanowane gry były od razu widoczne).
  - Modal **„+ Dodaj własną”** do dodawania własnych gier spoza launcherów (np. GOG) lub aktywności offline.
- **Przebudowane Ustawienia (5 zakładek + 100% Auto-Save) oraz Auto-Backup SQLite z przywracaniem:**
  - Długa strona ustawień podzielona na 5 przejrzystych zakładek: *Wygląd*, *Śledzenie i Cele*, *Reguły i Wykluczenia*, *Przypomnienia*, *Dane i Aktualizacje*.
  - Wszystkie przełączniki i pola zapisują się automatycznie bez szukania przycisku „Zapisz”.
  - **Automatyczny dzienny backup SQLite** (`VACUUM INTO`) przy starcie z rotacją ostatnich `N` kopii (domyślnie 7) oraz lista kopii z **bezpiecznym 1-klikowym przywracaniem** (tworzącym wcześniej kopię `pre_restore_*.db`).

---

## [1.0.5] — Wykluczanie aplikacji, poprawka skanera gier i filtr reguł PC (2026-12-03)

- Dodano wykluczanie wybranych aplikacji z liczenia i wykresów (`is_ignored`, np. Rainmeter, Wallpaper Engine) z poziomu biblioteki, szczegółów aplikacji i Ustawień.
- Naprawiono działanie przycisku **„Skanuj gry”** — wykryte gry Steam/Epic/Riot zapisywane są bezpośrednio w SQLite i pojawiają się od razu w zakładce *Gry*.
- Przefiltrowano listę reguł kategoryzacji, aby domyślnie wyświetlała tylko reguły pasujące do aplikacji faktycznie obecnych na komputerze.

## [1.0.4] — Zliczanie aplikacji uruchomionych przed startem + poprawka Wellness Pill (2026-12-03)

- Dodano skanowanie i bezpieczne (bez podwójnego naliczania czasu) doliczanie aplikacji uruchomionych przed startem PulseDesk.
- Naprawiono czarne tło wokół zaokrąglonej pigułki powiadomień Wellness Pill (prawdziwa przezroczystość okna overlay).

## [1.0.3] — Naprawa synchronizacji kolorów z Windhawk Dynamic Island (2026-12-03)

- Naprawiono odczyt `liveArtColor` / `liveArtColor2` z rejestru Windhawk (odpytywanie co 300 ms, poprawny format `0xAARRGGBB` i natychmiastowa aktualizacja zmiennych CSS).

## [1.0.2] — 6 profesjonalnych motywów i przebudowa UI (2026-12-03)

- Wprowadzono 6 dopracowanych motywów (*Obsidian Pro*, *OLED Carbon*, *Graphite Studio*, *Nordic Slate*, jasny *Daylight Paper*, *Dynamic Island*) + przełącznik gęstości interfejsu.

## [1.0.1] — Statyczne linkowanie WebView2Loader w wydaniach GitHub Actions (2026-12-03)

- Rozwiązano błąd braku `WebView2Loader.dll` u użytkowników pobierających `pulsedesk.exe` z GitHub Releases poprzez statyczne budowanie MSVC na CI oraz dołączenie DLL do instalatora NSIS.

## [1.0.0] — Pierwsze wydanie publiczne (2026-12-03)

- Pierwsza kompletna wersja lokalnego dashboardu czasu, gier (Steam/Epic/Riot), kart przeglądarki, tablicy Kanban, pigułki Wellness oraz wbudowanego Auto-Updatera.
