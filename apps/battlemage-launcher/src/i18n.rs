#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Pl,
    De,
    Ru,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Pl => "pl",
            Lang::De => "de",
            Lang::Ru => "ru",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_ascii_lowercase().as_str() {
            "en" => Some(Lang::En),
            "pl" => Some(Lang::Pl),
            "de" => Some(Lang::De),
            "ru" => Some(Lang::Ru),
            _ => None,
        }
    }
}

pub struct Strings {
    pub subtitle: &'static str,
    pub update_banner_prefix: &'static str,
    pub update_download_btn: &'static str,
    pub update_downloading: &'static str,
    pub update_verifying: &'static str,
    pub update_installing: &'static str,
    pub update_install_err: &'static str,
    pub update_open_browser_btn: &'static str,
    pub update_checking: &'static str,
    pub update_up_to_date: &'static str,
    pub update_check_btn: &'static str,
    pub update_failed: &'static str,
    pub hw_section: &'static str,
    pub gpu_label: &'static str,
    pub cpu_label: &'static str,
    pub ram_label: &'static str,
    pub profile_label: &'static str,
    pub profile_b580: &'static str,
    pub profile_b570: &'static str,
    pub profile_intel_other: &'static str,
    pub profile_amd: &'static str,
    pub profile_nvidia: &'static str,
    pub profile_unknown: &'static str,
    pub game_section: &'static str,
    pub game_hint: &'static str,
    pub browse_btn: &'static str,
    pub game_found: &'static str,
    pub game_not_found: &'static str,
    pub saves_label: &'static str,
    pub saves_import_folder_btn: &'static str,
    pub saves_import_zip_btn: &'static str,
    pub saves_open_btn: &'static str,
    pub saves_imported_ok: &'static str,
    pub saves_imported_backup: &'static str,
    pub saves_import_err: &'static str,
    pub saves_invalid_err: &'static str,
    pub mode_section: &'static str,
    pub mode_fg2x_title: &'static str,
    pub mode_fg2x_desc: &'static str,
    pub mode_native_title: &'static str,
    pub mode_native_desc: &'static str,
    pub mode_1080p_fg_title: &'static str,
    pub mode_1080p_fg_desc: &'static str,
    pub resolution_label: &'static str,
    pub display_label: &'static str,
    pub display_recommended_hint: &'static str,
    pub runtimes_ready: &'static str,
    pub runtimes_missing: &'static str,
    pub install_runtimes_btn: &'static str,
    pub installing_runtimes: &'static str,
    pub play_btn: &'static str,
    pub play_install_btn: &'static str,
    pub game_running: &'static str,
    pub legal_footer: &'static str,
    pub licenses_btn: &'static str,
    pub github_btn: &'static str,
    pub licenses_title: &'static str,
    pub licenses_body: &'static str,
    pub close_btn: &'static str,
    pub missing_vodka_err: &'static str,
    pub launch_err_prefix: &'static str,
}

pub fn strings(lang: Lang) -> &'static Strings {
    match lang {
        Lang::En => &EN,
        Lang::Pl => &PL,
        Lang::De => &DE,
        Lang::Ru => &RU,
    }
}

static EN: Strings = Strings {
    subtitle: "Compatibility layer tuned for Intel Arc B580 / B570 (Xe2 Battlemage)",
    update_banner_prefix: "UPDATE AVAILABLE:",
    update_download_btn: "Update Now",
    update_downloading: "Downloading update...",
    update_verifying: "Verifying SHA-256...",
    update_installing: "Installing update & restarting...",
    update_install_err: "Auto-update failed:",
    update_open_browser_btn: "Open GitHub",
    update_checking: "Checking for updates...",
    update_up_to_date: "Up to date",
    update_check_btn: "Check for updates",
    update_failed: "Could not check for updates",
    hw_section: "1. Detected Hardware (Auto-Configured)",
    gpu_label: "Graphics Card:",
    cpu_label: "Processor:",
    ram_label: "System RAM:",
    profile_label: "Active Profile:",
    profile_b580: "Intel Arc B580 (Xe2 Battlemage) — XeSS + FG 2x, stable 4200 MB stream budget",
    profile_b570: "Intel Arc B570 (Xe2 Battlemage) — XeSS + FG 2x, 3600 MB budget (10 GB VRAM)",
    profile_intel_other: "Intel Arc — XeSS profile with safe Arc workarounds",
    profile_amd: "AMD Radeon — FidelityFX FSR profile",
    profile_nvidia: "NVIDIA GeForce — DLSS profile",
    profile_unknown: "Universal profile — safe defaults",
    game_section: "2. Original Game Folder & Save Game",
    game_hint: "Select your game folder (containing game_scarlett_master.exe or a game\\ subfolder).",
    browse_btn: "Browse Folder...",
    game_found: "Game executable found:",
    game_not_found: "No game folder selected yet (requires your own legally owned copy).",
    saves_label: "Game Save:",
    saves_import_folder_btn: "Import Save Folder...",
    saves_import_zip_btn: "Import Save (.zip)...",
    saves_open_btn: "Open Saves Folder",
    saves_imported_ok: "Save imported successfully!",
    saves_imported_backup: "Save imported! Previous saves backed up to:",
    saves_import_err: "Save import error:",
    saves_invalid_err: "Selected folder/archive does not look like a valid game save (no manifest/save folders found).",
    mode_section: "3. Launch Preset",
    mode_fg2x_title: "FrameGen 2x (Recommended)",
    mode_fg2x_desc: "720p→1080p XeSS Quality + 2x Frame Generation + XeLL — smoothest gameplay",
    mode_native_title: "Native (No FG)",
    mode_native_desc: "720p→1080p XeSS Quality without frame generation — lowest latency",
    mode_1080p_fg_title: "Native 1080p + FG 2x",
    mode_1080p_fg_desc: "Series X profile, XeSS Native AA 1080p + FG 2x — sharper visuals (B580)",
    resolution_label: "Resolution:",
    display_label: "Display:",
    display_recommended_hint: "Recommended: borderless — smoothest XeSS FG 2x frame pacing, lowest stutter & instant Alt+Tab on Windows 11 / Intel Arc.",
    runtimes_ready: "Required runtimes (D3D12, Upscaler/FG, SDL3): READY",
    runtimes_missing: "Missing runtimes — will download automatically from official publishers:",
    install_runtimes_btn: "Install Runtimes Now",
    installing_runtimes: "Downloading & SHA-256 verifying official runtimes...",
    play_btn: "PLAY",
    play_install_btn: "INSTALL RUNTIMES & PLAY",
    game_running: "Launching game...",
    legal_footer: "For original, legally owned game copies only. Contains NO game files. GPL-3.0-or-later, provided AS-IS with no warranty.",
    licenses_btn: "Licenses & Disclaimer",
    github_btn: "GitHub",
    licenses_title: "Licenses, Attribution & Legal Disclaimer",
    licenses_body: "VODKA BATTLEMAGE\n\n\
1. FOR ORIGINAL LEGALLY OWNED COPIES ONLY\n\
This project contains NO game files, game code, assets, saves, or DRM bypasses. You must supply your own legally acquired copy of the title.\n\n\
2. NO WARRANTY / NO LIABILITY (AS-IS)\n\
This software is provided \"AS IS\", without warranty of any kind. The authors and contributors accept NO liability for any damages, data loss, corrupted saves, or hardware/driver issues.\n\n\
3. INDEPENDENT COMMUNITY PROJECT\n\
Not affiliated with, endorsed by, or associated with Rockstar Games, Take-Two Interactive, Microsoft, Intel Corporation, AMD, or NVIDIA.\n\n\
4. OPEN-SOURCE LICENSES & CREDITS\n\
- Vodka Battlemage & VODKA / larp layer: GNU GPL-3.0-or-later (fork of skuza-oss/vodka and larp).\n\
- Microsoft Direct3D 12 Agility SDK: downloaded directly from Microsoft NuGet under Microsoft Software License Terms.\n\
- Intel XeSS SDK (XeSS / XeSS-FG / XeLL): downloaded directly from Intel official releases under Intel Simplified Software License.\n\
- SDL3: downloaded directly from libsdl-org under zlib License.\n\
- AMD FidelityFX / NVIDIA DLSS / Streamline: downloaded only for matching GPUs from their official publishers.",
    close_btn: "Close",
    missing_vodka_err: "vodka.exe was not found next to the launcher. Please reinstall Vodka Battlemage.",
    launch_err_prefix: "Launch error:",
};

static PL: Strings = Strings {
    subtitle: "Warstwa kompatybilności zoptymalizowana pod Intel Arc B580 / B570",
    update_banner_prefix: "DOSTĘPNA AKTUALIZACJA:",
    update_download_btn: "Aktualizuj teraz",
    update_downloading: "Pobieranie aktualizacji...",
    update_verifying: "Weryfikacja SHA-256...",
    update_installing: "Instalowanie aktualizacji i restart...",
    update_install_err: "Błąd auto-aktualizacji:",
    update_open_browser_btn: "Otwórz GitHub",
    update_checking: "Sprawdzanie aktualizacji...",
    update_up_to_date: "Masz najnowszą wersję",
    update_check_btn: "Sprawdź aktualizacje",
    update_failed: "Nie udało się sprawdzić aktualizacji",
    hw_section: "1. Wykryty sprzęt (automatyczny dobór ustawień)",
    gpu_label: "Karta graficzna:",
    cpu_label: "Procesor:",
    ram_label: "Pamięć RAM:",
    profile_label: "Aktywny profil:",
    profile_b580: "Intel Arc B580 (Xe2 Battlemage) — XeSS + FG 2x, stabilny budżet 4200 MB",
    profile_b570: "Intel Arc B570 (Xe2 Battlemage) — XeSS + FG 2x, budżet 3600 MB (10 GB VRAM)",
    profile_intel_other: "Intel Arc — profil XeSS z bezpiecznymi obejściami Arc",
    profile_amd: "AMD Radeon — profil FidelityFX FSR",
    profile_nvidia: "NVIDIA GeForce — profil DLSS",
    profile_unknown: "Profil uniwersalny — bezpieczne ustawienia domyślne",
    game_section: "2. Folder z oryginalną kopią gry i zapisy",
    game_hint: "Wskaż główny folder gry (zawierający game_scarlett_master.exe lub podfolder game\\).",
    browse_btn: "Wybierz folder...",
    game_found: "Znaleziono plik wykonywalny gry:",
    game_not_found: "Nie wybrano jeszcze folderu z grą (wymagana własna, legalna kopia).",
    saves_label: "Zapis gry:",
    saves_import_folder_btn: "Dodaj zapis (folder)...",
    saves_import_zip_btn: "Dodaj zapis (.zip)...",
    saves_open_btn: "Otwórz folder zapisów",
    saves_imported_ok: "Zapis gry został dodany!",
    saves_imported_backup: "Zapis gry dodany! Kopia poprzedniego zapisu w:",
    saves_import_err: "Błąd importu zapisu:",
    saves_invalid_err: "Wybrany folder/plik nie wygląda na poprawny zapis gry (brak plików manifest/kontenerów).",
    mode_section: "3. Tryb uruchamiania",
    mode_fg2x_title: "FrameGen 2x (Zalecane)",
    mode_fg2x_desc: "720p→1080p XeSS Quality + Frame Generation 2x + XeLL — najlepsza płynność",
    mode_native_title: "Natywny (bez FG)",
    mode_native_desc: "720p→1080p XeSS Quality bez generowania klatek — najniższe opóźnienie",
    mode_1080p_fg_title: "1080p Natywny + FG 2x",
    mode_1080p_fg_desc: "Profil Series X, XeSS Native AA 1080p + FG 2x — ostrzejszy obraz (zalecane B580)",
    resolution_label: "Rozdzielczość:",
    display_label: "Tryb ekranu:",
    display_recommended_hint: "Zalecany: borderless — najrówniejszy frame pacing XeSS FG 2x, mniej przycięć i błyskawiczny Alt+Tab na Windows 11 / Intel Arc.",
    runtimes_ready: "Wymagane biblioteki (D3D12, Upscaler/FG, SDL3): GOTOWE",
    runtimes_missing: "Brakujące biblioteki runtime — pobiorą się automatycznie z oficjalnych źródeł:",
    install_runtimes_btn: "Pobierz biblioteki teraz",
    installing_runtimes: "Pobieranie i weryfikacja SHA-256 oficjalnych bibliotek...",
    play_btn: "URUCHOM GRĘ",
    play_install_btn: "ZAINSTALUJ BIBLIOTEKI I URUCHOM",
    game_running: "Uruchamianie gry...",
    legal_footer: "Tylko dla oryginalnych, legalnie posiadanych kopii gry. Brak plików gry. Licencja GPL-3.0-or-later, bez gwarancji (AS-IS).",
    licenses_btn: "Licencje i zastrzeżenia",
    github_btn: "GitHub",
    licenses_title: "Licencje, źródła i zastrzeżenia prawne",
    licenses_body: "VODKA BATTLEMAGE\n\n\
1. TYLKO DLA ORYGINALNYCH KOPII GRY\n\
Ten projekt NIE zawiera żadnych plików gry, zasobów, zapisów ani obejść zabezpieczeń. Wymagana jest własna, legalnie nabyta kopia gry.\n\n\
2. BRAK GWARANCJI I ODPOWIEDZIALNOŚCI (AS-IS)\n\
Oprogramowanie jest udostępniane w stanie takim, w jakim jest (\"AS IS\"), bez jakiejkolwiek gwarancji. Autorzy nie ponoszą żadnej odpowiedzialności za ewentualne szkody, utratę danych, uszkodzenie zapisów ani problemy sprzętowe.\n\n\
3. NIEZALEŻNY PROJEKT SPOŁECZNOŚCIOWY\n\
Projekt nie jest powiązany, wspierany ani zatwierdzony przez Rockstar Games, Take-Two Interactive, Microsoft, Intel Corporation, AMD ani NVIDIA.\n\n\
4. LICENCJE OPEN-SOURCE I PODZIĘKOWANIA\n\
- Vodka Battlemage & warstwa VODKA / larp: GNU GPL-3.0-or-later (fork projektu skuza-oss/vodka oraz larp).\n\
- Microsoft Direct3D 12 Agility SDK: pobierane bezpośrednio z NuGet (Microsoft Software License Terms).\n\
- Intel XeSS SDK (XeSS / XeSS-FG / XeLL): pobierane bezpośrednio z oficjalnego wydania Intel (Intel Simplified Software License).\n\
- SDL3: pobierane z oficjalnego wydania libsdl-org (zlib License).\n\
- AMD FidelityFX / NVIDIA DLSS / Streamline: pobierane wyłącznie na kartach odpowiednich producentów z ich oficjalnych repozytoriów.",
    close_btn: "Zamknij",
    missing_vodka_err: "Nie znaleziono pliku vodka.exe obok launchera. Przeinstaluj Vodka Battlemage.",
    launch_err_prefix: "Błąd uruchamiania:",
};

static DE: Strings = Strings {
    subtitle: "Kompatibilitätsschicht optimiert für Intel Arc B580 / B570 (Xe2 Battlemage)",
    update_banner_prefix: "UPDATE VERFÜGBAR:",
    update_download_btn: "Jetzt aktualisieren",
    update_downloading: "Update wird heruntergeladen...",
    update_verifying: "SHA-256 wird geprüft...",
    update_installing: "Update wird installiert & neu gestartet...",
    update_install_err: "Auto-Update fehlgeschlagen:",
    update_open_browser_btn: "GitHub öffnen",
    update_checking: "Suche nach Updates...",
    update_up_to_date: "Aktuell",
    update_check_btn: "Nach Updates suchen",
    update_failed: "Update-Prüfung fehlgeschlagen",
    hw_section: "1. Erkannte Hardware (Automatisch konfiguriert)",
    gpu_label: "Grafikkarte:",
    cpu_label: "Prozessor:",
    ram_label: "Arbeitsspeicher:",
    profile_label: "Aktives Profil:",
    profile_b580: "Intel Arc B580 (Xe2 Battlemage) — XeSS + FG 2x, stabiles 4200 MB Budget",
    profile_b570: "Intel Arc B570 (Xe2 Battlemage) — XeSS + FG 2x, 3600 MB Budget (10 GB VRAM)",
    profile_intel_other: "Intel Arc — XeSS-Profil mit sicheren Arc-Workarounds",
    profile_amd: "AMD Radeon — FidelityFX FSR-Profil",
    profile_nvidia: "NVIDIA GeForce — DLSS-Profil",
    profile_unknown: "Universalprofil — sichere Standardwerte",
    game_section: "2. Original-Spieleordner & Spielstand",
    game_hint: "Wähle deinen Spieleordner (enthält game_scarlett_master.exe oder Unterordner game\\).",
    browse_btn: "Ordner wählen...",
    game_found: "Spieldatei gefunden:",
    game_not_found: "Noch kein Spieleordner ausgewählt (eigene legale Kopie erforderlich).",
    saves_label: "Spielstand:",
    saves_import_folder_btn: "Spielstand-Ordner...",
    saves_import_zip_btn: "Spielstand (.zip)...",
    saves_open_btn: "Speicherordner öffnen",
    saves_imported_ok: "Spielstand erfolgreich importiert!",
    saves_imported_backup: "Spielstand importiert! Backup der alten Spielstände in:",
    saves_import_err: "Fehler beim Import:",
    saves_invalid_err: "Ausgewählter Ordner/Archiv ist kein gültiger Spielstand (keine manifest-/Speicherdaten gefunden).",
    mode_section: "3. Startprofil",
    mode_fg2x_title: "FrameGen 2x (Empfohlen)",
    mode_fg2x_desc: "720p→1080p XeSS Quality + 2x Frame Generation + XeLL — flüssigstes Gameplay",
    mode_native_title: "Nativ (Ohne FG)",
    mode_native_desc: "720p→1080p XeSS Quality ohne Frame Generation — niedrigste Latenz",
    mode_1080p_fg_title: "Nativ 1080p + FG 2x",
    mode_1080p_fg_desc: "Series X Profil, XeSS Native AA 1080p + FG 2x — schärferes Bild (B580)",
    resolution_label: "Auflösung:",
    display_label: "Anzeigemodus:",
    display_recommended_hint: "Empfohlen: borderless — gleichmäßigstes XeSS FG 2x Frame-Pacing, weniger Ruckler & sofortiges Alt+Tab unter Windows 11 / Intel Arc.",
    runtimes_ready: "Benötigte Laufzeiten (D3D12, Upscaler/FG, SDL3): BEREIT",
    runtimes_missing: "Fehlende Laufzeiten — werden automatisch von offiziellen Quellen geladen:",
    install_runtimes_btn: "Laufzeiten jetzt installieren",
    installing_runtimes: "Lade offizielle Laufzeiten herunter & prüfe SHA-256...",
    play_btn: "SPIELEN",
    play_install_btn: "LAUFZEITEN INSTALLIEREN & SPIELEN",
    game_running: "Spiel wird gestartet...",
    legal_footer: "Nur für originale, legal erworbene Spielkopien. Enthält KEINE Spieldateien. GPL-3.0-or-later, ohne Gewährleistung (AS-IS).",
    licenses_btn: "Lizenzen & Haftung",
    github_btn: "GitHub",
    licenses_title: "Lizenzen, Hinweise & Haftungsausschluss",
    licenses_body: "VODKA BATTLEMAGE\n\n\
1. NUR FÜR ORIGINALE, LEGAL ERWORBENE KOPIEN\n\
Dieses Projekt enthält KEINE Spieldateien, keinen Spielcode, keine Assets, keine Spielstände und keine DRM-Umgehungen.\n\n\
2. KEINE GEWÄHRLEISTUNG / KEINE HAFTUNG (AS-IS)\n\
Diese Software wird \"WIE BESEHEN\" (AS-IS) ohne jede Garantie bereitgestellt. Die Autoren übernehmen keine Haftung für Schäden, Datenverlust oder Hardwareprobleme.\n\n\
3. UNABHÄNGIGES COMMUNITY-PROJEKT\n\
Nicht verbunden mit oder unterstützt von Rockstar Games, Take-Two Interactive, Microsoft, Intel Corporation, AMD oder NVIDIA.\n\n\
4. OPEN-SOURCE-LIZENZEN & QUELLEN\n\
- Vodka Battlemage & VODKA / larp: GNU GPL-3.0-or-later (Fork von skuza-oss/vodka und larp).\n\
- Microsoft Direct3D 12 Agility SDK: offiziell von Microsoft NuGet.\n\
- Intel XeSS SDK (XeSS / XeSS-FG / XeLL): offiziell von Intel.\n\
- SDL3: offiziell von libsdl-org (zlib License).\n\
- AMD FidelityFX / NVIDIA DLSS / Streamline: nur für passende GPUs von den jeweiligen Herstellern.",
    close_btn: "Schließen",
    missing_vodka_err: "vodka.exe wurde neben dem Launcher nicht gefunden. Bitte Vodka Battlemage neu installieren.",
    launch_err_prefix: "Startfehler:",
};

static RU: Strings = Strings {
    subtitle: "Слой совместимости, оптимизированный для Intel Arc B580 / B570 (Xe2 Battlemage)",
    update_banner_prefix: "ДОСТУПНО ОБНОВЛЕНИЕ:",
    update_download_btn: "Обновить сейчас",
    update_downloading: "Загрузка обновления...",
    update_verifying: "Проверка SHA-256...",
    update_installing: "Установка обновления и перезапуск...",
    update_install_err: "Ошибка автообновления:",
    update_open_browser_btn: "Открыть GitHub",
    update_checking: "Проверка обновлений...",
    update_up_to_date: "Актуальная версия",
    update_check_btn: "Проверить обновления",
    update_failed: "Не удалось проверить обновления",
    hw_section: "1. Обнаруженное оборудование (Автонастройка)",
    gpu_label: "Видеокарта:",
    cpu_label: "Процессор:",
    ram_label: "Оперативная память:",
    profile_label: "Активный профиль:",
    profile_b580: "Intel Arc B580 (Xe2 Battlemage) — XeSS + FG 2x, стабильный бюджет 4200 МБ",
    profile_b570: "Intel Arc B570 (Xe2 Battlemage) — XeSS + FG 2x, бюджет 3600 МБ (10 ГБ VRAM)",
    profile_intel_other: "Intel Arc — профиль XeSS с безопасными обходными решениями Arc",
    profile_amd: "AMD Radeon — профиль FidelityFX FSR",
    profile_nvidia: "NVIDIA GeForce — профиль DLSS",
    profile_unknown: "Универсальный профиль — безопасные настройки",
    game_section: "2. Папка с оригинальной игрой и сохранения",
    game_hint: "Укажите папку игры (содержащую game_scarlett_master.exe или подпапку game\\).",
    browse_btn: "Выбрать папку...",
    game_found: "Найден исполняемый файл игры:",
    game_not_found: "Папка игры ещё не выбрана (требуется собственная легальная копия).",
    saves_label: "Сохранение:",
    saves_import_folder_btn: "Добавить папку...",
    saves_import_zip_btn: "Добавить (.zip)...",
    saves_open_btn: "Открыть папку сохранений",
    saves_imported_ok: "Сохранение успешно добавлено!",
    saves_imported_backup: "Сохранение добавлено! Резервная копия старых сохранений в:",
    saves_import_err: "Ошибка импорта сохранения:",
    saves_invalid_err: "Выбранная папка/архив не похожа на корректное сохранение игры (нет файлов manifest).",
    mode_section: "3. Режим запуска",
    mode_fg2x_title: "FrameGen 2x (Рекомендуется)",
    mode_fg2x_desc: "720p→1080p XeSS Quality + Генерация кадров 2x + XeLL — максимальная плавность",
    mode_native_title: "Нативный (без FG)",
    mode_native_desc: "720p→1080p XeSS Quality без генерации кадров — минимальная задержка",
    mode_1080p_fg_title: "Нативный 1080p + FG 2x",
    mode_1080p_fg_desc: "Профиль Series X, XeSS Native AA 1080p + FG 2x — более чёткая картинка (B580)",
    resolution_label: "Разрешение:",
    display_label: "Режим экрана:",
    display_recommended_hint: "Рекомендуется: borderless — самый ровный фрейм-пейсинг XeSS FG 2x, меньше статтеров и мгновенный Alt+Tab в Windows 11 / Intel Arc.",
    runtimes_ready: "Необходимые библиотеки (D3D12, Upscaler/FG, SDL3): ГОТОВО",
    runtimes_missing: "Отсутствующие библиотеки — загрузятся автоматически с официальных источников:",
    install_runtimes_btn: "Установить библиотеки",
    installing_runtimes: "Загрузка и проверка SHA-256 официальных библиотек...",
    play_btn: "ИГРАТЬ",
    play_install_btn: "УСТАНОВИТЬ БИБЛИОТЕКИ И ИГРАТЬ",
    game_running: "Запуск игры...",
    legal_footer: "Только для оригинальных, легально приобретённых копий игры. Без файлов игры. GPL-3.0-or-later, AS-IS без гарантий.",
    licenses_btn: "Лицензии и отказ от отв.",
    github_btn: "GitHub",
    licenses_title: "Лицензии, авторы и отказ от ответственности",
    licenses_body: "VODKA BATTLEMAGE\n\n\
1. ТОЛЬКО ДЛЯ ОРИГИНАЛЬНЫХ ЛЕГАЛЬНЫХ КОПИЙ\n\
Этот проект НЕ содержит файлов игры, кода игры, ресурсов, сохранений или обходов DRM. Необходима собственная легально приобретённая копия.\n\n\
2. БЕЗ ГАРАНТИЙ И ОТВЕТСТВЕННОСТИ (AS-IS)\n\
ПО предоставляется «КАК ЕСТЬ» (AS IS), без каких-либо гарантий. Авторы не несут ответственности за ущерб, потерю данных, повреждение сохранений или проблемы с оборудованием.\n\n\
3. НЕЗАВИСИМЫЙ ПРОЕКТ СООБЩЕСТВА\n\
Проект не связан и не одобрен Rockstar Games, Take-Two Interactive, Microsoft, Intel Corporation, AMD или NVIDIA.\n\n\
4. ОТКРЫТЫЕ ЛИЦЕНЗИИ И ИСТОЧНИКИ\n\
- Vodka Battlemage и слой VODKA / larp: GNU GPL-3.0-or-later (форк skuza-oss/vodka и larp).\n\
- Microsoft Direct3D 12 Agility SDK: официальная загрузка с Microsoft NuGet.\n\
- Intel XeSS SDK (XeSS / XeSS-FG / XeLL): официальный релиз Intel.\n\
- SDL3: официальный релиз libsdl-org (zlib License).\n\
- AMD FidelityFX / NVIDIA DLSS / Streamline: загружаются только для соответствующих GPU с официальных репозиториев.",
    close_btn: "Закрыть",
    missing_vodka_err: "Файл vodka.exe не найден рядом с лаунчером. Переустановите Vodka Battlemage.",
    launch_err_prefix: "Ошибка запуска:",
};
