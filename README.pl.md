<p align="center">
  <a href="README.md">English</a> &nbsp;|&nbsp;
  <b>🌐 Polski</b> &nbsp;|&nbsp;
  <a href="README.de.md">Deutsch</a> &nbsp;|&nbsp;
  <a href="README.ru.md">Русский</a>
</p>

# Vodka Battlemage

> **Warstwa kompatybilności dla Windows zoptymalizowana pod Intel Arc B580 / B570 (Xe2 Battlemage) oraz prosty launcher 1-klik — społecznościowy fork [skuza-oss/vodka](https://github.com/skuza-oss/vodka) / `larp`.**

[![Najnowsze wydanie](https://img.shields.io/github/v/release/popeyexgamer-dev/vodka-battlemage?label=Wydanie&color=00C7FD)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest)
[![Pobrania](https://img.shields.io/github/downloads/popeyexgamer-dev/vodka-battlemage/total?label=Pobrania&color=2ea44f)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases)
[![Licencja: GPL v3](https://img.shields.io/badge/Licencja-GPLv3-blue.svg)](LICENSE)
[![Platforma: Windows x64](https://img.shields.io/badge/Platforma-Windows%2010%2F11%20x64-0078D6.svg)](#wymagania)
[![Docelowe GPU: Intel Arc B580 / B570](https://img.shields.io/badge/GPU-Intel%20Arc%20B580%20%2F%20B570-00C7FD.svg)](#optymalizacje-dla-intel-arc-battlemage)

---

## ⚠️ Ważna informacja prawna i zastrzeżenia

- **TYLKO DLA ORYGINALNYCH, LEGALNIE POSIADANYCH KOPII GRY:**  
  To repozytorium, jego kod źródłowy oraz instalatory **NIE zawierają żadnych plików gry, kodu gry, zasobów, zapisów, pamięci podręcznej ani obejść DRM**. Musisz posiadać własną, legalnie nabytą kopię gry.
- **BRAK GWARANCJI I ODPOWIEDZIALNOŚCI (AS-IS):**  
  Oprogramowanie jest udostępniane w stanie takim, w jakim jest (**„AS IS”**), bez jakiejkolwiek gwarancji, zgodnie z licencją **GNU General Public License v3.0 lub nowszą**. Autorzy i współtwórcy **NIE ponoszą żadnej odpowiedzialności** za szkody, utratę danych, uszkodzenie zapisów, problemy sprzętowe/sterownikowe ani inne skutki używania tego oprogramowania. Używasz całkowicie na własne ryzyko.
- **NIEZALEŻNY PROJEKT SPOŁECZNOŚCIOWY:**  
  Projekt nie jest powiązany, wspierany, sponsorowany ani zatwierdzony przez Rockstar Games, Take-Two Interactive, Microsoft, Intel Corporation, AMD ani NVIDIA. Wszystkie znaki towarowe należą do ich właścicieli.

Szczegóły: [DISCLAIMER.md](DISCLAIMER.md), [LICENSE](LICENSE) oraz [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

---

## 🚀 Szybki start (3 kroki)

1. **Pobierz:** Ściągnij **`VodkaBattlemage-Setup-v1.2.0.exe`** (oraz `SHA256SUMS.txt`) z zakładki [**Najnowsze wydanie (Latest Release)**](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest).
2. **Zainstaluj:** Uruchom instalator (instaluje się w katalogu użytkownika `%LOCALAPPDATA%\VodkaBattlemage`, bez uprawnień administratora).
3. **Graj:**
   - Uruchom **Vodka Battlemage** z Pulpitu lub Menu Start.
   - Karta graficzna, VRAM, procesor i RAM są **wykrywane automatycznie** (dedykowane profile dla **Intel Arc B580** i **Intel Arc B570**, oraz automatyczne wsparcie dla innych Intel Arc, AMD Radeon i NVIDIA RTX).
   - Kliknij **Wybierz folder...** i wskaż swój folder z oryginalną kopią gry (zawierający `game_scarlett_master.exe` lub podfolder `game\`).
   - Kliknij **ZAINSTALUJ BIBLIOTEKI I URUCHOM** — launcher automatycznie pobierze i zweryfikuje sumą SHA-256 oficjalne biblioteki (**Microsoft Direct3D 12 Agility SDK**, **Intel XeSS 3.0.2 + XeSS Frame Generation + XeLL** oraz **SDL3**) prosto od ich wydawców, po czym zamknie się i uruchomi grę.

---

## ✨ Funkcje

- **Prosty, przejrzysty launcher graficzny (`VodkaBattlemage.exe`):**
  - Natywna aplikacja Windows x64 (nie wymaga .NET, WebView2 ani Node.js).
  - **4 języki interfejsu (`EN | PL | DE | RU`)** — domyślnie angielski, błyskawiczna zmiana w górnym pasku.
  - **Zero obciążenia w tle:** launcher automatycznie zamyka się w chwili uruchomienia gry, oddając 100% zasobów GPU i VRAM grze.
  - **Wbudowany import zapisów gry:** dodaj folder z zapisem lub archiwum `.zip` jednym kliknięciem (automatyczne wykrywanie struktury zapisu i automatyczna kopia zapasowa obecnych zapisów do `saves.bak_<czas>`), plus przycisk **Otwórz folder zapisów**.
  - **Wbudowany moduł aktualizacji:** sprawdza GitHub Releases przy starcie i wyświetla wyraźny **czerwony baner na górze ekranu głównego**, gdy pojawi się nowa wersja.
  - **Automatyczne wykrywanie sprzętu:** odczytuje model GPU/VRAM przez DXGI, procesor i RAM, automatycznie dobierając budżet streamingu (`4200 MB` dla Arc B580 12 GB, `3600 MB` dla Arc B570 10 GB), upscaler, Frame Generation i liczbę wątków.
  - **Zalecany tryb ekranu (`borderless`):** wyraźna zielona podpowiedź w launcherze (najrówniejszy frame pacing XeSS FG 2x, mniej przycięć i błyskawiczny Alt+Tab na Windows 11 / Intel Arc).
  - **3 gotowe profile uruchomieniowe:**
    1. **FrameGen 2x (Zalecane):** profil Series S, 720p→1080p XeSS Quality (`0.6667`) + Intel XeSS Frame Generation 2x + XeLL.
    2. **Natywny (bez FG):** profil Series S, 720p→1080p XeSS Quality (`0.6667`) z najniższym opóźnieniem.
    3. **1080p Natywny + FG 2x:** profil Series X, XeSS Native AA (`1.0`) + wyostrzanie (`0.2`) + XeSS FG 2x (zalecane dla Arc B580).
  - **Gotowe do gry na czystym komputerze:** automatycznie tworzy foldery zapisów i pamięci podręcznej oraz przygotowuje zoptymalizowany `settings.ini` dla Intel Arc przy pierwszym uruchomieniu (nigdy nie nadpisuje istniejących ustawień użytkownika).

---

## 🔧 Optymalizacje dla Intel Arc Battlemage (względem bazowego `vodka v0.7.3`)

Ten fork skupia się na maksymalnej stabilności i poprawnej grafice na kartach **Intel Arc B580 (12 GB)** i **Intel Arc B570 (10 GB)** (Xe2 Battlemage):

- **Odpinanie mesh pipeline (`mesh_rest.rs`):** odpina potoki mesh lekkim potokiem VS przed kolejną pracą (`LARP_MESH_REST=Bind`), eliminując błędy `DXGI_ERROR_DEVICE_REMOVED` (`0x887A0005` / `0x887A0006`) i page fault w `ExecuteIndirect` na Intel Arc.
- **Zarządzanie listami komend i PSO pod Intel Arc:** bezpieczne limity (`LARP_LIST_CUT=256`, `LARP_LIST_CUT_MESH=16`, `LARP_ALLOCATOR_PER_LIST=1`, `LARP_ASYNC_COMPUTE=0`, `LARP_CUT_PSO_PRELOAD=1`, `LARP_WARM_SIBLINGS=1`, `LARP_IN_WORLD_PIPELINE_WORKERS=1`) zapobiegające crashom przy zmianie lokacji i zawieszeniom GPU.
- **Poprawki wody, szyb i czarnych kafelków 8×8 (`intel-forms-v3`):**
  - Reguły Wave32 / `ConsoleBranches` / `WaveWide` / `idle_lds_reads` dla shaderów wody i odbić.
  - Bariery `GroupMemoryBarrier()` w 19 nadpisanych shaderach compute `groupshared` oraz strażniki `[branch]` `COMMITTED_TRIANGLE_HIT` wokół wywołań `RayQuery.Committed*()` na Xe2.
  - Poprawki `INTEL_TABLE_ATOMICS` (`t255` `SLOT_STRIDES`) oraz `lds_wave_fence`.
- **Natywne wsparcie Intel XeSS 3.0.2 + XeSS Frame Generation 2x + XeLL** (w tym poprawka weryfikacji podpisu WHQL dla `libxell.dll`).

---

## 💻 Wymagania

- **System:** Windows 10 lub Windows 11 (64-bit)
- **Biblioteki systemowe:** Microsoft Visual C++ 2015–2022 Redistributable (x64)
- **Karta graficzna:** zalecane Intel Arc B580 (12 GB) / Intel Arc B570 (10 GB) z najnowszymi sterownikami Intel Arc; obsługiwane także karty AMD Radeon i NVIDIA RTX (D3D12 SM 6.6 / Resource Binding Tier 3)
- **Procesor:** x86-64-v3 z AVX2 (zalecane 8+ wątków)
- **RAM:** minimum 16 GB (zalecane 24–32 GB)
- **Gra:** własna, legalnie posiadana kopia Xbox Series (`game_scarlett_master.exe`)

---

## 🏗️ Kompilacja ze źródeł (GPL-3.0-or-later)

Pełny kod źródłowy zmodyfikowanej warstwy (`vodka.exe`) oraz launchera (`VodkaBattlemage.exe`) znajduje się w tym repozytorium na licencji **GPL-3.0-or-later**:

```powershell
# 1. Kompilacja warstwy kompatybilności (vodka.exe)
cargo build --release -p larp

# 2. Kompilacja launchera graficznego (VodkaBattlemage.exe)
cargo build --release --manifest-path apps/battlemage-launcher/Cargo.toml
```

---

## 📜 Licencje i podziękowania

- **Vodka Battlemage** jest udostępniany na licencji **GNU General Public License v3.0 lub nowszej** ([LICENSE](LICENSE)).
- Bazowa warstwa kompatybilności: **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (`v0.7.3`) oraz społeczność **`larp`**.
- Składniki runtime pobierane automatycznie przez `scripts/get-runtimes.ps1` podlegają licencjom swoich wydawców (zobacz [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
