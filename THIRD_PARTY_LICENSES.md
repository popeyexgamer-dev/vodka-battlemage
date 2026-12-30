# Third-Party Licenses & Attribution

## 1. Vodka Battlemage & Upstream Compatibility Layer
- **License:** GNU General Public License v3.0 or later (`GPL-3.0-or-later`) — see [LICENSE](LICENSE).
- **Upstream Base:** Forked from [skuza-oss/vodka](https://github.com/skuza-oss/vodka) (`v0.7.3`) and the upstream `larp` compatibility layer.
- **Included Hand-Written Shader Replacements (`shaders/replace/`):** Provided under the repository's GPL-3.0-or-later license (no proprietary game assets).

## 2. Rust Crate Dependencies
All Rust dependencies used to build `vodka.exe` and `VodkaBattlemage.exe` (including `eframe`/`egui`, `rfd`, `ureq`, `serde`, `windows`, `windows-sys`, `image`, `blake3`, `zlib-rs`, `opus-pure`, `fast-bcpack`, `iced-x86`, `mimalloc`, `winres`, etc.) are open-source crates under permissive licenses (MIT / Apache-2.0 / BSD / Zlib) as declared in `Cargo.toml` and `apps/battlemage-launcher/Cargo.toml`.

## 3. Automatically Downloaded Runtime Components (Not Bundled in Repository or Installer)
At first launch (or on demand via `scripts/get-runtimes.ps1`), the launcher downloads and verifies (SHA-256 + Authenticode signature where applicable) official binary runtimes directly from their publishers, placing each component's upstream license file beside it:

- **Microsoft Direct3D 12 Agility SDK (1.620.2)** — downloaded from Microsoft NuGet (`microsoft.direct3d.d3d12`). Governed by the Microsoft Software License Terms (`D3D12/LICENSE.txt`, `D3D12/LICENSE-CODE.txt`).
- **Intel XeSS SDK (3.0.2 — XeSS, XeSS-FG, XeLL)** — downloaded from official Intel GitHub releases (`intel/xess`). Governed by the Intel Simplified Software License (`xess/LICENSE.txt`).
- **SDL3 (3.4.20)** — downloaded from official libsdl-org GitHub releases (`libsdl-org/SDL`). Governed by the zlib License (`sdl3-license.txt`).
- **AMD FidelityFX SDK (FSR / FSR FG)** *(AMD GPUs only)* — downloaded from official GPUOpen GitHub (`GPUOpen-LibrariesAndSDKs/FidelityFX-SDK`). Governed by the MIT License (`fsr/LICENSE.md`).
- **NVIDIA DLSS / Streamline / Universal MFG-Unlocker** *(NVIDIA GPUs only)* — downloaded from official NVIDIA / upstream GitHub releases and governed by their respective license files (`dlss/LICENSE.txt`, `streamline/license.txt`).
