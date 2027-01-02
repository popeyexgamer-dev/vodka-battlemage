<p align="center">
  <b>🌐 English</b> &nbsp;|&nbsp;
  <a href="README.pl.md">Polski</a> &nbsp;|&nbsp;
  <a href="README.de.md">Deutsch</a> &nbsp;|&nbsp;
  <a href="README.ru.md">Русский</a>
</p>

# Vodka Battlemage

> **Intel Arc B580 / B570 (Xe2 Battlemage) optimized Windows compatibility layer (Engine v2.0) & one-click launcher — community GPL-3.0 fork built on [battlemage-unified](https://github.com/fuadaljami/battlemage-unified), [skuza-oss/vodka](https://github.com/skuza-oss/vodka), and `larp`.**

[![Latest Release](https://img.shields.io/github/v/release/popeyexgamer-dev/vodka-battlemage?label=Release&color=00C7FD)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest)
[![Total Downloads](https://img.shields.io/github/downloads/popeyexgamer-dev/vodka-battlemage/total?label=Downloads&color=2ea44f)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)
[![Platform: Windows x64](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6.svg)](#requirements)
[![Target GPU: Intel Arc B580 / B570](https://img.shields.io/badge/GPU-Intel%20Arc%20B580%20%2F%20B570-00C7FD.svg)](#intel-arc-battlemage-optimizations)
[![Support](https://img.shields.io/badge/Support-Tipply%20(Paysafecard%20%2F%20Card%20%2F%20BLIK)-ff69b4.svg)](https://tipply.pl/@Papajgejmer)

---

## ⚠️ Important Legal Notice & Disclaimer

- **FOR ORIGINAL, LEGALLY OWNED COPIES ONLY:**  
  This repository, its source code, and its release installers contain **NO game files, NO game code, NO game assets, NO saves, NO caches, and NO DRM bypasses**. You must supply your own legally acquired copy of the title.
- **NO WARRANTY / NO LIABILITY (AS-IS):**  
  This software is provided **"AS IS"**, without warranty of any kind, express or implied, in accordance with the **GNU General Public License v3.0 or later**. The authors and contributors accept **NO liability** for any damages, data loss, corrupted saves, hardware/driver issues, or any consequences of using this software. Use entirely at your own risk.
- **INDEPENDENT COMMUNITY PROJECT:**  
  Not affiliated with, endorsed by, sponsored by, or associated with Rockstar Games, Take-Two Interactive, Microsoft, Intel Corporation, AMD, or NVIDIA. All trademarks belong to their respective owners.

See [DISCLAIMER.md](DISCLAIMER.md), [LICENSE](LICENSE), and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for full details.

---

## 🚀 Quick Start (3 Steps)

1. **Download:** Grab **`VodkaBattlemage-Setup-v2.2.2.exe`** (and `SHA256SUMS.txt`) from the [**Latest Release**](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest).
2. **Install:** Run the installer (installs per-user into `%LOCALAPPDATA%\VodkaBattlemage`, no administrator rights required).
3. **Play:**
   - Open **Vodka Battlemage** from your Desktop or Start Menu.
   - Your GPU, VRAM, CPU, and RAM are **detected automatically** (dedicated tuned profiles for **Intel Arc B580** and **Intel Arc B570**, plus automatic fallback for other Intel Arc, AMD Radeon, and NVIDIA RTX cards).
   - Click **Browse Folder...** and point to your own original game directory (containing `game_scarlett_master.exe` or its `game\` subfolder).
   - Click **INSTALL RUNTIMES & PLAY** — the launcher automatically downloads and SHA-256 verifies the official upstream runtimes (**Microsoft Direct3D 12 Agility SDK**, **Intel XeSS 3.0.2 + XeSS Frame Generation + XeLL**, and **SDL3**) directly from their publishers, then closes itself and launches the game.

---

## ✨ Features

- **Simple, zero-clutter GUI launcher (`VodkaBattlemage.exe`):**
  - Native Windows x64 application (no .NET, no WebView2, no Node.js required).
  - **4 UI languages (`EN | PL | DE | RU`)** — English default, instant switcher in the header.
  - **Zero background overhead:** automatically closes as soon as the game starts so 100% of GPU and VRAM goes to the game.
  - **Built-in Mod Manager (`Mods` tab):** add `.dll`, `.asi`, or `.zip` mods in one click (smart ZIP extraction for `mods/`, ViceHook `.asi` plugins & flat archives), toggle individual mods ON/OFF without rebuilding shaders (`Cache: NONE`), remove mods cleanly, or 1-click install popular community mods directly from their official GitHub Releases (**ViceX**, **Kerosene**, **Modmee Character Editor**, **x3GPS**, **Achievements**, **Exit Game**, **PandaMart**).
  - **Built-in Save Game Import:** import a save folder or `.zip` archive in one click (automatically detects save structure and backs up existing saves to `saves.bak_<timestamp>` before importing), plus a quick **Open Saves Folder** button.
  - **Built-in Update Checker:** checks GitHub Releases on startup and displays a prominent **red update banner** at the top of the main screen whenever a new version is available.
  - **Automatic Hardware Detection & 16 GB RAM Anti-Swap Mode:** detects GPU model/VRAM via DXGI, CPU model/threads, and RAM. On **24–32+ GB RAM**, uses full stream budgets (`4600 MB` Arc B580 / `3800 MB` Arc B570). On **≤16 GB RAM PCs**, automatically enables **Anti-Swap Mode** (`2600 MB` / `2200 MB` stream budget, `LARP_KEEP_DRAWN_PIPELINES=0`, `128 MB` blob cap, 2 preload & DirectStorage workers, compact heaps, and tuned `settings.ini` defaults) to prevent 10 FPS Windows pagefile thrashing and excessive SSD writes — with zero shader cache invalidation (`Cache: NONE`).
  - **Recommended Display Mode (`borderless`):** highlighted directly in the UI for smoothest Intel Arc XeSS Frame Generation pacing, lowest stutter, and instant Alt+Tab on Windows 11.
  - **3 one-click launch presets:**
    1. **Smooth 60+ · XeSS + FG (Recommended):** XeSS Balanced (`0.58`) + sharpening (`0.45`) + Intel XeSS Frame Generation (`2x / 3x / 4x`) + XeLL — maximum smoothness & sharp visuals.
    2. **Native (No FG):** 720p→1080p XeSS Quality (`0.6667`) without frame generation — lowest input latency.
    3. **High Quality + FG:** 720p→1080p XeSS Quality (`0.6667`) + Frame Generation — extra sharp visuals (Arc B580).
  - **Custom Arctic Cyan In-Game HUD (`F9`) & Settings Menu (`F10`):** lightweight 2 Hz Vodka Battlemage HUD with shield emblem (50% lower CPU/GPU overhead) and live `F10` settings menu showing real FG output FPS without double-painting.
  - **Full Shader Pre-Compilation (`LARP_LAZY_PIPELINES=0`):** compiles all shaders cleanly on first run for stutter-free gameplay (one-time rebuild when upgrading from `v1.x`).
  - **Ready out of the box on a fresh PC:** automatically creates save/cache folders and seeds a tuned Intel Arc `settings.ini` on first launch (never overwrites existing user settings).

---

## 🔧 Intel Arc Battlemage Engine v2.0 Optimizations

Engine v2.0 combines the full Xe2 Battlemage optimizer foundation from **`battlemage-unified v0.8.0`** with Vodka Battlemage's own Intel Arc B580 / B570 defaults:

- **Default Compute Dispatch Overlap (`LARP_DISPATCH_OVERLAP=skinning`):** enabled by default on Intel Battlemage (off in stock `v0.8.0`), overlapping 2,000–3,700 per-frame skinning dispatches on Intel drivers `32.0.101.9261+`.
- **Safe In-Flight Host Lists Cap (`LARP_ARC_LISTS_AHEAD=640`) & Story-Safe Intro Skip (`LARP_SKIP_INTRO=1`):** prevents Intel Arc `0x887A0006` queue resets and keeps in-game Bink movies/console minigames (such as *Feng Shui / Tenebrae Lux*) intact.
- **Mesh Run & Rest Pipeline (`LARP_MESH_REST=Sig`, `LARP_MESH_RUN=1`):** keeps consecutive mesh draws bound without breaking graphics root signatures, eliminating `DXGI_ERROR_DEVICE_REMOVED` page faults while cutting draw overhead.
- **Intel Xe2 DXIL Shader Compiler Suite & `shader-replace\intel\`:** `Wave16`, `Native F16`, `RawLoadFuse`, `BoundedBias`, `CopyEngine=early`, and Intel-specific compute replacements for clean water, glass, and reflections.
- **Native Intel XeSS 3.0.2 + XeSS Frame Generation (`2x / 3x / 4x`) + XeLL support.**

---

## 💻 Requirements

- **OS:** Windows 10 or Windows 11 (64-bit)
- **Runtime:** Microsoft Visual C++ 2015–2022 Redistributable (x64)
- **GPU:** Intel Arc B580 (12 GB) / Intel Arc B570 (10 GB) recommended (with latest Intel Arc Graphics Driver); also supports D3D12 SM 6.6 / Resource Binding Tier 3 AMD Radeon & NVIDIA RTX GPUs
- **CPU:** x86-64-v3 with AVX2 (8+ threads recommended)
- **RAM:** 16 GB minimum (24–32 GB recommended)
- **Game:** Your own legally owned Xbox Series copy (`game_scarlett_master.exe`)

---

## 🏗️ Building from Source (GPL-3.0-or-later)

Full source code for both the modified compatibility layer (`vodka.exe`) and the GUI launcher (`VodkaBattlemage.exe`) is included in this repository under **GPL-3.0-or-later**:

```powershell
# 1. Build the compatibility layer (vodka.exe)
cargo build --release -p larp

# 2. Build the Vodka Battlemage GUI launcher (VodkaBattlemage.exe)
cargo build --release --manifest-path apps/battlemage-launcher/Cargo.toml
```

---

## 📜 Licenses & Credits

- **Vodka Battlemage** is licensed under the **GNU General Public License v3.0 or later** ([LICENSE](LICENSE)).
- Upstream engine & compatibility layer: **[fuadaljami/battlemage-unified](https://github.com/fuadaljami/battlemage-unified)** (`v0.8.0`), **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (`v0.7.3`), and the **`larp`** community contributors.
- Runtime components downloaded automatically by `scripts/get-runtimes.ps1` remain under their respective publisher licenses (see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
