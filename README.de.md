<p align="center">
  <a href="README.md">English</a> &nbsp;|&nbsp;
  <a href="README.pl.md">Polski</a> &nbsp;|&nbsp;
  <b>🌐 Deutsch</b> &nbsp;|&nbsp;
  <a href="README.ru.md">Русский</a>
</p>

# Vodka Battlemage

> **Für Intel Arc B580 / B570 (Xe2 Battlemage) optimierte Windows-Kompatibilitätsschicht (Engine v2.0) & Ein-Klick-Launcher — Community-GPL-3.0-Fork basierend auf [battlemage-unified](https://github.com/fuadaljami/battlemage-unified), [skuza-oss/vodka](https://github.com/skuza-oss/vodka) & `larp`.**

[![Aktuelles Release](https://img.shields.io/github/v/release/popeyexgamer-dev/vodka-battlemage?label=Release&color=00C7FD)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/popeyexgamer-dev/vodka-battlemage/total?label=Downloads&color=2ea44f)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases)
[![Lizenz: GPL v3](https://img.shields.io/badge/Lizenz-GPLv3-blue.svg)](LICENSE)
[![Plattform: Windows x64](https://img.shields.io/badge/Plattform-Windows%2010%2F11%20x64-0078D6.svg)](#systemanforderungen)
[![Ziel-GPU: Intel Arc B580 / B570](https://img.shields.io/badge/GPU-Intel%20Arc%20B580%20%2F%20B570-00C7FD.svg)](#optimierungen-für-intel-arc-battlemage)
[![Unterstützen](https://img.shields.io/badge/Support-Tipply%20(Paysafecard%20%2F%20Karte%20%2F%20BLIK)-ff69b4.svg)](https://tipply.pl/@Papajgejmer)

---

## ⚠️ Wichtiger rechtlicher Hinweis & Haftungsausschluss

- **NUR FÜR ORIGINALE, LEGAL ERWORBENE SPIELKOPIEN:**  
  Dieses Repository, sein Quellcode und seine Installer enthalten **KEINE Spieldateien, keinen Spielcode, keine Assets, keine Spielstände, keine Caches und keine DRM-Umgehungen**. Du musst deine eigene legal erworbene Kopie des Spiels bereitstellen.
- **KEINE GEWÄHRLEISTUNG / KEINE HAFTUNG (AS-IS):**  
  Diese Software wird **„WIE BESEHEN“ (AS-IS)** ohne jegliche ausdrückliche oder stillschweigende Gewährleistung gemäß der **GNU General Public License v3.0 oder neuer** bereitgestellt. Die Autoren und Mitwirkenden übernehmen **KEINE Haftung** für Schäden, Datenverlust, beschädigte Spielstände, Hardware-/Treiberprobleme oder sonstige Folgen der Nutzung. Nutzung ausschließlich auf eigenes Risiko.
- **UNABHÄNGIGES COMMUNITY-PROJEKT:**  
  Nicht verbunden mit, unterstützt von oder gesponsert durch Rockstar Games, Take-Two Interactive, Microsoft, Intel Corporation, AMD oder NVIDIA. Alle Marken gehören ihren jeweiligen Eigentümern.

Details siehe [DISCLAIMER.md](DISCLAIMER.md), [LICENSE](LICENSE) und [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

---

## 🚀 Schnellstart (3 Schritte)

1. **Herunterladen:** Lade **`VodkaBattlemage-Setup-v2.2.2.exe`** (und `SHA256SUMS.txt`) aus dem [**Aktuellen Release (Latest Release)**](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest) herunter.
2. **Installieren:** Starte den Installer (installiert benutzerbezogen in `%LOCALAPPDATA%\VodkaBattlemage`, keine Administratorrechte nötig).
3. **Spielen:**
   - Öffne **Vodka Battlemage** über den Desktop oder das Startmenü.
   - GPU, VRAM, CPU und RAM werden **automatisch erkannt** (abgestimmte Profile für **Intel Arc B580** und **Intel Arc B570**, sowie automatischer Fallback für andere Intel Arc-, AMD Radeon- und NVIDIA RTX-Karten).
   - Klicke auf **Ordner wählen...** und wähle deinen eigenen Original-Spieleordner (mit `game_scarlett_master.exe` oder Unterordner `game\`).
   - Klicke auf **LAUFZEITEN INSTALLIEREN & SPIELEN** — der Launcher lädt die offiziellen Laufzeiten (**Microsoft Direct3D 12 Agility SDK**, **Intel XeSS 3.0.2 + XeSS Frame Generation + XeLL** und **SDL3**) direkt von den Herstellern herunter, prüft SHA-256, schließt sich selbst und startet das Spiel.

---

## ✨ Funktionen

- **Schlanker, übersichtlicher GUI-Launcher (`VodkaBattlemage.exe`):**
  - Native Windows-x64-Anwendung (kein .NET, kein WebView2, kein Node.js erforderlich).
  - **4 Sprachen (`EN | PL | DE | RU`)** — Englisch als Standard, sofort umschaltbar in der Kopfzeile.
  - **Kein Hintergrund-Overhead:** schließt sich automatisch beim Spielstart, sodass 100 % von GPU und VRAM dem Spiel zur Verfügung stehen.
  - **Integrierter Mod-Manager (`Mods`-Tab):** füge `.dll`-, `.asi`- oder `.zip`-Mods mit einem Klick hinzu (inkl. `ViceHook.dll`-Unterstützung), aktiviere/deaktiviere einzelne Mods ohne Shader-Neuaufbau (`Cache: NONE`) oder installiere beliebte Community-Mods direkt von ihren offiziellen GitHub-Releases (**ViceX**, **Kerosene**, **Modmee Character Editor**, **x3GPS**, **Achievements**, **Exit Game**, **PandaMart**).
  - **Integrierter Spielstand-Import:** importiere einen Spielstand-Ordner oder ein `.zip`-Archiv mit einem Klick (automatische Strukturerkennung + automatisches Backup vorhandener Spielstände in `saves.bak_<Zeitstempel>`), plus direkter Button **Speicherordner öffnen**.
  - **Integrierte Update-Prüfung:** prüft beim Start GitHub Releases und zeigt oben im Hauptfenster ein auffälliges **rotes Update-Banner**, sobald eine neue Version verfügbar ist.
  - **Automatische Hardware-Erkennung & 16-GB-RAM-Anti-Swap-Modus:** erkennt GPU/VRAM über DXGI, CPU und RAM. Bei **24–32+ GB RAM** bleibt das volle Stream-Budget (`4600 MB` Arc B580 / `3800 MB` Arc B570) aktiv. Bei **≤16 GB RAM** aktiviert der Launcher automatisch den **Anti-Swap-Modus** (`2600 MB` / `2200 MB` Budget, `LARP_KEEP_DRAWN_PIPELINES=0`, `128 MB` Blob-Limit, 2 Preload-/DirectStorage-Worker, kompakte Heaps & angepasste `settings.ini`), um 10-FPS-Auslagerung und SSD-Verschleiß ohne Shader-Neuaufbau (`Cache: NONE`) zu verhindern.
  - **Empfohlener Anzeigemodus (`borderless`):** direkt im Launcher grün hervorgehoben für gleichmäßigstes Intel Arc XeSS FG Frame-Pacing, weniger Ruckler und sofortiges Alt+Tab unter Windows 11.
  - **3 vorkonfigurierte Startprofile (1 Klick):**
    1. **Flüssig 60+ · XeSS + FG (Empfohlen):** XeSS Balanced (`0.58`) + Schärfung (`0.45`) + Intel XeSS Frame Generation (`2x / 3x / 4x`) + XeLL.
    2. **Nativ (Ohne FG):** 720p→1080p XeSS Quality (`0.6667`) mit niedrigster Latenz.
    3. **Hohe Qualität + FG:** 720p→1080p XeSS Quality (`0.6667`) + Frame Generation — schärferes Bild (Arc B580).
  - **Eigenes leichtgewichtiges Arctic-Cyan HUD (`F9`) & Einstellungsmenü (`F10`):** 2 Hz Hintergrund-Worker (~50 % weniger CPU/GPU-Last) mit App-Logo und echtem FG-Ausgabe-FPS im F10-Menü.
  - **Vollständige Shader-Vorkompilierung (`LARP_LAZY_PIPELINES=0`):** verhindert Shader-Ruckler im Spiel (einmaliger Neuaufbau beim Upgrade von `v1.x`).
  - **Sofort einsatzbereit auf einem neuen PC:** erstellt automatisch Speicher- und Cache-Ordner sowie beim ersten Start eine optimierte Intel-Arc-`settings.ini`.

---

## 🔧 Engine v2.0 Optimierungen für Intel Arc Battlemage

Engine v2.0 kombiniert die Xe2-Optimierungen von **`battlemage-unified v0.8.0`** mit eigenen Vodka-Battlemage-Standardwerten für Arc B580 / B570:

- **Standard-Dispatch-Overlap (`LARP_DISPATCH_OVERLAP=skinning`):** standardmäßig aktiv auf Intel Battlemage (in Stock `v0.8.0` aus) für überlappende Skinning-Dispatches auf Treiber `32.0.101.9261+`.
- **Sicheres In-Flight-Listen-Limit (`LARP_ARC_LISTS_AHEAD=640`) & Story-sicheres Intro-Skip (`LARP_SKIP_INTRO=1`):** verhindert `0x887A0006`-Resets auf Intel Arc und lässt Story-/Konsolen-Videos (z. B. *Feng Shui / Tenebrae Lux*) intakt.
- **Mesh Run & Rest Pipeline (`LARP_MESH_REST=Sig`, `LARP_MESH_RUN=1`):** vermeidet `DXGI_ERROR_DEVICE_REMOVED`-Abstürze bei minimalem Draw-Overhead.
- **Intel Xe2 DXIL Shader-Optimizer & `shader-replace\intel\`:** `Wave16`, `Native F16`, `RawLoadFuse`, `BoundedBias`, `CopyEngine=early` sowie Intel-spezifische Wasser-/Reflexions-Shader.
- **Native Unterstützung für Intel XeSS 3.0.2 + XeSS Frame Generation (`2x / 3x / 4x`) + XeLL.**

---

## 💻 Systemanforderungen

- **Betriebssystem:** Windows 10 oder Windows 11 (64-Bit)
- **Laufzeit:** Microsoft Visual C++ 2015–2022 Redistributable (x64)
- **Grafikkarte:** Intel Arc B580 (12 GB) / Intel Arc B570 (10 GB) empfohlen (mit aktuellem Intel Arc Treiber); unterstützt auch D3D12 SM 6.6 / Resource Binding Tier 3 AMD Radeon & NVIDIA RTX GPUs
- **Prozessor:** x86-64-v3 mit AVX2 (8+ Threads empfohlen)
- **Arbeitsspeicher:** mindestens 16 GB (24–32 GB empfohlen)
- **Spiel:** eigene, legal erworbene Xbox-Series-Kopie (`game_scarlett_master.exe`)

---

## 🏗️ Aus dem Quellcode kompilieren (GPL-3.0-or-later)

Der vollständige Quellcode für die angepasste Kompatibilitätsschicht (`vodka.exe`) und den GUI-Launcher (`VodkaBattlemage.exe`) ist unter **GPL-3.0-or-later** in diesem Repository enthalten:

```powershell
# 1. Kompatibilitätsschicht bauen (vodka.exe)
cargo build --release -p larp

# 2. Vodka Battlemage GUI-Launcher bauen (VodkaBattlemage.exe)
cargo build --release --manifest-path apps/battlemage-launcher/Cargo.toml
```

---

## 📜 Lizenzen & Danksagungen

- **Vodka Battlemage** steht unter der **GNU General Public License v3.0 oder neuer** ([LICENSE](LICENSE)).
- Upstream-Engine & Kompatibilitätsschicht: **[fuadaljami/battlemage-unified](https://github.com/fuadaljami/battlemage-unified)** (`v0.8.0`), **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (`v0.7.3`) und die **`larp`**-Community.
- Automatisch über `scripts/get-runtimes.ps1` geladene Laufzeitkomponenten unterliegen den Lizenzen ihrer jeweiligen Herausgeber (siehe [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
