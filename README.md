<p align="center">
  <b>🌐 English</b> &nbsp;|&nbsp;
  <a href="README.pl.md">Polski</a> &nbsp;|&nbsp;
  <a href="README.de.md">Deutsch</a> &nbsp;|&nbsp;
  <a href="README.ru.md">Русский</a>
</p>

# Vodka Battlemage

> **Intel Arc B580 / B570 (Xe2 Battlemage) optimized Windows compatibility layer & one-click launcher — community fork of [skuza-oss/vodka](https://github.com/skuza-oss/vodka) / `larp`.**

[![Latest Release](https://img.shields.io/github/v/release/popeyexgamer-dev/vodka-battlemage?label=Release&color=00C7FD)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest)
[![Total Downloads](https://img.shields.io/github/downloads/popeyexgamer-dev/vodka-battlemage/total?label=Downloads&color=2ea44f)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)
[![Platform: Windows x64](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6.svg)](#requirements)
[![Target GPU: Intel Arc B580 / B570](https://img.shields.io/badge/GPU-Intel%20Arc%20B580%20%2F%20B570-00C7FD.svg)](#intel-arc-battlemage-optimizations)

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

1. **Download:** Grab **`VodkaBattlemage-Setup-v1.2.0.exe`** (and `SHA256SUMS.txt`) from the [**Latest Release**](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest).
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
  - **Built-in Save Game Import:** import a save folder or `.zip` archive in one click (automatically detects save structure and backs up existing saves to `saves.bak_<timestamp>` before importing), plus a quick **Open Saves Folder** button.
  - **Built-in Update Checker:** checks GitHub Releases on startup and displays a prominent **red update banner** at the top of the main screen whenever a new version is available.
  - **Automatic Hardware Detection:** detects GPU model/VRAM via DXGI, CPU model/threads, and RAM, automatically configuring stream budget (`4200 MB` for Arc B580 12 GB, `3600 MB` for Arc B570 10 GB), upscaler, Frame Generation, and worker threads.
  - **Recommended Display Mode (`borderless`):** highlighted directly in the UI for smoothest Intel Arc XeSS Frame Generation 2x pacing, lowest stutter, and instant Alt+Tab on Windows 11.
  - **3 one-click launch presets:**
    1. **FrameGen 2x (Recommended):** Series S profile, 720p→1080p XeSS Quality (`0.6667`) + Intel XeSS Frame Generation 2x + XeLL.
    2. **Native (No FG):** Series S profile, 720p→1080p XeSS Quality (`0.6667`) with lowest input latency.
    3. **Native 1080p + FG 2x:** Series X profile, XeSS Native AA (`1.0`) + sharpening (`0.2`) + XeSS FG 2x (recommended for Arc B580).
  - **Ready out of the box on a fresh PC:** automatically creates save/cache folders and seeds a tuned Intel Arc `settings.ini` on first launch (never overwrites existing user settings).

---

## 🔧 Intel Arc Battlemage Optimizations (over upstream `vodka v0.7.3`)

This fork focuses on rock-solid stability and visual correctness on **Intel Arc B580 (12 GB)** and **Intel Arc B570 (10 GB)** Xe2 Battlemage GPUs:

- **Mesh pipeline unbind (`mesh_rest.rs`):** Unbinds mesh pipelines via a lightweight rest vertex pipeline before subsequent work (`LARP_MESH_REST=Bind`), eliminating `DXGI_ERROR_DEVICE_REMOVED` (`0x887A0005` / `0x887A0006`) page faults in `ExecuteIndirect` mesh lists on Intel Arc.
- **Intel Arc command list & PSO pacing:** Safe defaults (`LARP_LIST_CUT=256`, `LARP_LIST_CUT_MESH=16`, `LARP_ALLOCATOR_PER_LIST=1`, `LARP_ASYNC_COMPUTE=0`, `LARP_CUT_PSO_PRELOAD=1`, `LARP_WARM_SIBLINGS=1`, `LARP_IN_WORLD_PIPELINE_WORKERS=1`) preventing location-transition crashes and GPU hangs.
- **Water, glass & 8×8 black tile fixes (`intel-forms-v3`):**
  - Wave32 / `ConsoleBranches` / `WaveWide` / `idle_lds_reads` rules for water & reflection shaders.
  - `GroupMemoryBarrier()` guards across 19 `groupshared` compute shader replacements and `[branch]` `COMMITTED_TRIANGLE_HIT` guards around `RayQuery.Committed*()` calls on Xe2.
  - `INTEL_TABLE_ATOMICS` (`t255` `SLOT_STRIDES`) and `lds_wave_fence` fixes.
- **Native Intel XeSS 3.0.2 + XeSS Frame Generation 2x + XeLL support** (including WHQL signature verification fix for `libxell.dll`).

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
- Upstream compatibility layer: **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (`v0.7.3`) and the **`larp`** community contributors.
- Runtime components downloaded automatically by `scripts/get-runtimes.ps1` remain under their respective publisher licenses (see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
