<div align="center">

<img src="docs/images/hero-banner.jpg" alt="PulseDesk — Lokalny Dashboard Czasu, Gier i Zadań" width="100%" />

<br />

# PulseDesk

**100% prywatny, lokalny Dashboard Czasu, Gier i Zadań na Windows 11**  
*Zero chmury • Zero telemetrii • Lokalna baza SQLite • Synchronizacja z Dynamic Island (Windhawk)*

<p>
  <a href="https://github.com/Pietereq/PulseDesk/releases/latest">
    <img src="https://img.shields.io/github/v/release/Pietereq/PulseDesk?style=for-the-badge&color=4C8BF5&label=Wersja" alt="Latest Release" />
  </a>
  <a href="https://github.com/Pietereq/PulseDesk/releases">
    <img src="https://img.shields.io/github/downloads/Pietereq/PulseDesk/total?style=for-the-badge&color=7E57FF&label=Pobrania" alt="Downloads" />
  </a>
  <img src="https://img.shields.io/badge/Windows-11%20x64-0078D6?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 11 x64" />
  <img src="https://img.shields.io/badge/Rust%20%2B%20Tauri%20v2-SQLite-10b981?style=for-the-badge&logo=rust&logoColor=white" alt="Rust + Tauri v2" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/Licencja-MIT-64748b?style=for-the-badge" alt="MIT License" />
  </a>
</p>

<h3>
  <a href="https://github.com/Pietereq/PulseDesk/releases/latest">⬇️ Pobierz instalator Windows (PulseDesk-Setup.exe)</a>
</h3>

</div>

---

## ✨ Podgląd interfejsu

<div align="center">
  <img src="docs/images/dashboard.png" alt="Podgląd dashboardu PulseDesk" width="100%" />
</div>

---

## 🚀 Najważniejsze funkcje

| Moduł | Co potrafi |
| :--- | :--- |
| ⏱️ **Lekki tracker w tle (Rust + Win32)** | Działa po cichu z zasobnika systemowego (z żywym podglądem czasu w tooltipie tray), liczy każdą sekundę dokładnie raz, wygładza szybkie Alt+Tab, zlicza aplikacje uruchomione przed startem i zapisuje wszystko lokalnie w SQLite (`WAL mode`). |
| 🧠 **Inteligentne AFK, Focus Score i Cele** | Wykrywa AFK z uwzględnieniem audio (WASAPI), pełnego ekranu i pada (XInput), kończy sesję na ostatnim ruchu, po powrocie pyta, co robiłeś, oblicza **Focus Score (0–100)**, bloki głębokiej pracy oraz śledzi **dzienne cele, limity i passy (Streaks)**. |
| 🎮 **Auto-wykrywanie gier + okładki** | Automatycznie skanuje lokalne manifesty **Steam** (z okładkami z `librarycache`), **Epic Games** i **Riot Games**, obsługuje własne gry/aktywności offline, scalanie duplikatów i wykluczanie aplikacji (np. Rainmeter). |
| 🌐 **Analiza kart i tytułów okien** | Rozdziela aktywność w Chrome, Edge, Brave, Firefox, Opera, Zen i Vivaldi na konkretne serwisy (po tytule albo dokładnie po domenie z [rozszerzenia](extension/README.md)) oraz pokazuje **Top projekty / tytuły okien** dla każdej aplikacji. |
| 🗂️ **Kategorie, reguły i edycja sesji** | Wbudowane reguły dopasowane do aplikacji na Twoim PC, ręczne dodawanie sesji offline, przycinanie i usuwanie pojedynczych sesji oraz filtr mikro-sesji na dwutorowej Osi czasu dnia. |
| 📅 **Kalendarz zakresu dat i Pory Dnia** | Wybierz dowolny przedział od–do, analizuj rozkład godzinowy `00:00–23:00`, pory dnia, dni tygodnia, **Oś czasu dnia** (ze skrótami `←` / `→`) oraz **Heat-mapę GitHub-style**. |
| 📋 **Kanban + Focus / Pomodoro Timer** | Przeciąganie kart Drag & Drop, archiwizacja, wyszukiwarka/filtry, potwierdzanie usuwania kolumn oraz wbudowany **Focus Timer (25m / 50m / Stoper)** zapisujący czas bezpośrednio na kartach. Timer działa także po zamknięciu okna. |
| ⌨️ **Paleta Komend (`Ctrl+K`) i Auto-Backup** | Szybkie wyszukiwanie aplikacji, zakładek, motywów i akcji pod `Ctrl+K`, skróty `Ctrl+1..6` oraz codzienny automatyczny backup SQLite z bezpiecznym 1-klikowym przywracaniem. |
| 💧 **Opcjonalna pigułka przypomnień** | Dyskretny, przezroczysty overlay na górze ekranu (*Woda, Przerwa dla oczu 20-20-20, Rozciąganie* oraz alerty limitów dziennych) z trybem ciszy w grach pełnoekranowych. Limit ustawiony dla konkretnej gry uprzedza 10 min przed końcem także w pełnym ekranie. |
| 🎨 **6 motywów + Sync z Dynamic Island** | Wybieraj między **Obsidian Pro**, **OLED Carbon**, **Graphite Studio**, **Nordic Slate**, jasnym **Daylight Paper** i **Dynamic Island**, zmieniaj gęstość UI i synchronizuj akcent na żywo z `liveArtColor` z Windhawk. |
| 🔄 **Wbudowany Auto-Updater (GitHub)** | Automatycznie sprawdza nowe wydania na GitHub Releases, pobiera instalator, sprawdza jego rozmiar i sumę SHA-256, a potem aktualizuje aplikację jednym kliknięciem. |

---

## 📦 Instalacja i automatyczne aktualizacje

1. Pobierz najnowszy plik **`PulseDesk-x.y.z-Setup.exe`** ze strony [**Releases**](https://github.com/Pietereq/PulseDesk/releases/latest).
2. Uruchom instalator — instaluje aplikację w przestrzeni użytkownika (`%LOCALAPPDATA%\Programs\PulseDesk`), **bez wymagania uprawnień administratora (UAC)**, dodaje skróty w Menu Start i na Pulpicie oraz wpis w *Aplikacje i funkcje* Windows.
3. **Aktualizacje:** gdy na GitHubie pojawi się nowsza wersja (`v*`), PulseDesk sam wyświetli baner na górze okna (możesz też kliknąć *Sprawdź aktualizacje* w **Ustawieniach** lub w menu **Tray**). Kliknięcie **„Pobierz i zainstaluj”** pobierze nowy instalator i bezpiecznie zaktualizuje aplikację, **zachowując 100% Twojej lokalnej bazy danych SQLite**.

> **Skrót globalny:** w dowolnym momencie naciśnij `Ctrl + Shift + Space` (konfigurowalne w Ustawieniach), aby natychmiast pokazać lub ukryć dashboard.

---

## 🏗️ Architektura

```mermaid
flowchart LR
    subgraph WIN["Windows 11 (Win32 API)"]
        FG["Aktywne okno & proces"]
        AFK["GetLastInputInfo + WASAPI + XInput"]
        GAMES["Steam / Epic / Riot manifesty"]
        WH["Windhawk Registry (liveArtColor)"]
    end

    subgraph CORE["Backend Rust (Tauri v2)"]
        TRK["Tracker Loop (1 Hz)"]
        CLS["Silnik kategorii + Parser kart"]
        DB[("SQLite WAL (%LOCALAPPDATA%)")]
        UPD["GitHub Releases Updater (WinHTTP)"]
        WELL["Wellness Pill Scheduler"]
    end

    subgraph UI["Frontend (React 19 + TS + Tailwind v4)"]
        DASH["Dashboard + Wykresy + Kanban"]
        PILL["Overlay Wellness Pill"]
        TRAY["System Tray + Global Shortcut"]
    end

    FG --> TRK
    AFK --> TRK
    GAMES --> CLS
    TRK --> CLS
    CLS --> DB
    WH --> DASH
    UPD --> DASH
    WELL --> PILL
    DB <--> DASH
    TRAY --> DASH
```

---

## 🔒 100% prywatności — lokalizacja Twoich danych

PulseDesk nie posiada żadnego backendu w chmurze, nie wymaga konta i nie wysyła żadnych statystyk (jedyne dobrowolne połączenie sieciowe to sprawdzanie publicznego API GitHub Releases pod kątem aktualizacji, które możesz wyłączyć jednym kliknięciem w Ustawieniach).

W **Ustawienia → Prywatność** wyłączysz zapisywanie tytułów okien i ustawisz automatyczne usuwanie starej historii. Tytuły pojedynczej aplikacji ukryjesz w jej szczegółach. Opcjonalne rozszerzenie przeglądarki łączy się tylko z `127.0.0.1`.

| Zasób | Lokalizacja na dysku |
| :--- | :--- |
| **Baza danych SQLite** | `%LOCALAPPDATA%\TimeHabitsDashboard\data.db` |
| **Lokalny cache ikon i okładek** | `%LOCALAPPDATA%\TimeHabitsDashboard\assets\` |
| **Eksporty CSV i kopie `.db`** | `Dokumenty\PulseDesk Exports\` |
| **Pliki programu (instalator)** | `%LOCALAPPDATA%\Programs\PulseDesk\` |

---

## 🛠️ Budowanie ze źródeł

Wymagania: **Windows 11 x64**, **Rust (stable)**, **Node.js 20+ LTS**, opcjonalnie **NSIS** (do zbudowania instalatora `.exe`).

```powershell
git clone https://github.com/Pietereq/PulseDesk.git
cd PulseDesk

# Zależności frontendu
npm install

# Budowa produkcyjna (frontend + pulsedesk.exe + instalator NSIS)
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

Gotowe artefakty pojawią się w:
- `src-tauri\target\release\pulsedesk.exe`
- `release-artifacts\PulseDesk-<wersja>-Setup.exe`

### Testy

```powershell
npm run build
cd src-tauri
cargo test
```

Zmienna `PULSEDESK_DATA_DIR` uruchamia program na osobnym folderze danych, bez dotykania Twojej historii.

### Wydawanie nowej wersji (automatyczne GitHub Actions)
Wypchnięcie tagu semver uruchamia workflow [`.github/workflows/release.yml`](.github/workflows/release.yml), który automatycznie buduje `pulsedesk.exe` oraz instalator NSIS i publikuje GitHub Release (który natychmiast wykryje wbudowany updater w aplikacji):

```powershell
# 1. Zaktualizuj wersję w src-tauri/Cargo.toml, src-tauri/tauri.conf.json i package.json
# 2. Wypchnij tag:
git tag v1.0.1
git push origin main --tags
```

---

<div align="center">
  <sub>Zbudowane z ❤️ w Rust, Tauri v2, React i SQLite • <a href="LICENSE">Licencja MIT</a></sub>
</div>
