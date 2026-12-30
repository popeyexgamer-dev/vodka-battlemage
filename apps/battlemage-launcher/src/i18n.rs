use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Pl,
    En,
}

impl Lang {
    pub fn detect_system() -> Self {
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        // Primary language ID 0x15 = Polish
        if (lang_id & 0x03FF) == 0x15 {
            Lang::Pl
        } else {
            Lang::En
        }
    }
}

pub struct Strings {
    pub subtitle: &'static str,
    pub update_banner_prefix: &'static str,
    pub update_download_btn: &'static str,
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
    pub mode_section: &'static str,
    pub mode_fg2x_title: &'static str,
    pub mode_fg2x_desc: &'static str,
    pub mode_native_title: &'static str,
    pub mode_native_desc: &'static str,
    pub mode_1080p_fg_title: &'static str,
    pub mode_1080p_fg_desc: &'static str,
    pub resolution_label: &'static str,
    pub display_label: &'static str,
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
        Lang::Pl => &PL,
        Lang::En => &EN,
    }
}

static PL: Strings = Strings {
    subtitle: "Warstwa kompatybilności zoptymalizowana pod Intel Arc B580 / B570",
    update_banner_prefix: "DOSTĘPNA AKTUALIZACJA:",
    update_download_btn: "Pobierz nową wersję",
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
    game_section: "2. Folder z oryginalną kopią gry",
    game_hint: "Wskaż główny folder gry (zawierający game_scarlett_master.exe lub podfolder game\\).",
    browse_btn: "Wybierz folder...",
    game_found: "Znaleziono plik wykonywalny gry:",
    game_not_found: "Nie wybrano jeszcze folderu z grą (wymagana własna, legalna kopia).",
    mode_section: "3. Tryb uruchamiania",
    mode_fg2x_title: "FrameGen 2x (Zalecane)",
    mode_fg2x_desc: "720p→1080p XeSS Quality + Frame Generation 2x + XeLL — najlepsza płynność",
    mode_native_title: "Natywny (bez FG)",
    mode_native_desc: "720p→1080p XeSS Quality bez generowania klatek — najniższe opóźnienie",
    mode_1080p_fg_title: "1080p Natywny + FG 2x",
    mode_1080p_fg_desc: "Profil Series X, XeSS Native AA 1080p + FG 2x — ostrzejszy obraz (zalecane B580)",
    resolution_label: "Rozdzielczość:",
    display_label: "Okno:",
    runtimes_ready: "Wymagane biblioteki (D3D12, Upscaler/FG, SDL3): GOTOWE",
    runtimes_missing: "Brakujące biblioteki runtime — pobiorą się automatycznie z oficjalnych źródeł:",
    install_runtimes_btn: "Pobierz biblioteki teraz",
    installing_runtimes: "Pobieranie i weryfikacja SHA-256 oficjalnych bibliotek...",
    play_btn: "URUCHOM GRĘ",
    play_install_btn: "ZAINSTALUJ BIBLIOTEKI I URUCHOM",
    game_running: "Gra jest uruchomiona (zamknij grę, aby zmienić tryb)...",
    legal_footer: "Tylko dla oryginalnych, legalnie posiadanych kopii gry. Brak plików gry. Licencja GPL-3.0-or-later, bez gwarancji (AS-IS).",
    licenses_btn: "Licencje i zastrzeżenia",
    github_btn: "GitHub",
    licenses_title: "Licencje, autorstwo i zastrzeżenia prawne",
    licenses_body: "VODKA BATTLEMAGE\n\n\
1. TYLKO DLA ORYGINALNYCH KOPII GRY\n\
Ten projekt NIE zawiera żadnych plików gry, zasobów, kodów, zapisów ani obejść zabezpieczeń. Aby korzystać z programu, musisz posiadać własną, legalną kopię gry.\n\n\
2. BRAK ODPOWIEDZIALNOŚCI (AS-IS)\n\
Oprogramowanie dostarczane jest w stanie \"takim, jakim jest\" (AS-IS), bez jakichkolwiek gwarancji. Autorzy nie ponoszą odpowiedzialności za jakiekolwiek szkody, utratę danych, uszkodzenie zapisów ani problemy sprzętowe.\n\n\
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

static EN: Strings = Strings {
    subtitle: "Compatibility layer tuned for Intel Arc B580 / B570 (Xe2 Battlemage)",
    update_banner_prefix: "UPDATE AVAILABLE:",
    update_download_btn: "Download Update",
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
    game_section: "2. Original Game Folder",
    game_hint: "Select your game folder (containing game_scarlett_master.exe or a game\\ subfolder).",
    browse_btn: "Browse Folder...",
    game_found: "Game executable found:",
    game_not_found: "No game folder selected yet (requires your own legally owned copy).",
    mode_section: "3. Launch Preset",
    mode_fg2x_title: "FrameGen 2x (Recommended)",
    mode_fg2x_desc: "720p→1080p XeSS Quality + 2x Frame Generation + XeLL — smoothest gameplay",
    mode_native_title: "Native (No FG)",
    mode_native_desc: "720p→1080p XeSS Quality without frame generation — lowest latency",
    mode_1080p_fg_title: "Native 1080p + FG 2x",
    mode_1080p_fg_desc: "Series X profile, XeSS Native AA 1080p + FG 2x — sharper visuals (B580)",
    resolution_label: "Resolution:",
    display_label: "Display:",
    runtimes_ready: "Required runtimes (D3D12, Upscaler/FG, SDL3): READY",
    runtimes_missing: "Missing runtimes — will download automatically from official publishers:",
    install_runtimes_btn: "Install Runtimes Now",
    installing_runtimes: "Downloading & SHA-256 verifying official runtimes...",
    play_btn: "PLAY",
    play_install_btn: "INSTALL RUNTIMES & PLAY",
    game_running: "Game is running (close the game to change presets)...",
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
