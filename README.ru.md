<p align="center">
  <a href="README.md">English</a> &nbsp;|&nbsp;
  <a href="README.pl.md">Polski</a> &nbsp;|&nbsp;
  <a href="README.de.md">Deutsch</a> &nbsp;|&nbsp;
  <b>🌐 Русский</b>
</p>

# Vodka Battlemage

> **Слой совместимости для Windows (Движок v2.0), оптимизированный под Intel Arc B580 / B570 (Xe2 Battlemage), и простой лаунчер в один клик — GPL-3.0 форк на базе [battlemage-unified](https://github.com/fuadaljami/battlemage-unified), [skuza-oss/vodka](https://github.com/skuza-oss/vodka) и `larp`.**

[![Последний релиз](https://img.shields.io/github/v/release/popeyexgamer-dev/vodka-battlemage?label=Release&color=00C7FD)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest)
[![Загрузки](https://img.shields.io/github/downloads/popeyexgamer-dev/vodka-battlemage/total?label=Downloads&color=2ea44f)](https://github.com/popeyexgamer-dev/vodka-battlemage/releases)
[![Лицензия: GPL v3](https://img.shields.io/badge/Лицензия-GPLv3-blue.svg)](LICENSE)
[![Платформа: Windows x64](https://img.shields.io/badge/Платформа-Windows%2010%2F11%20x64-0078D6.svg)](#системные-требования)
[![Целевая GPU: Intel Arc B580 / B570](https://img.shields.io/badge/GPU-Intel%20Arc%20B580%20%2F%20B570-00C7FD.svg)](#оптимизации-для-intel-arc-battlemage)
[![Поддержать](https://img.shields.io/badge/Support-Tipply%20(Paysafecard%20%2F%20Card%20%2F%20BLIK)-ff69b4.svg)](https://tipply.pl/@Papajgejmer)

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

1. **Скачайте:** Загрузите **`VodkaBattlemage-Setup-v2.2.2.exe`** (и `SHA256SUMS.txt`) со страницы [**Последнего релиза (Latest Release)**](https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest).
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
  - **Встроенный менеджер модов (вкладка `Моды`):** добавляйте `.dll`, `.asi` или `.zip` моды в один клик (умная распаковка `mods/`, поддержка `ViceHook.dll` + `.asi`), включайте/отключайте отдельные моды без пересборки шейдеров (`Cache: NONE`) или устанавливайте популярные моды сообщества напрямую из официальных релизов GitHub (**ViceX**, **Kerosene**, **Modmee Character Editor**, **x3GPS**, **Achievements**, **Exit Game**, **PandaMart**).
  - **Встроенный импорт сохранений:** добавляйте папку с сохранением или `.zip`-архив в один клик (автоматическое определение структуры и резервная копия текущих сохранений в `saves.bak_<время>`), плюс кнопка **Открыть папку сохранений**.
  - **Встроенная проверка обновлений:** проверяет GitHub Releases при запуске и показывает заметный **красный баннер в верхней части главного окна**, когда выходит новая версия.
  - **Автоопределение оборудования и режим Anti-Swap для 16 ГБ ОЗУ:** определяет видеокарту и VRAM через DXGI, процессор и ОЗУ. На ПК с **24–32+ ГБ ОЗУ** сохраняется полный бюджет стриминга (`4600 МБ` для Arc B580 / `3800 МБ` для Arc B570). На ПК с **≤16 ГБ ОЗУ** автоматически включается **режим Anti-Swap** (бюджет `2600 МБ` / `2200 МБ`, `LARP_KEEP_DRAWN_PIPELINES=0`, лимит `128 МБ` буфера шейдеров, 2 потока preload/DirectStorage, компактные кучи и облегчённый `settings.ini`), устраняющий падение до 10 FPS из-за файла подкачки и износ SSD без пересборки кэша шейдеров (`Cache: NONE`).
  - **Рекомендуемый режим экрана (`borderless`):** выделен зелёной подсказкой прямо в лаунчере для самого ровного фрейм-пейсинга Intel Arc XeSS FG, минимума статтеров и мгновенного Alt+Tab в Windows 11.
  - **3 готовых пресета запуска (1 клик):**
    1. **Плавные 60+ · XeSS + FG (Рекомендуется):** XeSS Balanced (`0.58`) + резкость (`0.45`) + Intel XeSS Frame Generation (`2x / 3x / 4x`) + XeLL — максимальная плавность и чёткость.
    2. **Нативный (без FG):** 720p→1080p XeSS Quality (`0.6667`) с минимальной задержкой ввода.
    3. **Высокое качество + FG:** 720p→1080p XeSS Quality (`0.6667`) + Frame Generation — повышенная чёткость (Arc B580).
  - **Фирменный лёгкий HUD (`F9`) и меню (`F10`) Arctic Cyan:** логотип Vodka Battlemage, фоновый поток 2 Гц (-50% нагрузки CPU/GPU) и отображение реального выходного FPS с FG в меню F10.
  - **Полная прекомпиляция шейдеров (`LARP_LAZY_PIPELINES=0`):** без статтеров во время игры (однократная пересборка кэша при обновлении с `v1.x`).
  - **Готовность из коробки на чистом ПК:** автоматически создаёт папки сохранений и кэша, а при первом запуске на Intel Arc формирует настроенный `settings.ini`.

---

## 🔧 Оптимизации Движка v2.0 для Intel Arc Battlemage

Движок v2.0 объединяет оптимизации Xe2 из **`battlemage-unified v0.8.0`** с собственными настройками Vodka Battlemage под Arc B580 / B570:

- **Перекрытие compute-диспатчей по умолчанию (`LARP_DISPATCH_OVERLAP=skinning`):** включено по умолчанию на Battlemage (выключено в стоке `v0.8.0`) для драйвера Intel `32.0.101.9261+`.
- **Безопасный лимит списков команд (`LARP_ARC_LISTS_AHEAD=640`) и безопасный пропуск интро (`LARP_SKIP_INTRO=1`):** предотвращает сбросы `0x887A0006` на Intel Arc и не ломает внутриигровые видео и мини-игры (*Feng Shui / Tenebrae Lux*).
- **Mesh Run & Rest Pipeline (`LARP_MESH_REST=Sig`, `LARP_MESH_RUN=1`):** устраняет вылеты `DXGI_ERROR_DEVICE_REMOVED` при минимальной нагрузке на CPU.
- **Оптимизатор DXIL Xe2 + `shader-replace\intel\`:** `Wave16`, `Native F16`, `RawLoadFuse`, `BoundedBias`, `CopyEngine=early` и специализированные шейдеры Intel для чистой воды и отражений.
- **Нативная поддержка Intel XeSS 3.0.2 + XeSS Frame Generation (`2x / 3x / 4x`) + XeLL.**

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
- Базовый движок и слой совместимости: **[fuadaljami/battlemage-unified](https://github.com/fuadaljami/battlemage-unified)** (`v0.8.0`), **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (`v0.7.3`) и участники сообщества **`larp`**.
- Библиотеки runtime, автоматически загружаемые через `scripts/get-runtimes.ps1`, распространяются по лицензиям их официальных издателей (см. [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
