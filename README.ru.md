<p align="center">
  <a href="README.md">English</a> &nbsp;|&nbsp;
  <a href="README.pl.md">Polski</a> &nbsp;|&nbsp;
  <a href="README.de.md">Deutsch</a> &nbsp;|&nbsp;
  <b>🌐 Русский</b>
</p>

# Vodka Battlemage

> **Слой совместимости для Windows, оптимизированный под Intel Arc B580 / B570 (Xe2 Battlemage), и простой лаунчер в один клик — форк сообщества [skuza-oss/vodka](https://github.com/skuza-oss/vodka) / `larp`.**

[![Последний релиз](https://img.shields.io/github/v/release/popeyexgamer-dev/vodka-battlemage?label=Release&color=00C7FD)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest)
[![Загрузки](https://img.shields.io/github/downloads/popeyexgamer-dev/vodka-battlemage/total?label=Downloads&color=2ea44f)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases)
[![Лицензия: GPL v3](https://img.shields.io/badge/Лицензия-GPLv3-blue.svg)](LICENSE)
[![Платформа: Windows x64](https://img.shields.io/badge/Платформа-Windows%2010%2F11%20x64-0078D6.svg)](#системные-требования)
[![Целевая GPU: Intel Arc B580 / B570](https://img.shields.io/badge/GPU-Intel%20Arc%20B580%20%2F%20B570-00C7FD.svg)](#оптимизации-для-intel-arc-battlemage)

---

## ⚠️ Важная юридическая информация и отказ от ответственности

- **ТОЛЬКО ДЛЯ ОРИГИНАЛЬНЫХ, ЛЕГАЛЬНО ПРИОБРЕТЁННЫХ КОПИЙ ИГРЫ:**  
  Этот репозиторий, его исходный код и установщики **НЕ содержат файлов игры, кода игры, ресурсов, сохранений, кэшей или обходов DRM**. Вы должны использовать собственную легально приобретённую копию игры.
- **БЕЗ ГАРАНТИЙ И ОТВЕТСТВЕННОСТИ (AS-IS):**  
  Программное обеспечение предоставляется **«КАК ЕСТЬ» (AS IS)**, без каких-либо явных или подразумеваемых гарантий, в соответствии с лицензией **GNU General Public License v3.0 или новее**. Авторы и участники **НЕ несут ответственности** за любой ущерб, потерю данных, повреждение сохранений, проблемы с оборудованием/драйверами или любые другие последствия использования. Используйте полностью на свой страх и риск.
- **НЕЗАВИСИМЫЙ ПРОЕКТ СООБЩЕСТВА:**  
  Проект не связан, не одобрен и не спонсируется Rockstar Games, Take-Two Interactive, Microsoft, Intel Corporation, AMD или NVIDIA. Все торговые марки принадлежат их владельцам.

Подробности: [DISCLAIMER.md](DISCLAIMER.md), [LICENSE](LICENSE) и [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

---

## 🚀 Быстрый старт (3 шага)

1. **Скачайте:** Загрузите **`VodkaBattlemage-Setup-v1.2.0.exe`** (и `SHA256SUMS.txt`) со страницы [**Последнего релиза (Latest Release)**](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest).
2. **Установите:** Запустите установщик (устанавливается в папку пользователя `%LOCALAPPDATA%\VodkaBattlemage`, права администратора не требуются).
3. **Играйте:**
   - Откройте **Vodka Battlemage** с Рабочего стола или из меню «Пуск».
   - Видеокарта, VRAM, процессор и ОЗУ **определяются автоматически** (готовые профили для **Intel Arc B580** и **Intel Arc B570**, а также автоматическая поддержка других Intel Arc, AMD Radeon и NVIDIA RTX).
   - Нажмите **Выбрать папку...** и укажите папку с вашей оригинальной копией игры (содержащую `game_scarlett_master.exe` или подпапку `game\`).
   - Нажмите **УСТАНОВИТЬ БИБЛИОТЕКИ И ИГРАТЬ** — лаунчер сам скачает и проверит по SHA-256 официальные библиотеки (**Microsoft Direct3D 12 Agility SDK**, **Intel XeSS 3.0.2 + XeSS Frame Generation + XeLL** и **SDL3**) напрямую от издателей, затем закроется и запустит игру.

---

## ✨ Возможности

- **Простой и лёгкий графический лаунчер (`VodkaBattlemage.exe`):**
  - Нативное приложение Windows x64 (не требует .NET, WebView2 или Node.js).
  - **4 языка интерфейса (`EN | PL | DE | RU`)** — английский по умолчанию, мгновенное переключение в шапке.
  - **Нулевая нагрузка в фоне:** лаунчер автоматически закрывается сразу после запуска игры, освобождая 100% GPU и VRAM для игры.
  - **Встроенный импорт сохранений:** добавляйте папку с сохранением или `.zip`-архив в один клик (автоматическое определение структуры и резервная копия текущих сохранений в `saves.bak_<время>`), плюс кнопка **Открыть папку сохранений**.
  - **Встроенная проверка обновлений:** проверяет GitHub Releases при запуске и показывает заметный **красный баннер в верхней части главного окна**, когда выходит новая версия.
  - **Автоопределение оборудования:** определяет видеокарту и VRAM через DXGI, процессор и ОЗУ, автоматически подбирая бюджет стриминга (`4200 МБ` для Arc B580 12 ГБ, `3600 МБ` для Arc B570 10 ГБ), апскейлер, генерацию кадров и рабочие потоки.
  - **Рекомендуемый режим экрана (`borderless`):** выделен зелёной подсказкой прямо в лаунчере для самого ровного фрейм-пейсинга Intel Arc XeSS FG 2x, минимума статтеров и мгновенного Alt+Tab в Windows 11.
  - **3 готовых пресета запуска:**
    1. **FrameGen 2x (Рекомендуется):** профиль Series S, 720p→1080p XeSS Quality (`0.6667`) + Intel XeSS Frame Generation 2x + XeLL.
    2. **Нативный (без FG):** профиль Series S, 720p→1080p XeSS Quality (`0.6667`) с минимальной задержкой ввода.
    3. **Нативный 1080p + FG 2x:** профиль Series X, XeSS Native AA (`1.0`) + резкость (`0.2`) + XeSS FG 2x (рекомендуется для Arc B580).
  - **Готовность из коробки на чистом ПК:** автоматически создаёт папки сохранений и кэша, а при первом запуске на Intel Arc формирует настроенный `settings.ini` (никогда не перезаписывает существующие настройки пользователя).

---

## 🔧 Оптимизации для Intel Arc Battlemage (относительно `vodka v0.7.3`)

Этот форк сфокусирован на максимальной стабильности и корректной графике на видеокартах **Intel Arc B580 (12 ГБ)** и **Intel Arc B570 (10 ГБ)** (Xe2 Battlemage):

- **Сброс mesh-пайплайна (`mesh_rest.rs`):** отвязывает mesh-пайплайн лёгким VS-пайплайном перед последующей работой (`LARP_MESH_REST=Bind`), устраняя ошибки `DXGI_ERROR_DEVICE_REMOVED` (`0x887A0005` / `0x887A0006`) и page fault в `ExecuteIndirect` на Intel Arc.
- **Управление списками команд и PSO для Intel Arc:** безопасные лимиты (`LARP_LIST_CUT=256`, `LARP_LIST_CUT_MESH=16`, `LARP_ALLOCATOR_PER_LIST=1`, `LARP_ASYNC_COMPUTE=0`, `LARP_CUT_PSO_PRELOAD=1`, `LARP_WARM_SIBLINGS=1`, `LARP_IN_WORLD_PIPELINE_WORKERS=1`), предотвращающие вылеты при смене локаций и зависания GPU.
- **Исправления воды, стёкол и чёрных тайлов 8×8 (`intel-forms-v3`):**
  - Правила Wave32 / `ConsoleBranches` / `WaveWide` / `idle_lds_reads` для шейдеров воды и отражений.
  - Барьеры `GroupMemoryBarrier()` в 19 заменённых compute-шейдерах с `groupshared` и ветвления `[branch]` `COMMITTED_TRIANGLE_HIT` вокруг вызовов `RayQuery.Committed*()` на Xe2.
  - Исправления `INTEL_TABLE_ATOMICS` (`t255` `SLOT_STRIDES`) и `lds_wave_fence`.
- **Нативная поддержка Intel XeSS 3.0.2 + XeSS Frame Generation 2x + XeLL** (включая проверку WHQL-подписи для `libxell.dll`).

---

## 💻 Системные требования

- **ОС:** Windows 10 или Windows 11 (64-бит)
- **Компоненты:** Microsoft Visual C++ 2015–2022 Redistributable (x64)
- **Видеокарта:** рекомендуется Intel Arc B580 (12 ГБ) / Intel Arc B570 (10 ГБ) с последними драйверами Intel Arc; также поддерживаются AMD Radeon и NVIDIA RTX с D3D12 SM 6.6 / Resource Binding Tier 3
- **Процессор:** x86-64-v3 с AVX2 (рекомендуется 8+ потоков)
- **ОЗУ:** минимум 16 ГБ (рекомендуется 24–32 ГБ)
- **Игра:** собственная легально приобретённая копия для Xbox Series (`game_scarlett_master.exe`)

---

## 🏗️ Сборка из исходного кода (GPL-3.0-or-later)

Полный исходный код модифицированного слоя совместимости (`vodka.exe`) и графического лаунчера (`VodkaBattlemage.exe`) доступен в этом репозитории под лицензией **GPL-3.0-or-later**:

```powershell
# 1. Сборка слоя совместимости (vodka.exe)
cargo build --release -p larp

# 2. Сборка графического лаунчера (VodkaBattlemage.exe)
cargo build --release --manifest-path apps/battlemage-launcher/Cargo.toml
```

---

## 📜 Лицензии и благодарности

- **Vodka Battlemage** распространяется по лицензии **GNU General Public License v3.0 или новее** ([LICENSE](LICENSE)).
- Базовый слой совместимости: **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (`v0.7.3`) и участники сообщества **`larp`**.
- Библиотеки runtime, автоматически загружаемые через `scripts/get-runtimes.ps1`, распространяются по лицензиям их официальных издателей (см. [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
