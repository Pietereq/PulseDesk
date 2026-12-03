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
  <img src="docs/images/dashboard-showcase.jpg" alt="Podgląd dashboardu PulseDesk" width="100%" />
</div>

---

## 🚀 Najważniejsze funkcje

| Moduł | Co potrafi |
| :--- | :--- |
| ⏱️ **Lekki tracker w tle (Rust + Win32)** | Działa po cichu z zasobnika systemowego (System Tray), zużywa ułamek zasobów i zapisuje wszystkie sesje lokalnie w SQLite (`WAL mode`). |
| 🧠 **Inteligentne wykrywanie AFK** | Wykrywa bezczynność przez `GetLastInputInfo`, ale respektuje odtwarzanie audio (WASAPI — np. YouTube/Netflix), pełny ekran i kontrolery (XInput). |
| 🎮 **Auto-wykrywanie gier + okładki** | Automatycznie skanuje lokalne manifesty **Steam** (wraz z okładkami z `librarycache`), **Epic Games** i **Riot Games** oraz wyciąga ikony `.exe` bez łączenia się z internetem. |
| 🌐 **Analiza kart przeglądarki** | Rozdziela aktywność w Chrome, Edge, Brave, Firefox, Opera, Zen i Vivaldi na konkretne serwisy (*YouTube, Twitch, Netflix, Claude, ChatGPT, GitHub, Figma, Spotify Web* itd.). |
| 🗂️ **Kategorie i własne reguły** | Wbudowany podział na *Gry (Steam / Epic / Riot / Inne)*, *Produktywność & Tworzenie* (`Roblox Studio`, `Blender`, `Claude`, `Antigravity`, `VS Code`…), *Aplikacje* (`Discord`, `Spotify`…) i *Rozrywkę* + pełna edycja reguł w UI. |
| 📅 **Kalendarz zakresu dat i Pory Dnia** | Wybierz dowolny przedział od–do (np. *12 lutego → 25 marca*), analizuj rozkład godzinowy `00:00–23:00` (szczyt / najmniej aktywne godziny), pory dnia (*Poranek / Popołudnie / Wieczór / Noc*), dni tygodnia, **Oś czasu dnia** oraz **Heat-mapę GitHub-style**. |
| 📋 **Tablica Zadań (Kanban — styl Trello)** | Przeciąganie kart Drag & Drop między kolumnami, własne kolumny, priorytety, kolorowe etykiety, terminy i **checklisty podzadań** z paskiem postępu. |
| 💧 **Opcjonalna pigułka przypomnień** | Dyskretny overlay w stylu wyspy na górze ekranu (*Woda, Przerwa dla oczu 20-20-20, Rozciąganie*) z globalnym przełącznikiem **ON/OFF** i trybem ciszy w grach pełnoekranowych. |
| 🎨 **6 motywów + Sync z Dynamic Island** | Wybieraj między **Obsidian Pro**, **OLED Carbon**, **Graphite Studio**, **Nordic Slate**, jasnym **Daylight Paper** i **Dynamic Island**, zmieniaj gęstość UI i synchronizuj akcent na żywo z `liveArtColor` z Windhawk. |
| 🔄 **Wbudowany Auto-Updater (GitHub)** | Automatycznie sprawdza nowe wydania na GitHub Releases, wyświetla elegancki baner z opisem zmian, pobiera instalator z paskiem postępu i aktualizuje aplikację jednym kliknięciem. |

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

### Wydawanie nowej wersji (automatyczne GitHub Actions)
Wypchnięcie tagu semver uruchamia workflow [`.github/workflows/release.yml`](.github/workflows/release.yml), który automatycznie buduje `pulsedesk.exe` oraz instalator NSIS i publikuje GitHub Release (który natychmiast wykryje wbudowany updater w aplikacji):

```powershell
# 1. Zaktualizuj wersję w src-tauri/Cargo.toml, src-tauri/tauri.conf.json, src-tauri/app.rc i package.json
# 2. Wypchnij tag:
git tag v1.0.1
git push origin main --tags
```

---

<div align="center">
  <sub>Zbudowane z ❤️ w Rust, Tauri v2, React i SQLite • <a href="LICENSE">Licencja MIT</a></sub>
</div>
