<p align="center">
  <a href="README.md">English</a> &nbsp;|&nbsp;
  <a href="README.pl.md">Polski</a> &nbsp;|&nbsp;
  <b>🌐 Deutsch</b> &nbsp;|&nbsp;
  <a href="README.ru.md">Русский</a>
</p>

# Vodka Battlemage

> **Für Intel Arc B580 / B570 (Xe2 Battlemage) optimierte Windows-Kompatibilitätsschicht & Ein-Klick-Launcher — Community-Fork von [skuza-oss/vodka](https://github.com/skuza-oss/vodka) / `larp`.**

[![Aktuelles Release](https://img.shields.io/github/v/release/popeyexgamer-dev/vodka-battlemage?label=Release&color=00C7FD)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/popeyexgamer-dev/vodka-battlemage/total?label=Downloads&color=2ea44f)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases)
[![Lizenz: GPL v3](https://img.shields.io/badge/Lizenz-GPLv3-blue.svg)](LICENSE)
[![Plattform: Windows x64](https://img.shields.io/badge/Plattform-Windows%2010%2F11%20x64-0078D6.svg)](#systemanforderungen)
[![Ziel-GPU: Intel Arc B580 / B570](https://img.shields.io/badge/GPU-Intel%20Arc%20B580%20%2F%20B570-00C7FD.svg)](#optimierungen-für-intel-arc-battlemage)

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

1. **Herunterladen:** Lade **`VodkaBattlemage-Setup-v1.2.0.exe`** (und `SHA256SUMS.txt`) aus dem [**Aktuellen Release (Latest Release)**](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest) herunter.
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
  - **Integrierter Spielstand-Import:** importiere einen Spielstand-Ordner oder ein `.zip`-Archiv mit einem Klick (automatische Strukturerkennung + automatisches Backup vorhandener Spielstände in `saves.bak_<Zeitstempel>`), plus direkter Button **Speicherordner öffnen**.
  - **Integrierte Update-Prüfung:** prüft beim Start GitHub Releases und zeigt oben im Hauptfenster ein auffälliges **rotes Update-Banner**, sobald eine neue Version verfügbar ist.
  - **Automatische Hardware-Erkennung:** erkennt GPU/VRAM über DXGI, CPU und RAM und konfiguriert automatisch Stream-Budget (`4200 MB` für Arc B580 12 GB, `3600 MB` für Arc B570 10 GB), Upscaler, Frame Generation und Worker-Threads.
  - **Empfohlener Anzeigemodus (`borderless`):** direkt im Launcher grün hervorgehoben für gleichmäßigstes Intel Arc XeSS FG 2x Frame-Pacing, weniger Ruckler und sofortiges Alt+Tab unter Windows 11.
  - **3 vorkonfigurierte Startprofile:**
    1. **FrameGen 2x (Empfohlen):** Series S Profil, 720p→1080p XeSS Quality (`0.6667`) + Intel XeSS Frame Generation 2x + XeLL.
    2. **Nativ (Ohne FG):** Series S Profil, 720p→1080p XeSS Quality (`0.6667`) mit niedrigster Latenz.
    3. **Nativ 1080p + FG 2x:** Series X Profil, XeSS Native AA (`1.0`) + Schärfung (`0.2`) + XeSS FG 2x (empfohlen für Arc B580).
  - **Sofort einsatzbereit auf einem neuen PC:** erstellt automatisch Speicher- und Cache-Ordner sowie beim ersten Start eine optimierte Intel-Arc-`settings.ini` (überschreibt niemals vorhandene Benutzereinstellungen).

---

## 🔧 Optimierungen für Intel Arc Battlemage (gegenüber `vodka v0.7.3`)

Dieser Fork fokussiert sich auf maximale Stabilität und saubere Grafik auf **Intel Arc B580 (12 GB)** und **Intel Arc B570 (10 GB)** Xe2-Battlemage-GPUs:

- **Mesh-Pipeline-Unbind (`mesh_rest.rs`):** trennt Mesh-Pipelines vor nachfolgender Arbeit über eine leichtgewichtige Rest-VS-Pipeline (`LARP_MESH_REST=Bind`) und beseitigt `DXGI_ERROR_DEVICE_REMOVED` (`0x887A0005` / `0x887A0006`) Page Faults in `ExecuteIndirect` auf Intel Arc.
- **Intel-Arc-Befehlslisten- & PSO-Steuerung:** sichere Standardwerte (`LARP_LIST_CUT=256`, `LARP_LIST_CUT_MESH=16`, `LARP_ALLOCATOR_PER_LIST=1`, `LARP_ASYNC_COMPUTE=0`, `LARP_CUT_PSO_PRELOAD=1`, `LARP_WARM_SIBLINGS=1`, `LARP_IN_WORLD_PIPELINE_WORKERS=1`) gegen Abstürze bei Gebietswechseln und GPU-Hänger.
- **Korrekturen für Wasser, Glas & schwarze 8×8-Kacheln (`intel-forms-v3`):**
  - Wave32 / `ConsoleBranches` / `WaveWide` / `idle_lds_reads`-Regeln für Wasser- und Reflexions-Shader.
  - `GroupMemoryBarrier()`-Absicherungen in 19 `groupshared`-Compute-Shadern sowie `[branch]` `COMMITTED_TRIANGLE_HIT`-Guards um `RayQuery.Committed*()`-Aufrufe auf Xe2.
  - Korrekturen für `INTEL_TABLE_ATOMICS` (`t255` `SLOT_STRIDES`) und `lds_wave_fence`.
- **Native Unterstützung für Intel XeSS 3.0.2 + XeSS Frame Generation 2x + XeLL** (inklusive WHQL-Signaturprüfung für `libxell.dll`).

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
- Upstream-Kompatibilitätsschicht: **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (`v0.7.3`) und die **`larp`**-Community.
- Automatisch über `scripts/get-runtimes.ps1` geladene Laufzeitkomponenten unterliegen den Lizenzen ihrer jeweiligen Herausgeber (siehe [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
