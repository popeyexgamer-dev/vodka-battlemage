<p align="center">
  <a href="README.md">English</a> &nbsp;|&nbsp;
  <b>🌐 Polski</b> &nbsp;|&nbsp;
  <a href="README.de.md">Deutsch</a> &nbsp;|&nbsp;
  <a href="README.ru.md">Русский</a>
</p>

# Vodka Battlemage

> **Warstwa kompatybilności dla Windows (Silnik v2.0) zoptymalizowana pod Intel Arc B580 / B570 (Xe2 Battlemage) oraz prosty launcher 1-klik — społecznościowy fork GPL-3.0 oparty na [battlemage-unified](https://github.com/fuadaljami/battlemage-unified), [skuza-oss/vodka](https://github.com/skuza-oss/vodka) i `larp`.**

[![Najnowsze wydanie](https://img.shields.io/github/v/release/popeyexgamer-dev/vodka-battlemage?label=Wydanie&color=00C7FD)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest)
[![Pobrania](https://img.shields.io/github/downloads/popeyexgamer-dev/vodka-battlemage/total?label=Pobrania&color=2ea44f)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases)
[![Licencja: GPL v3](https://img.shields.io/badge/Licencja-GPLv3-blue.svg)](LICENSE)
[![Platforma: Windows x64](https://img.shields.io/badge/Platforma-Windows%2010%2F11%20x64-0078D6.svg)](#wymagania)
[![Docelowe GPU: Intel Arc B580 / B570](https://img.shields.io/badge/GPU-Intel%20Arc%20B580%20%2F%20B570-00C7FD.svg)](#optymalizacje-dla-intel-arc-battlemage)
[![Wesprzyj projekt](https://img.shields.io/badge/Wesprzyj-Tipply%20(Paysafecard%20%2F%20Karta%20%2F%20BLIK)-ff69b4.svg)](https://tipply.pl/@Papajgejmer)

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

1. **Pobierz:** Ściągnij **`VodkaBattlemage-Setup-v2.2.2.exe`** (oraz `SHA256SUMS.txt`) z zakładki [**Najnowsze wydanie (Latest Release)**](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest).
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
  - **Wbudowany Menedżer Modów (zakładka `Mody`):** dodawaj własne mody `.dll`, `.asi` lub `.zip` jednym kliknięciem (inteligentne wypakowywanie archiwów `mods/`, obsługa wtyczek `ViceHook.dll` + `.asi`), włączaj/wyłączaj mody bez przebudowy shaderów (`Cache: NONE`), usuwaj jednym kliknięciem lub instaluj popularne mody społeczności prosto z oficjalnych wydań GitHub (**ViceX**, **Kerosene**, **Modmee Character Editor**, **x3GPS**, **Achievements**, **Exit Game**, **PandaMart**).
  - **Wbudowany import zapisów gry:** dodaj folder z zapisem lub archiwum `.zip` jednym kliknięciem (automatyczne wykrywanie struktury zapisu i automatyczna kopia zapasowa obecnych zapisów do `saves.bak_<czas>`), plus przycisk **Otwórz folder zapisów**.
  - **Wbudowany moduł aktualizacji:** sprawdza GitHub Releases przy starcie i wyświetla wyraźny **czerwony baner na górze ekranu głównego**, gdy pojawi się nowa wersja.
  - **Automatyczne wykrywanie sprzętu i tryb Anti-Swap dla 16 GB RAM:** odczytuje model GPU/VRAM przez DXGI, procesor i RAM. Na komputerach z **24–32+ GB RAM** ustawia pełny budżet streamingu (`4600 MB` dla Arc B580 / `3800 MB` dla Arc B570). Na komputerach z **≤16 GB RAM** automatycznie włącza **tryb Anti-Swap** (budżet `2600 MB` / `2200 MB`, `LARP_KEEP_DRAWN_PIPELINES=0`, limit `128 MB` bufora shaderów, 2 wątki preload/DirectStorage, zwarte sterty i dopasowany `settings.ini`), aby zapobiec spadkom do 10 FPS przez swap na dysku i nadmiernemu zużyciu SSD — bez przebudowy cache shaderów (`Cache: NONE`).
  - **Zalecany tryb ekranu (`borderless`):** wyraźna zielona podpowiedź w launcherze (najrówniejszy frame pacing XeSS FG, mniej przycięć i błyskawiczny Alt+Tab na Windows 11 / Intel Arc).
  - **3 gotowe profile uruchomieniowe (1 klik):**
    1. **Płynne 60+ · XeSS + FG (Zalecane):** XeSS Balanced (`0.58`) + wyostrzenie (`0.45`) + Intel XeSS Frame Generation (`2x / 3x / 4x`) + XeLL — maksymalna płynność i ostry obraz.
    2. **Natywny (bez FG):** 720p→1080p XeSS Quality (`0.6667`) bez generowania klatek — najniższe opóźnienie.
    3. **Wysoka Jakość + FG:** 720p→1080p XeSS Quality (`0.6667`) + Frame Generation — ostrzejszy obraz (Arc B580).
  - **Autorski, lekki HUD w grze (`F9`) i Menu (`F10`) Vodka Battlemage:** motyw Arctic Cyan z tarczą aplikacji, lekki worker 2 Hz (~50% mniejsze zużycie zasobów) oraz podgląd wynikowego FPS z FG w menu F10.
  - **Pełna kompilacja shaderów (`LARP_LAZY_PIPELINES=0`):** kompiluje shadery przy pierwszym uruchomieniu, aby wyeliminować przycięcia podczas rozgrywki (jednorazowa przebudowa cache przy aktualizacji z `v1.x`).
  - **Gotowe do gry na czystym komputerze:** automatycznie tworzy foldery zapisów i pamięci podręcznej oraz przygotowuje zoptymalizowany `settings.ini` dla Intel Arc przy pierwszym uruchomieniu (nigdy nie nadpisuje istniejących ustawień użytkownika).

---

## 🔧 Optymalizacje Silnika Vodka Battlemage v2.0 dla Intel Arc

Silnik v2.0 łączy pełny zestaw optymalizacji Xe2 z **`battlemage-unified v0.8.0`** z autorskimi ustawieniami Vodka Battlemage pod Intel Arc B580 / B570:

- **Domyślne nakładanie dispatchy compute (`LARP_DISPATCH_OVERLAP=skinning`):** aktywne domyślnie na Battlemage (wyłączone w stockowym `v0.8.0`), nakłada 2000–3700 dispatchy skinningu na klatkę na sterownikach Intel `32.0.101.9261+`.
- **Bezpieczny limit list w locie (`LARP_ARC_LISTS_AHEAD=640`) i bezpieczne pomijanie intra (`LARP_SKIP_INTRO=1`):** zapobiega resetom kolejki `0x887A0006` na Intel Arc i nie ucina filmików w trakcie misji fabularnych ani konsoli w grze (*Feng Shui / Tenebrae Lux*).
- **Mesh Run & Rest Pipeline (`LARP_MESH_REST=Sig`, `LARP_MESH_RUN=1`):** utrzymuje kolejne rysowania mesh bez zrywania root signature, eliminując błędy `DXGI_ERROR_DEVICE_REMOVED` przy znacznie mniejszym narzucie CPU.
- **Kompilator DXIL Xe2 + `shader-replace\intel\`:** `Wave16`, `Native F16`, `RawLoadFuse`, `BoundedBias`, `CopyEngine=early` oraz dedykowane shadery Intela dla czystej wody, szyb i odbić.
- **Natywne wsparcie Intel XeSS 3.0.2 + XeSS Frame Generation (`2x / 3x / 4x`) + XeLL.**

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
- Bazowy silnik i warstwa kompatybilności: **[fuadaljami/battlemage-unified](https://github.com/fuadaljami/battlemage-unified)** (`v0.8.0`), **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (`v0.7.3`) oraz społeczność **`larp`**.
- Składniki runtime pobierane automatycznie przez `scripts/get-runtimes.ps1` podlegają licencjom swoich wydawców (zobacz [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
