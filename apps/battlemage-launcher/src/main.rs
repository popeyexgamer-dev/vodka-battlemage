#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hw;
mod i18n;
mod mods;
mod updater;

use eframe::egui;
use hw::{GpuProfile, HardwareInfo};
use i18n::{Lang, strings};
use mods::{
    CATALOG_MODS, CatalogManifest, CatalogModDef, CatalogOpMsg, InstalledMod, ModKind,
};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use updater::{APP_VERSION, RELEASES_PAGE_URL, SelfUpdateMsg, UpdateState};

const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
const SUPPORT_QR_PNG: &[u8] = include_bytes!("../assets/support_qr.png");
const SUPPORT_URL: &str = "https://tipply.pl/@Papajgejmer";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum LaunchMode {
    FrameGen2x,
    Native,
    Native1080pFg2x,
}

fn default_fg_mult() -> String {
    "2x".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LauncherConfig {
    game_dir: String,
    mode: LaunchMode,
    resolution: String,
    display_mode: String,
    lang: Option<String>,
    #[serde(default = "default_fg_mult")]
    fg_multiplier: String,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            game_dir: String::new(),
            mode: LaunchMode::FrameGen2x,
            resolution: "1920x1080".to_string(),
            display_mode: "borderless".to_string(),
            lang: None,
            fg_multiplier: default_fg_mult(),
        }
    }
}

enum RuntimeInstallMsg {
    Line(String),
    Done(Result<(), String>),
}

#[derive(Debug, Clone)]
enum SelfUpdateUiState {
    Idle,
    Downloading {
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    },
    Verifying,
    Installing,
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppTab {
    Play,
    Mods,
}

#[derive(Debug, Clone)]
enum CatalogBusyState {
    Idle,
    Downloading {
        mod_id: String,
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    },
    Extracting {
        mod_id: String,
    },
}

struct VodkaBattlemageApp {
    hw: HardwareInfo,
    cfg: LauncherConfig,
    lang: Lang,
    active_tab: AppTab,
    exe_dir: PathBuf,
    installed_mods: Vec<InstalledMod>,
    catalog_manifest: CatalogManifest,
    catalog_rx: Option<Receiver<CatalogOpMsg>>,
    catalog_busy: CatalogBusyState,
    mods_status_ok: Option<String>,
    mods_status_err: Option<String>,
    update_state: UpdateState,
    update_rx: Option<Receiver<UpdateState>>,
    self_update_rx: Option<Receiver<SelfUpdateMsg>>,
    self_update_ui: SelfUpdateUiState,
    install_rx: Option<Receiver<RuntimeInstallMsg>>,
    install_log: Vec<String>,
    install_and_launch: bool,
    close_after_launch: bool,
    status_error: Option<String>,
    save_status_ok: Option<String>,
    save_status_err: Option<String>,
    gfx_reset_ok: Option<String>,
    gfx_reset_err: Option<String>,
    footer_notice: Option<(String, std::time::Instant, bool)>,
    show_licenses: bool,
    show_support: bool,
    logo_tex: Option<egui::TextureHandle>,
    support_qr_tex: Option<egui::TextureHandle>,
    simulate_update: bool,
}

impl VodkaBattlemageApp {
    fn new(cc: &eframe::CreationContext<'_>, simulate_update: bool) -> Self {
        configure_theme(&cc.egui_ctx);

        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));

        let hw = HardwareInfo::detect();
        let mut cfg = load_config();
        if !matches!(cfg.fg_multiplier.as_str(), "2x" | "3x" | "4x") {
            cfg.fg_multiplier = default_fg_mult();
        }
        let lang = cfg
            .lang
            .as_deref()
            .and_then(Lang::from_code)
            .unwrap_or(Lang::En);

        let logo_tex = load_logo_texture(&cc.egui_ctx);
        let support_qr_tex = load_png_texture(&cc.egui_ctx, "vb_support_qr", SUPPORT_QR_PNG);
        let installed_mods = mods::scan_installed_mods(&exe_dir);
        let catalog_manifest = mods::load_catalog_manifest(&mods::primary_mods_dir(&exe_dir));

        let mut app = Self {
            hw,
            cfg,
            lang,
            active_tab: AppTab::Play,
            exe_dir,
            installed_mods,
            catalog_manifest,
            catalog_rx: None,
            catalog_busy: CatalogBusyState::Idle,
            mods_status_ok: None,
            mods_status_err: None,
            update_state: UpdateState::Checking,
            update_rx: None,
            self_update_rx: None,
            self_update_ui: SelfUpdateUiState::Idle,
            install_rx: None,
            install_log: Vec::new(),
            install_and_launch: false,
            close_after_launch: false,
            status_error: None,
            save_status_ok: None,
            save_status_err: None,
            gfx_reset_ok: None,
            gfx_reset_err: None,
            footer_notice: None,
            show_licenses: false,
            show_support: false,
            logo_tex,
            support_qr_tex,
            simulate_update,
        };
        app.start_update_check();
        app
    }

    fn start_update_check(&mut self) {
        if self.self_update_rx.is_some() {
            return;
        }
        if self.simulate_update {
            self.update_state = UpdateState::Available {
                latest_version: "v1.0.6".to_string(),
                release_url: RELEASES_PAGE_URL.to_string(),
                notes_preview: "Simulated update preview — 1-click auto-updater ready".to_string(),
                installer_url: None,
                installer_name: None,
                sha256sums_url: None,
            };
            return;
        }
        self.update_state = UpdateState::Checking;
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let state = updater::check_latest_release();
            let _ = tx.send(state);
        });
    }

    fn start_self_update(
        &mut self,
        installer_url: String,
        installer_name: String,
        sha256sums_url: Option<String>,
    ) {
        if self.self_update_rx.is_some() {
            return;
        }
        self.self_update_ui = SelfUpdateUiState::Downloading {
            downloaded_bytes: 0,
            total_bytes: None,
        };
        let (tx, rx) = mpsc::channel();
        self.self_update_rx = Some(rx);
        std::thread::spawn(move || {
            let res = updater::download_and_verify_installer(
                &installer_url,
                &installer_name,
                sha256sums_url.as_deref(),
                |msg| {
                    let _ = tx.send(msg);
                },
            );
            match res {
                Ok(path) => {
                    let _ = tx.send(SelfUpdateMsg::ReadyToInstall(path));
                }
                Err(err) => {
                    let _ = tx.send(SelfUpdateMsg::Failed(err));
                }
            }
        });
    }

    fn resolved_game_exe(&self) -> Option<PathBuf> {
        let raw = self.cfg.game_dir.trim();
        if raw.is_empty() {
            return None;
        }
        let base = PathBuf::from(raw);
        let candidates = [
            base.clone(),
            base.join("game_scarlett_master.exe"),
            base.join("game").join("game_scarlett_master.exe"),
        ];
        candidates
            .into_iter()
            .find(|p| p.is_file() && p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("game_scarlett_master.exe")))
    }

    fn missing_runtime_components(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();
        for comp in self.hw.required_runtime_components() {
            let ok = match comp {
                "D3D12" => self.exe_dir.join("D3D12").join("D3D12Core.dll").is_file(),
                "XeSS" => {
                    let x = self.exe_dir.join("xess");
                    x.join("libxess.dll").is_file()
                        && x.join("libxess_fg.dll").is_file()
                        && x.join("libxell.dll").is_file()
                }
                "FSR" => {
                    let f = self.exe_dir.join("fsr");
                    f.join("amd_fidelityfx_upscaler_dx12.dll").is_file()
                        && f.join("amd_fidelityfx_framegeneration_dx12.dll").is_file()
                }
                "DLSS" => self.exe_dir.join("dlss").join("nvngx_dlss.dll").is_file(),
                "Streamline" => self
                    .exe_dir
                    .join("streamline")
                    .join("sl.interposer.dll")
                    .is_file(),
                "MFG" => self.exe_dir.join("mfg").join("MFGUnlocker.dll").is_file(),
                "SDL3" => self.exe_dir.join("SDL3.dll").is_file(),
                _ => true,
            };
            if !ok {
                missing.push(comp);
            }
        }
        missing
    }

    fn start_runtime_install(&mut self, launch_after: bool) {
        if self.install_rx.is_some() {
            return;
        }
        let missing = self.missing_runtime_components();
        if missing.is_empty() {
            if launch_after {
                self.launch_game();
            }
            return;
        }
        let script = self.exe_dir.join("scripts").join("get-runtimes.ps1");
        if !script.is_file() {
            self.status_error = Some(format!("Missing installer script: {}", script.display()));
            return;
        }

        self.status_error = None;
        self.install_log.clear();
        self.install_and_launch = launch_after;
        let comps = missing.join(",");
        let dest = self.exe_dir.clone();
        let (tx, rx) = mpsc::channel();
        self.install_rx = Some(rx);

        std::thread::spawn(move || {
            let _ = tx.send(RuntimeInstallMsg::Line(format!(
                "Installing: {comps} ..."
            )));
            let child = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                    &script.to_string_lossy(),
                    "-Destination",
                    &dest.to_string_lossy(),
                    "-Components",
                    &comps,
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn();

            let mut child = match child {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(RuntimeInstallMsg::Done(Err(e.to_string())));
                    return;
                }
            };

            if let Some(stdout) = child.stdout.take() {
                let tx_out = tx.clone();
                std::thread::spawn(move || {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        let t = line.trim().to_string();
                        if !t.is_empty() {
                            let _ = tx_out.send(RuntimeInstallMsg::Line(t));
                        }
                    }
                });
            }

            let mut err_lines = Vec::new();
            if let Some(stderr) = child.stderr.take() {
                let reader = BufReader::new(stderr);
                for line in reader.lines().map_while(Result::ok) {
                    let t = line.trim().to_string();
                    if !t.is_empty() {
                        err_lines.push(t.clone());
                        let _ = tx.send(RuntimeInstallMsg::Line(t));
                    }
                }
            }

            match child.wait() {
                Ok(status) if status.success() => {
                    let _ = tx.send(RuntimeInstallMsg::Done(Ok(())));
                }
                Ok(status) => {
                    let msg = if let Some(first) = err_lines.first() {
                        first.clone()
                    } else {
                        format!("get-runtimes.ps1 exited with {status}")
                    };
                    let _ = tx.send(RuntimeInstallMsg::Done(Err(msg)));
                }
                Err(e) => {
                    let _ = tx.send(RuntimeInstallMsg::Done(Err(e.to_string())));
                }
            }
        });
    }

    fn launch_game(&mut self) {
        let s = strings(self.lang);
        self.status_error = None;

        let vodka_exe = self.exe_dir.join("vodka.exe");
        if !vodka_exe.is_file() {
            self.status_error = Some(s.missing_vodka_err.to_string());
            return;
        }
        let Some(game_exe) = self.resolved_game_exe() else {
            self.status_error = Some(s.game_not_found.to_string());
            return;
        };

        // Series S profile gives optimal VRAM/stability balance on 10-12 GB Intel Arc B580/B570
        let console_profile = "series-s";
        let stream_budget = self.hw.recommended_stream_budget_mb().to_string();
        let upscaler = self.hw.recommended_upscaler();
        let fg_gen = self.hw.recommended_frame_generator();
        let workers = self.hw.recommended_in_world_workers().to_string();

        let mut cmd = Command::new(&vodka_exe);
        cmd.current_dir(&self.exe_dir)
            .args([
                "run",
                &game_exe.to_string_lossy(),
                "--console",
                console_profile,
                "--execute",
                "--stream-budget",
                &stream_budget,
                "--",
                "-skipToIIS",
            ])
            .env("LARP_RESOLUTION", &self.cfg.resolution)
            .env("LARP_DISPLAY_MODE", &self.cfg.display_mode)
            .env("LARP_FRAME_RATE", "60")
            .env("LARP_UPSCALER", upscaler)
            .env("LARP_WATER_TAPS", "1")
            .env("LARP_SESSION_WATCH", "0")
            .env("LARP_SKIP_BINK", "0")
            .env("LARP_SKIP_INTRO", "1")
            .env("LARP_LAZY_PIPELINES", "0")
            .env("LARP_PERF_OVERLAY", "normal")
            .env("LARP_IN_WORLD_PIPELINE_WORKERS", &workers);

        // Runtime library paths for AMD / NVIDIA when installed beside vodka.exe
        match self.hw.profile {
            GpuProfile::AmdRadeon => {
                cmd.env("LARP_FSR_PATH", self.exe_dir.join("fsr"));
            }
            GpuProfile::NvidiaRtx => {
                cmd.env("LARP_DLSS_PATH", self.exe_dir.join("dlss"));
                cmd.env("LARP_STREAMLINE_DIR", self.exe_dir.join("streamline"));
                cmd.env(
                    "LARP_MFG_UNLOCKER",
                    self.exe_dir.join("mfg").join("MFGUnlocker.dll"),
                );
            }
            _ => {}
        }

        // Vodka Battlemage v2.0.1 Intel Arc Xe2 Battlemage (B580 / B570) tuned defaults:
        // - LARP_DISPATCH_OVERLAP=skinning overlaps phase-58 compute dispatches on driver 9261+
        // - LARP_ARC_LISTS_AHEAD=640 keeps GPU queue saturated without 0x887A0006 resets
        // - LARP_FG_BACKEND=default + LARP_MFG_UNLOCKER=0 prevent stale Streamline overrides
        if self.hw.is_intel() {
            cmd.env("LARP_D3D12_DRED", "")
                .env("LARP_ARC_LISTS_AHEAD", "640")
                .env("LARP_DISPATCH_OVERLAP", "skinning")
                .env("LARP_FG_BACKEND", "default")
                .env("LARP_MFG_UNLOCKER", "0");
        }

        // Automatic <=16 GB RAM Anti-Swap protection (24 GB / 32 GB+ PCs stay 100% untouched).
        // Every env var below is RUNTIME_ONLY in manifest.rs or uses the DARNER_* alias,
        // guaranteeing ZERO shader cache / warm-manifest invalidation (Cache: NONE).
        if self.hw.is_16gb_ram_mode() {
            cmd.env("LARP_KEEP_DRAWN_PIPELINES", "0")
                .env("LARP_KEEP_GRAPHICS_PIPELINES", "0")
                .env("LARP_PIPELINE_BLOBS_MEMORY_MB", "128")
                .env("LARP_PRELOAD_THREADS", "2")
                .env("LARP_CARD_COMPACT", "1")
                .env("LARP_GEOMETRY_CHUNK_MB", "2")
                .env("DARNER_DSTORAGE_WORKERS", "2")
                .env("DARNER_DSTORAGE_STAGING_MB", "16");
        }

        // Seed a tuned Intel Arc settings.ini on fresh installs (never overwrites existing user settings)
        if self.hw.is_intel() {
            seed_default_intel_settings_if_missing(self.hw.is_16gb_ram_mode());
        }

        // Effective Frame Generation multiplier (3x/4x XeSS MFG available on Intel Arc)
        let fg_mult = self.effective_fg_multiplier();

        // Mode-specific upscaler & Frame Generation settings
        match self.cfg.mode {
            LaunchMode::Native => {
                cmd.env("LARP_UPSCALER_SCALE", "0.6666667")
                    .env("LARP_SHARPENING", "0.35")
                    .env("LARP_FRAME_GENERATION", "off")
                    .env("LARP_FRAME_GENERATOR", "")
                    .env("LARP_XESS_FG", "");
            }
            LaunchMode::FrameGen2x => {
                // XeSS Balanced (0.58) + 0.45 sharpening + XeSS FG: ~30-35 FPS base -> 60-70 FPS smooth
                cmd.env("LARP_UPSCALER_SCALE", "0.58")
                    .env("LARP_SHARPENING", "0.45")
                    .env("LARP_FRAME_GENERATION", fg_mult)
                    .env("LARP_FRAME_GENERATOR", fg_gen);
                if fg_gen == "xess" {
                    cmd.env("LARP_XESS_FG", fg_mult);
                }
            }
            LaunchMode::Native1080pFg2x => {
                // High Quality XeSS (0.667, 720p->1080p) + XeSS FG: sharper visuals on Arc B580
                cmd.env("LARP_UPSCALER_SCALE", "0.6666667")
                    .env("LARP_SHARPENING", "0.3")
                    .env("LARP_FRAME_GENERATION", fg_mult)
                    .env("LARP_FRAME_GENERATOR", fg_gen);
                if fg_gen == "xess" {
                    cmd.env("LARP_XESS_FG", fg_mult);
                }
            }
        }

        // Rolling automatic save backup before launch (keeps newest 5 backups; never blocks launch)
        let _ = auto_backup_saves_before_launch();

        save_config(&self.cfg);
        match cmd.spawn() {
            Ok(_child) => {
                // Close launcher immediately so its OpenGL/egui context uses 0 GPU/VRAM while playing
                self.close_after_launch = true;
            }
            Err(e) => {
                self.status_error = Some(format!("{} {}", s.launch_err_prefix, e));
            }
        }
    }

    fn poll_background(&mut self) {
        if let Some(rx) = &self.update_rx {
            if let Ok(state) = rx.try_recv() {
                self.update_state = state;
                self.update_rx = None;
            }
        }

        let mut ready_installer: Option<PathBuf> = None;
        let mut update_failed: Option<String> = None;
        if let Some(rx) = &self.self_update_rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    SelfUpdateMsg::Downloading {
                        downloaded_bytes,
                        total_bytes,
                    } => {
                        self.self_update_ui = SelfUpdateUiState::Downloading {
                            downloaded_bytes,
                            total_bytes,
                        };
                    }
                    SelfUpdateMsg::Verifying => {
                        self.self_update_ui = SelfUpdateUiState::Verifying;
                    }
                    SelfUpdateMsg::ReadyToInstall(path) => {
                        ready_installer = Some(path);
                    }
                    SelfUpdateMsg::Failed(err) => {
                        update_failed = Some(err);
                    }
                }
            }
        }
        if let Some(err) = update_failed {
            self.self_update_rx = None;
            self.self_update_ui = SelfUpdateUiState::Failed(err);
        } else if let Some(setup_exe) = ready_installer {
            self.self_update_rx = None;
            self.self_update_ui = SelfUpdateUiState::Installing;
            match updater::spawn_silent_self_update(&setup_exe, &self.exe_dir) {
                Ok(()) => {
                    self.close_after_launch = true;
                }
                Err(err) => {
                    self.self_update_ui = SelfUpdateUiState::Failed(err);
                }
            }
        }

        let mut finished: Option<Result<(), String>> = None;
        if let Some(rx) = &self.install_rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    RuntimeInstallMsg::Line(l) => {
                        self.install_log.push(l);
                        if self.install_log.len() > 6 {
                            let drop = self.install_log.len() - 6;
                            self.install_log.drain(0..drop);
                        }
                    }
                    RuntimeInstallMsg::Done(res) => {
                        finished = Some(res);
                    }
                }
            }
        }
        if let Some(res) = finished {
            self.install_rx = None;
            let auto_launch = self.install_and_launch;
            self.install_and_launch = false;
            match res {
                Ok(()) => {
                    self.status_error = None;
                    if auto_launch {
                        self.launch_game();
                    }
                }
                Err(err) => {
                    self.status_error = Some(err);
                }
            }
        }

        // Poll community mod catalog install worker
        let mut catalog_done: Option<(String, Result<String, String>)> = None;
        if let Some(rx) = &self.catalog_rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    CatalogOpMsg::Progress {
                        mod_id,
                        downloaded_bytes,
                        total_bytes,
                    } => {
                        self.catalog_busy = CatalogBusyState::Downloading {
                            mod_id,
                            downloaded_bytes,
                            total_bytes,
                        };
                    }
                    CatalogOpMsg::Extracting { mod_id } => {
                        self.catalog_busy = CatalogBusyState::Extracting { mod_id };
                    }
                    CatalogOpMsg::Done { mod_id, result } => {
                        catalog_done = Some((mod_id, result));
                    }
                }
            }
        }
        if let Some((_mod_id, res)) = catalog_done {
            self.catalog_rx = None;
            self.catalog_busy = CatalogBusyState::Idle;
            self.refresh_mods();
            let s = strings(self.lang);
            match res {
                Ok(label) => {
                    self.mods_status_ok = Some(format!("{} {label}", s.mods_catalog_ok));
                    self.mods_status_err = None;
                }
                Err(e) => {
                    self.mods_status_err = Some(e);
                    self.mods_status_ok = None;
                }
            }
        }

        // No background polling once the game has spawned; launcher closes cleanly
    }

    fn refresh_mods(&mut self) {
        self.installed_mods = mods::scan_installed_mods(&self.exe_dir);
        self.catalog_manifest =
            mods::load_catalog_manifest(&mods::primary_mods_dir(&self.exe_dir));
    }

    fn active_mods_count(&self) -> usize {
        self.installed_mods.iter().filter(|m| m.enabled).count()
    }

    fn start_catalog_install(&mut self, def: CatalogModDef) {
        if self.catalog_rx.is_some() {
            return;
        }
        self.mods_status_ok = None;
        self.mods_status_err = None;
        let mods_dir = mods::primary_mods_dir(&self.exe_dir);
        let (tx, rx) = mpsc::channel();
        self.catalog_rx = Some(rx);
        self.catalog_busy = CatalogBusyState::Downloading {
            mod_id: def.id.to_string(),
            downloaded_bytes: 0,
            total_bytes: None,
        };
        std::thread::spawn(move || {
            mods::install_catalog_mod_worker(def, mods_dir, tx);
        });
    }

    fn render_mods_tab(&mut self, ui: &mut egui::Ui, s: &i18n::Strings) {
        let mods_dir = mods::primary_mods_dir(&self.exe_dir);
        let catalog_busy = self.catalog_rx.is_some();

        // CARD A: Installed Mods (mods\)
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(s.mods_installed_section)
                        .size(14.0)
                        .strong()
                        .color(egui::Color32::from_rgb(100, 215, 255)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(s.mods_refresh_btn).clicked() {
                        self.refresh_mods();
                    }
                    if ui.button(s.mods_open_folder_btn).clicked() {
                        let _ = std::fs::create_dir_all(&mods_dir);
                        let _ = Command::new("explorer.exe").arg(&mods_dir).spawn();
                    }
                    let add_btn = egui::Button::new(
                        egui::RichText::new(s.mods_add_btn)
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(18, 125, 195));
                    if ui.add_enabled(!catalog_busy, add_btn).clicked() {
                        if let Some(files) = rfd::FileDialog::new()
                            .add_filter("Mods (.dll, .asi, .zip)", &["dll", "asi", "zip"])
                            .pick_files()
                        {
                            let mut added = Vec::new();
                            let mut errs = Vec::new();
                            for f in files {
                                match mods::import_mod_file(&f, &mods_dir) {
                                    Ok(names) => added.extend(names),
                                    Err(e) => errs.push(e),
                                }
                            }
                            self.refresh_mods();
                            if !added.is_empty() {
                                self.mods_status_ok =
                                    Some(format!("{} {}", s.mods_added_ok, added.join(", ")));
                            }
                            self.mods_status_err = if errs.is_empty() {
                                None
                            } else {
                                Some(errs.join(" | "))
                            };
                        }
                    }
                });
            });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(s.mods_close_game_hint)
                    .size(11.0)
                    .color(egui::Color32::from_rgb(150, 170, 192)),
            );

            if let Some(ok_msg) = &self.mods_status_ok {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(ok_msg)
                        .size(11.5)
                        .color(egui::Color32::from_rgb(95, 220, 140)),
                );
            }
            if let Some(err_msg) = &self.mods_status_err {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(err_msg)
                        .size(11.5)
                        .color(egui::Color32::from_rgb(255, 130, 130)),
                );
            }

            ui.add_space(6.0);
            if self.installed_mods.is_empty() {
                ui.label(
                    egui::RichText::new(s.mods_empty_hint)
                        .size(11.5)
                        .color(egui::Color32::from_rgb(160, 175, 195)),
                );
            } else {
                let snapshot = self.installed_mods.clone();
                let mut need_refresh = false;
                for m in &snapshot {
                    ui.horizontal(|ui| {
                        let mut enabled = m.enabled;
                        if ui.checkbox(&mut enabled, "").changed() {
                            match mods::toggle_mod_enabled(m, enabled) {
                                Ok(_) => {
                                    self.mods_status_err = None;
                                    need_refresh = true;
                                }
                                Err(e) => {
                                    self.mods_status_err = Some(e);
                                }
                            }
                        }

                        let name_col = if m.enabled {
                            egui::Color32::WHITE
                        } else {
                            egui::Color32::from_rgb(130, 145, 165)
                        };
                        ui.label(egui::RichText::new(&m.display_name).strong().color(name_col));

                        let badge = match (m.kind, m.via_vice_hook) {
                            (ModKind::Dll, _) => "DLL",
                            (ModKind::Asi, true) => "ASI • ViceHook",
                            (ModKind::Asi, false) => "ASI",
                        };
                        ui.label(
                            egui::RichText::new(format!("[{badge}]"))
                                .size(10.5)
                                .color(egui::Color32::from_rgb(95, 210, 240)),
                        );

                        if m.from_shared_larp_dir {
                            ui.label(
                                egui::RichText::new("(AppData\\larp\\mods)")
                                    .size(10.5)
                                    .color(egui::Color32::from_rgb(160, 175, 195)),
                            );
                        }

                        let size_kb = (m.size_bytes as f64) / 1024.0;
                        let size_txt = if size_kb >= 1024.0 {
                            format!("{:.1} MB", size_kb / 1024.0)
                        } else {
                            format!("{:.0} KB", size_kb)
                        };
                        ui.label(
                            egui::RichText::new(size_txt)
                                .size(10.5)
                                .color(egui::Color32::from_rgb(140, 155, 175)),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button(
                                    egui::RichText::new(s.mods_remove_btn)
                                        .color(egui::Color32::from_rgb(255, 150, 150)),
                                )
                                .clicked()
                            {
                                match mods::delete_mod_file(m) {
                                    Ok(()) => {
                                        self.mods_status_ok = Some(format!(
                                            "{} {}",
                                            s.mods_removed_ok, m.display_name
                                        ));
                                        self.mods_status_err = None;
                                        need_refresh = true;
                                    }
                                    Err(e) => {
                                        self.mods_status_err = Some(e);
                                    }
                                }
                            }
                        });
                    });
                }
                if need_refresh {
                    self.refresh_mods();
                }
            }
        });

        ui.add_space(10.0);

        // CARD B: Popular Community Mods (1-click GitHub installer)
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(s.mods_catalog_section)
                    .size(14.0)
                    .strong()
                    .color(egui::Color32::from_rgb(100, 215, 255)),
            );
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(s.mods_catalog_hint)
                    .size(11.0)
                    .color(egui::Color32::from_rgb(155, 170, 192)),
            );
            ui.add_space(8.0);

            for def in CATALOG_MODS {
                let installed_entry = self.catalog_manifest.installed.get(def.id).cloned();
                let desc = match self.lang {
                    Lang::En => def.desc_en,
                    Lang::Pl => def.desc_pl,
                    Lang::De => def.desc_de,
                    Lang::Ru => def.desc_ru,
                };

                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(19, 26, 39))
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        egui::Color32::from_rgb(38, 52, 74),
                    ))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(def.name)
                                            .size(13.0)
                                            .strong()
                                            .color(egui::Color32::WHITE),
                                    );
                                    if let Some(ent) = &installed_entry {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} ({})",
                                                s.mods_installed_badge, ent.version
                                            ))
                                            .size(11.0)
                                            .strong()
                                            .color(egui::Color32::from_rgb(90, 225, 150)),
                                        );
                                    }
                                });
                                ui.label(
                                    egui::RichText::new(desc)
                                        .size(11.2)
                                        .color(egui::Color32::from_rgb(165, 180, 200)),
                                );
                            });

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button(s.github_btn).clicked() {
                                        open_url(&format!("https://github.com/{}", def.repo));
                                    }
                                    if installed_entry.is_some() {
                                        if ui
                                            .add_enabled(
                                                !catalog_busy,
                                                egui::Button::new(
                                                    egui::RichText::new(s.mods_remove_btn)
                                                        .size(11.5)
                                                        .color(egui::Color32::from_rgb(
                                                            255, 155, 155,
                                                        )),
                                                ),
                                            )
                                            .clicked()
                                        {
                                            match mods::remove_catalog_mod(def.id, &mods_dir) {
                                                Ok(()) => {
                                                    self.mods_status_ok = Some(format!(
                                                        "{} {}",
                                                        s.mods_removed_ok, def.name
                                                    ));
                                                    self.mods_status_err = None;
                                                    self.refresh_mods();
                                                }
                                                Err(e) => {
                                                    self.mods_status_err = Some(e);
                                                }
                                            }
                                        }
                                    }
                                    let btn_lbl = if installed_entry.is_some() {
                                        s.mods_reinstall_btn
                                    } else {
                                        s.mods_install_btn
                                    };
                                    let inst_btn = egui::Button::new(
                                        egui::RichText::new(btn_lbl)
                                            .size(11.5)
                                            .strong()
                                            .color(egui::Color32::WHITE),
                                    )
                                    .fill(egui::Color32::from_rgb(20, 128, 205));
                                    if ui.add_enabled(!catalog_busy, inst_btn).clicked() {
                                        self.start_catalog_install(*def);
                                    }
                                },
                            );
                        });

                        match &self.catalog_busy {
                            CatalogBusyState::Downloading {
                                mod_id,
                                downloaded_bytes,
                                total_bytes,
                            } if mod_id == def.id => {
                                ui.add_space(4.0);
                                let dl_mb = *downloaded_bytes as f64 / (1024.0 * 1024.0);
                                let txt = if let Some(tot) = total_bytes {
                                    let tot_mb = *tot as f64 / (1024.0 * 1024.0);
                                    format!("{} ({dl_mb:.1} / {tot_mb:.1} MB)", s.mods_downloading)
                                } else {
                                    format!("{} ({dl_mb:.1} MB)", s.mods_downloading)
                                };
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(
                                        egui::RichText::new(txt)
                                            .size(11.0)
                                            .color(egui::Color32::from_rgb(110, 220, 255)),
                                    );
                                });
                                if let Some(tot) = total_bytes {
                                    if *tot > 0 {
                                        let frac =
                                            (*downloaded_bytes as f32 / *tot as f32).clamp(0.0, 1.0);
                                        ui.add(
                                            egui::ProgressBar::new(frac)
                                                .desired_height(5.0)
                                                .fill(egui::Color32::from_rgb(40, 195, 240)),
                                        );
                                    }
                                }
                            }
                            CatalogBusyState::Extracting { mod_id } if mod_id == def.id => {
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(
                                        egui::RichText::new(s.mods_extracting)
                                            .size(11.0)
                                            .color(egui::Color32::from_rgb(110, 220, 255)),
                                    );
                                });
                            }
                            _ => {}
                        }
                    });
                ui.add_space(5.0);
            }
        });
    }

    fn handle_save_import_dir(&mut self, src: &Path) {
        let s = strings(self.lang);
        self.save_status_ok = None;
        self.save_status_err = None;
        match import_save_dir_impl(src) {
            Ok(Some(backup_name)) => {
                self.save_status_ok = Some(format!("{} {}", s.saves_imported_backup, backup_name));
            }
            Ok(None) => {
                self.save_status_ok = Some(s.saves_imported_ok.to_string());
            }
            Err(SaveImportErr::InvalidLayout) => {
                self.save_status_err = Some(s.saves_invalid_err.to_string());
            }
            Err(SaveImportErr::Io(msg)) => {
                self.save_status_err = Some(format!("{} {}", s.saves_import_err, msg));
            }
        }
    }

    fn handle_save_import_zip(&mut self, zip_path: &Path) {
        let s = strings(self.lang);
        self.save_status_ok = None;
        self.save_status_err = None;

        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let temp_dir = std::env::temp_dir().join(format!("vb_save_import_{ts}"));
        let _ = std::fs::remove_dir_all(&temp_dir);
        if let Err(e) = std::fs::create_dir_all(&temp_dir) {
            self.save_status_err = Some(format!("{} {}", s.saves_import_err, e));
            return;
        }

        let ps_src = zip_path.to_string_lossy().replace('\'', "''");
        let ps_dst = temp_dir.to_string_lossy().replace('\'', "''");
        let ps_cmd = format!(
            "Expand-Archive -LiteralPath '{ps_src}' -DestinationPath '{ps_dst}' -Force"
        );
        let out = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &ps_cmd,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        let res = match out {
            Ok(o) if o.status.success() => import_save_dir_impl(&temp_dir),
            Ok(o) => {
                let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
                Err(SaveImportErr::Io(if err.is_empty() {
                    format!("Expand-Archive exited with {}", o.status)
                } else {
                    err
                }))
            }
            Err(e) => Err(SaveImportErr::Io(e.to_string())),
        };
        let _ = std::fs::remove_dir_all(&temp_dir);

        match res {
            Ok(Some(backup_name)) => {
                self.save_status_ok = Some(format!("{} {}", s.saves_imported_backup, backup_name));
            }
            Ok(None) => {
                self.save_status_ok = Some(s.saves_imported_ok.to_string());
            }
            Err(SaveImportErr::InvalidLayout) => {
                self.save_status_err = Some(s.saves_invalid_err.to_string());
            }
            Err(SaveImportErr::Io(msg)) => {
                self.save_status_err = Some(format!("{} {}", s.saves_import_err, msg));
            }
        }
    }
}

impl eframe::App for VodkaBattlemageApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background();
        if self.close_after_launch {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.update_rx.is_some()
            || self.install_rx.is_some()
            || self.self_update_rx.is_some()
            || self.catalog_rx.is_some()
            || self.footer_notice.is_some()
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        if let Some((_, until, _)) = &self.footer_notice {
            if std::time::Instant::now() >= *until {
                self.footer_notice = None;
            }
        }

        let s = strings(self.lang);

        // Top bar with icon, title, version, and PL/EN switcher
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(13, 18, 28))
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_tex {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(42.0, 42.0)));
                        ui.add_space(6.0);
                    }
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("VODKA BATTLEMAGE")
                                    .size(20.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(90, 210, 255)),
                            );
                            ui.label(
                                egui::RichText::new(format!("v{APP_VERSION}"))
                                    .size(13.0)
                                    .color(egui::Color32::from_rgb(145, 165, 190)),
                            );
                        });
                        ui.label(
                            egui::RichText::new(s.subtitle)
                                .size(12.0)
                                .color(egui::Color32::from_rgb(165, 180, 200)),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (l, label) in [
                            (Lang::Ru, "RU"),
                            (Lang::De, "DE"),
                            (Lang::Pl, "PL"),
                            (Lang::En, "EN"),
                        ] {
                            let sel = self.lang == l;
                            if ui.selectable_label(sel, label).clicked() {
                                self.lang = l;
                                self.cfg.lang = Some(l.code().to_string());
                                save_config(&self.cfg);
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                let active_mods = self.active_mods_count();
                let mods_tab_label = if active_mods > 0 {
                    format!("{} ({active_mods})", s.tab_mods)
                } else {
                    s.tab_mods.to_string()
                };
                ui.horizontal(|ui| {
                    let play_selected = self.active_tab == AppTab::Play;
                    let play_btn = egui::Button::new(
                        egui::RichText::new(s.tab_play)
                            .size(13.0)
                            .strong()
                            .color(if play_selected {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::from_rgb(165, 185, 205)
                            }),
                    )
                    .fill(if play_selected {
                        egui::Color32::from_rgb(20, 125, 205)
                    } else {
                        egui::Color32::from_rgb(24, 33, 49)
                    })
                    .corner_radius(egui::CornerRadius::same(6));
                    if ui.add_sized([110.0, 26.0], play_btn).clicked() {
                        self.active_tab = AppTab::Play;
                    }

                    let mods_selected = self.active_tab == AppTab::Mods;
                    let mods_btn = egui::Button::new(
                        egui::RichText::new(mods_tab_label)
                            .size(13.0)
                            .strong()
                            .color(if mods_selected {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::from_rgb(165, 185, 205)
                            }),
                    )
                    .fill(if mods_selected {
                        egui::Color32::from_rgb(20, 125, 205)
                    } else {
                        egui::Color32::from_rgb(24, 33, 49)
                    })
                    .corner_radius(egui::CornerRadius::same(6));
                    if ui.add_sized([125.0, 26.0], mods_btn).clicked() {
                        self.active_tab = AppTab::Mods;
                        self.refresh_mods();
                    }
                });
            });

        // Bottom legal & update status bar
        egui::TopBottomPanel::bottom("footer")
            .frame(
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(13, 18, 28))
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        if let Some((msg, _, is_err)) = &self.footer_notice {
                            let col = if *is_err {
                                egui::Color32::from_rgb(255, 130, 130)
                            } else {
                                egui::Color32::from_rgb(95, 220, 140)
                            };
                            ui.label(egui::RichText::new(msg).size(11.5).strong().color(col));
                        } else {
                            match &self.update_state {
                                UpdateState::Checking => {
                                    ui.label(
                                        egui::RichText::new(s.update_checking)
                                            .size(11.5)
                                            .color(egui::Color32::from_rgb(150, 165, 185)),
                                    );
                                }
                                UpdateState::UpToDate => {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} (v{APP_VERSION})",
                                            s.update_up_to_date
                                        ))
                                        .size(11.5)
                                        .color(egui::Color32::from_rgb(95, 205, 130)),
                                    );
                                }
                                UpdateState::Available { latest_version, .. } => {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} {latest_version}",
                                            s.update_banner_prefix
                                        ))
                                        .size(11.5)
                                        .strong()
                                        .color(egui::Color32::from_rgb(255, 90, 95)),
                                    );
                                }
                                UpdateState::Failed(_) => {
                                    ui.label(
                                        egui::RichText::new(s.update_failed)
                                            .size(11.5)
                                            .color(egui::Color32::from_rgb(210, 165, 90)),
                                    );
                                }
                            }
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(s.licenses_btn).clicked() {
                                self.show_licenses = true;
                            }
                            if ui
                                .small_button(
                                    egui::RichText::new(s.support_btn)
                                        .color(egui::Color32::from_rgb(255, 130, 165)),
                                )
                                .clicked()
                            {
                                self.show_support = true;
                            }
                            if ui.small_button(s.github_btn).clicked() {
                                open_url(&format!("https://github.com/{}", updater::GITHUB_REPO));
                            }
                            if ui.small_button(s.update_check_btn).clicked() {
                                self.start_update_check();
                            }
                        });
                    });
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        if ui.small_button(s.logs_btn).clicked() {
                            open_data_logs_folder();
                        }
                        if ui.small_button(s.copy_diag_btn).clicked() {
                            let report = self.build_diagnostics_markdown();
                            ctx.copy_text(report);
                            self.set_footer_notice(s.diag_copied.to_string(), false);
                        }
                        if ui.small_button(s.diag_zip_btn).clicked() {
                            match self.export_diagnostics_zip() {
                                Ok(_) => {
                                    self.set_footer_notice(s.diag_zip_ok.to_string(), false);
                                }
                                Err(e) => {
                                    self.set_footer_notice(
                                        format!("{} {e}", s.diag_zip_err),
                                        true,
                                    );
                                }
                            }
                        }
                        if ui.small_button(s.share_hw_btn).clicked() {
                            self.open_github_hardware_report();
                        }
                    });
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(s.legal_footer)
                            .size(10.5)
                            .color(egui::Color32::from_rgb(125, 140, 160)),
                    );
                });
            });

        // Main content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(18, 24, 36))
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // PROMINENT RED UPDATE BANNER ON MAIN PAGE
                    if let UpdateState::Available {
                        latest_version,
                        release_url,
                        notes_preview,
                        installer_url,
                        installer_name,
                        sha256sums_url,
                    } = self.update_state.clone()
                    {
                        let update_ui = self.self_update_ui.clone();
                        egui::Frame::NONE
                            .fill(egui::Color32::from_rgb(168, 24, 36))
                            .stroke(egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 95, 105)))
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} {latest_version}",
                                                s.update_banner_prefix
                                            ))
                                            .size(14.5)
                                            .strong()
                                            .color(egui::Color32::WHITE),
                                        );
                                        match &update_ui {
                                            SelfUpdateUiState::Idle => {
                                                if !notes_preview.is_empty() {
                                                    ui.label(
                                                        egui::RichText::new(&notes_preview)
                                                            .size(11.5)
                                                            .color(egui::Color32::from_rgb(255, 220, 220)),
                                                    );
                                                }
                                            }
                                            SelfUpdateUiState::Downloading {
                                                downloaded_bytes,
                                                total_bytes,
                                            } => {
                                                let dl_mb = *downloaded_bytes as f64 / (1024.0 * 1024.0);
                                                let txt = if let Some(total) = total_bytes {
                                                    let tot_mb = *total as f64 / (1024.0 * 1024.0);
                                                    format!("{} ({dl_mb:.1} / {tot_mb:.1} MB)", s.update_downloading)
                                                } else {
                                                    format!("{} ({dl_mb:.1} MB)", s.update_downloading)
                                                };
                                                ui.horizontal(|ui| {
                                                    ui.spinner();
                                                    ui.label(
                                                        egui::RichText::new(txt)
                                                            .size(12.0)
                                                            .strong()
                                                            .color(egui::Color32::WHITE),
                                                    );
                                                });
                                            }
                                            SelfUpdateUiState::Verifying => {
                                                ui.horizontal(|ui| {
                                                    ui.spinner();
                                                    ui.label(
                                                        egui::RichText::new(s.update_verifying)
                                                            .size(12.0)
                                                            .strong()
                                                            .color(egui::Color32::WHITE),
                                                    );
                                                });
                                            }
                                            SelfUpdateUiState::Installing => {
                                                ui.horizontal(|ui| {
                                                    ui.spinner();
                                                    ui.label(
                                                        egui::RichText::new(s.update_installing)
                                                            .size(12.0)
                                                            .strong()
                                                            .color(egui::Color32::WHITE),
                                                    );
                                                });
                                            }
                                            SelfUpdateUiState::Failed(err) => {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{} {err}",
                                                        s.update_install_err
                                                    ))
                                                    .size(11.5)
                                                    .color(egui::Color32::from_rgb(255, 235, 175)),
                                                );
                                            }
                                        }
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let busy = matches!(
                                                update_ui,
                                                SelfUpdateUiState::Downloading { .. }
                                                    | SelfUpdateUiState::Verifying
                                                    | SelfUpdateUiState::Installing
                                            );
                                            if matches!(update_ui, SelfUpdateUiState::Failed(_)) {
                                                if ui.small_button(s.update_open_browser_btn).clicked() {
                                                    open_url(&release_url);
                                                }
                                            }
                                            let btn = egui::Button::new(
                                                egui::RichText::new(s.update_download_btn)
                                                    .strong()
                                                    .color(egui::Color32::from_rgb(150, 18, 28)),
                                            )
                                            .fill(egui::Color32::WHITE);
                                            if ui.add_enabled(!busy, btn).clicked() {
                                                if let (Some(url), Some(name)) =
                                                    (installer_url.clone(), installer_name.clone())
                                                {
                                                    self.start_self_update(
                                                        url,
                                                        name,
                                                        sha256sums_url.clone(),
                                                    );
                                                } else {
                                                    open_url(&release_url);
                                                }
                                            }
                                        },
                                    );
                                });
                                if let SelfUpdateUiState::Downloading {
                                    downloaded_bytes,
                                    total_bytes: Some(total),
                                } = update_ui
                                {
                                    if total > 0 {
                                        ui.add_space(4.0);
                                        let frac = (downloaded_bytes as f32 / total as f32).clamp(0.0, 1.0);
                                        ui.add(
                                            egui::ProgressBar::new(frac)
                                                .desired_height(6.0)
                                                .fill(egui::Color32::WHITE),
                                        );
                                    }
                                }
                            });
                        ui.add_space(7.0);
                    }

                    if self.active_tab == AppTab::Mods {
                        self.render_mods_tab(ui, s);
                        return;
                    }

                    // CARD 1: Auto-detected hardware
                    card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            egui::RichText::new(s.hw_section)
                                .size(14.0)
                                .strong()
                                .color(egui::Color32::from_rgb(100, 215, 255)),
                        );
                        ui.add_space(6.0);

                        egui::Grid::new("hw_grid")
                            .num_columns(2)
                            .spacing([12.0, 4.0])
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(s.gpu_label)
                                        .color(egui::Color32::from_rgb(160, 175, 195)),
                                );
                                let mut gpu_meta = vec![format!(
                                    "{:.1} GB VRAM",
                                    self.hw.vram_mb as f64 / 1024.0
                                )];
                                if let Some(drv) = &self.hw.driver_version {
                                    gpu_meta.push(format!("{} {drv}", s.driver_label));
                                }
                                if let Some(rebar) = self.hw.rebar_supported {
                                    gpu_meta.push(
                                        if rebar { s.rebar_on } else { s.rebar_off }.to_string(),
                                    );
                                }
                                let gpu_text =
                                    format!("{} ({})", self.hw.gpu_name, gpu_meta.join(" • "));
                                let gpu_col = if self.hw.has_disabled_rebar_on_intel()
                                    || self.hw.has_old_intel_driver()
                                {
                                    egui::Color32::from_rgb(245, 195, 90)
                                } else if self.hw.is_battlemage() {
                                    egui::Color32::from_rgb(90, 230, 160)
                                } else {
                                    egui::Color32::WHITE
                                };
                                ui.label(egui::RichText::new(gpu_text).strong().color(gpu_col));
                                ui.end_row();

                                ui.label(
                                    egui::RichText::new(s.cpu_label)
                                        .color(egui::Color32::from_rgb(160, 175, 195)),
                                );
                                ui.label(format!(
                                    "{} ({} {})",
                                    self.hw.cpu_name, self.hw.cpu_threads, s.threads_word
                                ));
                                ui.end_row();

                                ui.label(
                                    egui::RichText::new(s.ram_label)
                                        .color(egui::Color32::from_rgb(160, 175, 195)),
                                );
                                let ram_text = if self.hw.is_16gb_ram_mode() {
                                    format!(
                                        "{:.1} GB  •  {} ({} MB)",
                                        self.hw.ram_mb as f64 / 1024.0,
                                        s.ram_auto_16gb_badge,
                                        self.hw.recommended_stream_budget_mb()
                                    )
                                } else {
                                    format!("{:.1} GB", self.hw.ram_mb as f64 / 1024.0)
                                };
                                let ram_col = if self.hw.has_low_ram() {
                                    egui::Color32::from_rgb(245, 195, 90)
                                } else if self.hw.is_16gb_ram_mode() {
                                    egui::Color32::from_rgb(90, 225, 200)
                                } else {
                                    egui::Color32::from_rgb(220, 230, 240)
                                };
                                ui.label(egui::RichText::new(ram_text).color(ram_col));
                                ui.end_row();

                                ui.label(
                                    egui::RichText::new(s.profile_label)
                                        .color(egui::Color32::from_rgb(160, 175, 195)),
                                );
                                let prof_desc = match self.hw.profile {
                                    GpuProfile::IntelArcB580 => s.profile_b580,
                                    GpuProfile::IntelArcB570 => s.profile_b570,
                                    GpuProfile::IntelArcOther => s.profile_intel_other,
                                    GpuProfile::AmdRadeon => s.profile_amd,
                                    GpuProfile::NvidiaRtx => s.profile_nvidia,
                                    GpuProfile::Unknown => s.profile_unknown,
                                };
                                ui.label(
                                    egui::RichText::new(prof_desc)
                                        .color(egui::Color32::from_rgb(120, 220, 255)),
                                );
                                ui.end_row();
                            });

                        let mut warnings: Vec<&'static str> = Vec::new();
                        if self.hw.has_disabled_rebar_on_intel() {
                            warnings.push(s.warn_rebar_off);
                        }
                        if self.hw.has_old_intel_driver() {
                            warnings.push(s.warn_old_driver);
                        }
                        if self.hw.has_low_ram() {
                            warnings.push(s.warn_low_ram);
                        }
                        if self.hw.is_16gb_ram_mode() {
                            ui.add_space(6.0);
                            egui::Frame::NONE
                                .fill(egui::Color32::from_rgb(16, 48, 56))
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    egui::Color32::from_rgb(45, 190, 195),
                                ))
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(s.info_16gb_antiswap)
                                            .size(11.5)
                                            .color(egui::Color32::from_rgb(155, 240, 235)),
                                    );
                                });
                        }
                        if !warnings.is_empty() {
                            ui.add_space(6.0);
                            egui::Frame::NONE
                                .fill(egui::Color32::from_rgb(56, 42, 16))
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    egui::Color32::from_rgb(230, 175, 65),
                                ))
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    for w in warnings {
                                        ui.label(
                                            egui::RichText::new(w)
                                                .size(11.5)
                                                .color(egui::Color32::from_rgb(255, 220, 130)),
                                        );
                                    }
                                });
                        }
                    });

                    ui.add_space(10.0);

                    // CARD 2: Game folder selection
                    card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            egui::RichText::new(s.game_section)
                                .size(14.0)
                                .strong()
                                .color(egui::Color32::from_rgb(100, 215, 255)),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(s.game_hint)
                                .size(11.5)
                                .color(egui::Color32::from_rgb(165, 180, 200)),
                        );
                        ui.add_space(6.0);

                        ui.horizontal(|ui| {
                            let resp = ui.add_sized(
                                [ui.available_width() - 135.0, 28.0],
                                egui::TextEdit::singleline(&mut self.cfg.game_dir)
                                    .hint_text("C:\\Games\\..."),
                            );
                            if resp.changed() {
                                save_config(&self.cfg);
                            }
                            if ui
                                .add_sized([125.0, 28.0], egui::Button::new(s.browse_btn))
                                .clicked()
                            {
                                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                    self.cfg.game_dir = folder.to_string_lossy().to_string();
                                    save_config(&self.cfg);
                                }
                            }
                        });

                        ui.add_space(4.0);
                        if let Some(exe) = self.resolved_game_exe() {
                            ui.label(
                                egui::RichText::new(format!("{} {}", s.game_found, exe.display()))
                                    .size(11.5)
                                    .color(egui::Color32::from_rgb(95, 215, 135)),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new(s.game_not_found)
                                    .size(11.5)
                                    .color(egui::Color32::from_rgb(240, 175, 85)),
                            );
                        }

                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(4.0);

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(s.saves_label)
                                    .size(12.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(175, 195, 220)),
                            );
                            if ui.button(s.saves_import_folder_btn).clicked() {
                                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                    self.handle_save_import_dir(&folder);
                                }
                            }
                            if ui.button(s.saves_import_zip_btn).clicked() {
                                if let Some(file) = rfd::FileDialog::new()
                                    .add_filter("ZIP Archive", &["zip"])
                                    .pick_file()
                                {
                                    self.handle_save_import_zip(&file);
                                }
                            }
                            if ui.button(s.saves_open_btn).clicked() {
                                open_saves_folder();
                            }
                        });
                        if let Some(ok_msg) = &self.save_status_ok {
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(ok_msg)
                                    .size(11.5)
                                    .color(egui::Color32::from_rgb(95, 215, 135)),
                            );
                        }
                        if let Some(err_msg) = &self.save_status_err {
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(err_msg)
                                    .size(11.5)
                                    .color(egui::Color32::from_rgb(255, 130, 130)),
                            );
                        }
                    });

                    ui.add_space(10.0);

                    // CARD 3: Launch mode & simple display selector
                    card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            egui::RichText::new(s.mode_section)
                                .size(14.0)
                                .strong()
                                .color(egui::Color32::from_rgb(100, 215, 255)),
                        );
                        ui.add_space(6.0);

                        let mut changed = false;
                        for (mode, title, desc) in [
                            (LaunchMode::FrameGen2x, s.mode_fg2x_title, s.mode_fg2x_desc),
                            (LaunchMode::Native, s.mode_native_title, s.mode_native_desc),
                            (
                                LaunchMode::Native1080pFg2x,
                                s.mode_1080p_fg_title,
                                s.mode_1080p_fg_desc,
                            ),
                        ] {
                            let selected = self.cfg.mode == mode;
                            let fill = if selected {
                                egui::Color32::from_rgb(26, 56, 86)
                            } else {
                                egui::Color32::from_rgb(22, 30, 44)
                            };
                            let stroke = if selected {
                                egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(75, 195, 255))
                            } else {
                                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(45, 58, 78))
                            };
                            let resp = egui::Frame::NONE
                                .fill(fill)
                                .stroke(stroke)
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        if ui.radio(selected, "").clicked() {
                                            self.cfg.mode = mode;
                                            changed = true;
                                        }
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(title)
                                                    .strong()
                                                    .color(egui::Color32::WHITE),
                                            );
                                            ui.label(
                                                egui::RichText::new(desc)
                                                    .size(11.5)
                                                    .color(egui::Color32::from_rgb(175, 190, 210)),
                                            );
                                        });
                                    });
                                })
                                .response;
                            if resp.interact(egui::Sense::click()).clicked() {
                                self.cfg.mode = mode;
                                changed = true;
                            }
                            ui.add_space(5.0);
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let resolutions = self.hw.available_resolutions();
                            ui.label(s.resolution_label);
                            egui::ComboBox::from_id_salt("res_combo")
                                .width(102.0)
                                .selected_text(&self.cfg.resolution)
                                .show_ui(ui, |ui| {
                                    for r in &resolutions {
                                        if ui
                                            .selectable_value(
                                                &mut self.cfg.resolution,
                                                r.clone(),
                                                r,
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });

                            ui.add_space(8.0);
                            ui.label(s.display_label);
                            egui::ComboBox::from_id_salt("disp_combo")
                                .width(88.0)
                                .selected_text(&self.cfg.display_mode)
                                .show_ui(ui, |ui| {
                                    for d in ["borderless", "fullscreen", "windowed"] {
                                        if ui
                                            .selectable_value(
                                                &mut self.cfg.display_mode,
                                                d.to_string(),
                                                d,
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });

                            if self.hw.supports_xess_mfg() {
                                ui.add_space(8.0);
                                let fg_enabled = self.cfg.mode != LaunchMode::Native;
                                ui.add_enabled_ui(fg_enabled, |ui| {
                                    ui.label(s.fg_mult_label);
                                    egui::ComboBox::from_id_salt("fg_mult_combo")
                                        .width(48.0)
                                        .selected_text(&self.cfg.fg_multiplier)
                                        .show_ui(ui, |ui| {
                                            for m in ["2x", "3x", "4x"] {
                                                if ui
                                                    .selectable_value(
                                                        &mut self.cfg.fg_multiplier,
                                                        m.to_string(),
                                                        m,
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                            }
                                        });
                                });
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button(s.reset_gfx_btn).clicked() {
                                    self.gfx_reset_ok = None;
                                    self.gfx_reset_err = None;
                                    match reset_recommended_intel_settings(
                                        self.hw.is_16gb_ram_mode(),
                                    ) {
                                        Ok(Some(bak)) => {
                                            self.gfx_reset_ok = Some(format!(
                                                "{} {bak}",
                                                s.reset_gfx_backup
                                            ));
                                        }
                                        Ok(None) => {
                                            self.gfx_reset_ok = Some(s.reset_gfx_ok.to_string());
                                        }
                                        Err(e) => {
                                            self.gfx_reset_err = Some(format!(
                                                "{} {e}",
                                                s.reset_gfx_err
                                            ));
                                        }
                                    }
                                }
                            });
                        });

                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(s.display_recommended_hint)
                                .size(11.5)
                                .color(egui::Color32::from_rgb(95, 215, 135)),
                        );
                        if let Some(ok_msg) = &self.gfx_reset_ok {
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(ok_msg)
                                    .size(11.5)
                                    .color(egui::Color32::from_rgb(120, 225, 255)),
                            );
                        }
                        if let Some(err_msg) = &self.gfx_reset_err {
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(err_msg)
                                    .size(11.5)
                                    .color(egui::Color32::from_rgb(255, 130, 130)),
                            );
                        }

                        if changed {
                            save_config(&self.cfg);
                        }
                    });

                    ui.add_space(10.0);

                    // Runtimes status & automatic installer + Big PLAY button
                    let missing = self.missing_runtime_components();
                    let installing = self.install_rx.is_some();
                    let running = self.close_after_launch;

                    if installing {
                        card_frame().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(
                                    egui::RichText::new(s.installing_runtimes)
                                        .strong()
                                        .color(egui::Color32::from_rgb(100, 215, 255)),
                                );
                            });
                            for line in &self.install_log {
                                ui.label(
                                    egui::RichText::new(line)
                                        .monospace()
                                        .size(11.0)
                                        .color(egui::Color32::from_rgb(180, 195, 215)),
                                );
                            }
                        });
                        ui.add_space(8.0);
                    } else if missing.is_empty() {
                        ui.label(
                            egui::RichText::new(s.runtimes_ready)
                                .size(12.0)
                                .color(egui::Color32::from_rgb(95, 215, 135)),
                        );
                        ui.add_space(6.0);
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {}",
                                    s.runtimes_missing,
                                    missing.join(", ")
                                ))
                                .size(12.0)
                                .color(egui::Color32::from_rgb(245, 190, 90)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(s.install_runtimes_btn).clicked() {
                                        self.start_runtime_install(false);
                                    }
                                },
                            );
                        });
                        ui.add_space(6.0);
                    }

                    if let Some(err) = &self.status_error {
                        egui::Frame::NONE
                            .fill(egui::Color32::from_rgb(80, 24, 30))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new(err)
                                        .size(12.0)
                                        .color(egui::Color32::from_rgb(255, 185, 185)),
                                );
                            });
                        ui.add_space(6.0);
                    }

                    let can_play = self.resolved_game_exe().is_some() && !installing && !running;
                    let btn_label = if running {
                        s.game_running
                    } else if missing.is_empty() {
                        s.play_btn
                    } else {
                        s.play_install_btn
                    };
                    let btn_fill = if can_play {
                        egui::Color32::from_rgb(18, 135, 225)
                    } else {
                        egui::Color32::from_rgb(55, 65, 82)
                    };
                    let play_btn = egui::Button::new(
                        egui::RichText::new(btn_label)
                            .size(16.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .fill(btn_fill)
                    .corner_radius(egui::CornerRadius::same(8));

                    if ui
                        .add_enabled_ui(can_play, |ui| {
                            ui.add_sized([ui.available_width(), 44.0], play_btn)
                        })
                        .inner
                        .clicked()
                    {
                        if missing.is_empty() {
                            self.launch_game();
                        } else {
                            self.start_runtime_install(true);
                        }
                    }
                });
            });

        // Licenses & legal disclaimer modal
        if self.show_licenses {
            let mut open = self.show_licenses;
            egui::Window::new(s.licenses_title)
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .fixed_size(egui::vec2(560.0, 420.0))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(340.0)
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(s.licenses_body)
                                    .size(12.5)
                                    .color(egui::Color32::from_rgb(220, 228, 238)),
                            );
                        });
                    ui.add_space(8.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(s.close_btn).clicked() {
                            self.show_licenses = false;
                        }
                    });
                });
            self.show_licenses = self.show_licenses && open;
        }

        // Optional voluntary Support modal (Tipply QR + Paysafecard/Card/BLIK)
        if self.show_support {
            let mut open = self.show_support;
            egui::Window::new(s.support_title)
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .fixed_size(egui::vec2(420.0, 445.0))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(s.support_subtitle)
                                .size(12.0)
                                .color(egui::Color32::from_rgb(205, 220, 238)),
                        );
                        ui.add_space(10.0);

                        if let Some(qr) = &self.support_qr_tex {
                            egui::Frame::NONE
                                .fill(egui::Color32::WHITE)
                                .corner_radius(egui::CornerRadius::same(10))
                                .inner_margin(egui::Margin::same(6))
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Image::new(qr)
                                            .fit_to_exact_size(egui::vec2(204.0, 204.0)),
                                    );
                                });
                        }

                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(s.support_methods)
                                .size(12.0)
                                .strong()
                                .color(egui::Color32::from_rgb(95, 225, 155)),
                        );
                        ui.add_space(10.0);

                        let open_btn = egui::Button::new(
                            egui::RichText::new(s.support_open_btn)
                                .size(13.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(18, 135, 225))
                        .corner_radius(egui::CornerRadius::same(6));
                        if ui.add_sized([340.0, 34.0], open_btn).clicked() {
                            open_url(SUPPORT_URL);
                        }

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add_space(95.0);
                            if ui.button(s.support_copy_btn).clicked() {
                                ctx.copy_text(SUPPORT_URL.to_string());
                                self.set_footer_notice(s.support_copied.to_string(), false);
                            }
                            if ui.button(s.close_btn).clicked() {
                                self.show_support = false;
                            }
                        });

                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(s.support_disclaimer)
                                .size(10.5)
                                .color(egui::Color32::from_rgb(145, 162, 185)),
                        );
                    });
                });
            self.show_support = self.show_support && open;
        }
    }
}

fn card_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(egui::Color32::from_rgb(24, 32, 47))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(42, 56, 78)))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 8))
}

fn configure_theme(ctx: &egui::Context) {
    // Load Windows Segoe UI for native crisp rendering and full Polish/Latin-Extended glyphs
    if let Ok(font_bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "segoe_ui".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(font_bytes)),
        );
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            fam.insert(0, "segoe_ui".to_owned());
        }
        ctx.set_fonts(fonts);
    }

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = egui::Color32::from_rgb(18, 24, 36);
    visuals.panel_fill = egui::Color32::from_rgb(18, 24, 36);
    visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(228, 236, 246);
    visuals.selection.bg_fill = egui::Color32::from_rgb(25, 115, 195);
    ctx.set_visuals(visuals);
}

fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    load_png_texture(ctx, "vb_logo", ICON_PNG)
}

fn load_png_texture(
    ctx: &egui::Context,
    name: &str,
    bytes: &[u8],
) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(name, color, egui::TextureOptions::LINEAR))
}

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(ICON_PNG).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn config_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("VodkaBattlemage").join("config.json")
}

fn load_config() -> LauncherConfig {
    let p = config_path();
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_config(cfg: &LauncherConfig) {
    let p = config_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(p, json);
    }
}

const RECOMMENDED_INTEL_SETTINGS_INI: &str = "\
[picture]
display_mode = borderless
frame_rate = 60
upscaler = xess
upscaler_mode = balanced
upscaler_sharpening = 0.45
ray_reconstruction = off
frame_generation = 2x
frame_generator = xess
reflex = off
texture_detail = 1 level down
first_person = off
motion_blur = off
neural_rendering = off

[untested]
directional_shadow_quality = low
global_illumination_quality = medium
lighting_quality = medium
local_shadow_quality = low
particle_quality = low
reflection_quality = medium
subsurface_scatter_quality = low
tessellation = low
texture_quality = high
volumetrics_quality = low
async_compute_enabled = on
alpha_transmission = low
bvh_quality = low
decal_quality = medium
decoration_texture_shift = 1
deepsurface_quality = low
fur_display_quality = low
hair_gpu_memory_budget = medium
hair_simulation_quality = low
small_cull_threshold = 2
texture_streaming_quality = high
pom_quality = low
rt_directional_shadows = low
rt_local_shadows = low
rt_lod_light_shadows = off
rt_dynamic_shadows = off
shadow_alpha_shadow_quality = low
shadow_grass_shadows = low
shadow_long_shadows = off
shadow_particle_shadows = off
ssro_sample_count = 1
tree_quality = low
imposter_quality = low
vehicle_texture_limit = high
vehicle_hd_count = 1
volumetrics_lighting_quality = low
water_reflection_res_x = 1024
water_reflection_res_y = 512
vrs_enabled = default
";

const RECOMMENDED_INTEL_SETTINGS_16GB_INI: &str = "\
[picture]
display_mode = borderless
frame_rate = 60
upscaler = xess
upscaler_mode = balanced
upscaler_sharpening = 0.45
ray_reconstruction = off
frame_generation = 2x
frame_generator = xess
reflex = off
texture_detail = 2 levels down
first_person = off
motion_blur = off
neural_rendering = off

[untested]
directional_shadow_quality = low
global_illumination_quality = medium
lighting_quality = medium
local_shadow_quality = low
particle_quality = low
reflection_quality = medium
subsurface_scatter_quality = low
tessellation = low
texture_quality = medium
volumetrics_quality = low
async_compute_enabled = on
alpha_transmission = low
bvh_quality = low
decal_quality = medium
decoration_texture_shift = 1
deepsurface_quality = low
fur_display_quality = low
hair_gpu_memory_budget = low
hair_simulation_quality = low
small_cull_threshold = 2
texture_streaming_quality = medium
pom_quality = low
rt_directional_shadows = low
rt_local_shadows = low
rt_lod_light_shadows = off
rt_dynamic_shadows = off
shadow_alpha_shadow_quality = low
shadow_grass_shadows = low
shadow_long_shadows = off
shadow_particle_shadows = off
ssro_sample_count = 1
tree_quality = low
imposter_quality = low
vehicle_texture_limit = medium
vehicle_hd_count = 1
volumetrics_lighting_quality = low
water_reflection_res_x = 512
water_reflection_res_y = 256
vrs_enabled = default
";

fn recommended_intel_settings_ini(low_ram_mode: bool) -> &'static str {
    if low_ram_mode {
        RECOMMENDED_INTEL_SETTINGS_16GB_INI
    } else {
        RECOMMENDED_INTEL_SETTINGS_INI
    }
}

fn title_data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|local| PathBuf::from(local).join("larp").join("data").join("7952987A"))
}

/// Seeds a tuned Intel Arc B580 / B570 `settings.ini` on fresh installations
/// so first-time users get smooth performance and clean water/glass reflections
/// out of the box. Never overwrites an existing user `settings.ini`.
fn seed_default_intel_settings_if_missing(low_ram_mode: bool) {
    let Some(dir) = title_data_dir() else {
        return;
    };
    let path = dir.join("settings.ini");
    if path.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(path, recommended_intel_settings_ini(low_ram_mode));
}

/// Restores the verified stable Intel Arc `settings.ini`, automatically backing
/// up any existing file to `settings.ini.bak_<unix_ts>` first.
fn reset_recommended_intel_settings(low_ram_mode: bool) -> Result<Option<String>, String> {
    let dir = title_data_dir().ok_or_else(|| "LOCALAPPDATA is not set".to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("settings.ini");
    let mut backup_name = None;
    if path.is_file() {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let name = format!("settings.ini.bak_{ts}");
        std::fs::copy(&path, dir.join(&name)).map_err(|e| e.to_string())?;
        backup_name = Some(name);
    }
    std::fs::write(&path, recommended_intel_settings_ini(low_ram_mode))
        .map_err(|e| e.to_string())?;
    Ok(backup_name)
}

fn open_data_logs_folder() {
    if let Some(dir) = title_data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = Command::new("explorer.exe").arg(dir).spawn();
    }
}

fn sanitize_user_paths(text: &str) -> String {
    let mut out = text.to_string();
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let p = profile.to_string_lossy();
        if !p.is_empty() {
            out = out.replace(p.as_ref(), "%USERPROFILE%");
        }
    }
    out
}

impl VodkaBattlemageApp {
    fn set_footer_notice(&mut self, msg: String, is_error: bool) {
        self.footer_notice = Some((
            msg,
            std::time::Instant::now() + std::time::Duration::from_secs(5),
            is_error,
        ));
    }

    fn effective_fg_multiplier(&self) -> &'static str {
        if self.hw.supports_xess_mfg() {
            match self.cfg.fg_multiplier.as_str() {
                "3x" => "3x",
                "4x" => "4x",
                _ => "2x",
            }
        } else {
            "2x"
        }
    }

    fn build_diagnostics_markdown(&self) -> String {
        let driver = self
            .hw
            .driver_version
            .as_deref()
            .unwrap_or("unknown");
        let rebar = match self.hw.rebar_supported {
            Some(true) => "ON",
            Some(false) => "OFF",
            None => "unknown",
        };
        let native_res = self
            .hw
            .native_resolution
            .map(|(w, h)| format!("{w}x{h}"))
            .unwrap_or_else(|| "unknown".to_string());
        let missing = self.missing_runtime_components();
        let runtimes = if missing.is_empty() {
            "READY".to_string()
        } else {
            format!("MISSING ({})", missing.join(", "))
        };
        let fg_mult = if self.cfg.mode == LaunchMode::Native {
            "off"
        } else {
            self.effective_fg_multiplier()
        };

        let mut report = format!(
            "### Vodka Battlemage Diagnostics\n\
            - **Launcher:** v{APP_VERSION}\n\
            - **GPU:** {} ({:.1} GB VRAM, VID `{:#06x}`, DID `{:#06x}`)\n\
            - **GPU Driver:** `{driver}` | **Resizable BAR:** `{rebar}`\n\
            - **Profile:** `{:?}` (Stream budget: {} MB, Upscaler: `{}`, FG: `{}` `{fg_mult}`)\n\
            - **CPU:** {} ({} threads)\n\
            - **RAM:** {:.1} GB (`{}`) | **Native Monitor:** `{native_res}`\n\
            - **Preset:** `{:?}` | **Resolution:** `{}` | **Display:** `{}`\n\
            - **Runtimes:** {runtimes}\n",
            self.hw.gpu_name,
            self.hw.vram_mb as f64 / 1024.0,
            self.hw.vendor_id,
            self.hw.device_id,
            self.hw.profile,
            self.hw.recommended_stream_budget_mb(),
            self.hw.recommended_upscaler(),
            self.hw.recommended_frame_generator(),
            self.hw.cpu_name,
            self.hw.cpu_threads,
            self.hw.ram_mb as f64 / 1024.0,
            self.hw.ram_tier_label(),
            self.cfg.mode,
            self.cfg.resolution,
            self.cfg.display_mode,
        );

        if let Some(dir) = title_data_dir() {
            let crash_log = dir.join("crashes.log");
            if let Ok(raw) = std::fs::read_to_string(&crash_log) {
                let tail: Vec<&str> = raw
                    .lines()
                    .rev()
                    .filter(|l| !l.trim().is_empty())
                    .take(8)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                if !tail.is_empty() {
                    report.push_str("\n**Last `crashes.log` lines:**\n```text\n");
                    report.push_str(&sanitize_user_paths(&tail.join("\n")));
                    report.push_str("\n```\n");
                }
            }
        }
        report
    }

    fn export_diagnostics_zip(&self) -> Result<PathBuf, String> {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let stage_dir = std::env::temp_dir().join(format!("vb_diag_{ts}"));
        let _ = std::fs::remove_dir_all(&stage_dir);
        std::fs::create_dir_all(&stage_dir).map_err(|e| e.to_string())?;

        std::fs::write(
            stage_dir.join("system-info.md"),
            self.build_diagnostics_markdown(),
        )
        .map_err(|e| e.to_string())?;

        if let Some(dir) = title_data_dir() {
            let settings = dir.join("settings.ini");
            if settings.is_file() {
                let _ = std::fs::copy(&settings, stage_dir.join("settings.ini"));
            }
            let crashes = dir.join("crashes.log");
            if let Ok(raw) = std::fs::read_to_string(&crashes) {
                let tail: Vec<&str> = raw
                    .lines()
                    .rev()
                    .filter(|l| !l.trim().is_empty())
                    .take(300)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                let sanitized = sanitize_user_paths(&tail.join("\r\n"));
                let _ = std::fs::write(stage_dir.join("crashes-tail.log"), sanitized);
            }
        }

        let out_dir = std::env::var_os("USERPROFILE")
            .map(|p| PathBuf::from(p).join("Desktop"))
            .filter(|p| p.is_dir())
            .or_else(title_data_dir)
            .unwrap_or_else(std::env::temp_dir);
        let zip_path = out_dir.join(format!("VodkaBattlemage-Diagnostics-{ts}.zip"));
        let ps_src = stage_dir
            .join("*")
            .to_string_lossy()
            .replace('\'', "''");
        let ps_dst = zip_path.to_string_lossy().replace('\'', "''");
        let ps_cmd = format!(
            "Compress-Archive -Path '{ps_src}' -DestinationPath '{ps_dst}' -Force"
        );
        let out = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &ps_cmd,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        let _ = std::fs::remove_dir_all(&stage_dir);

        match out {
            Ok(o) if o.status.success() && zip_path.is_file() => {
                let _ = Command::new("explorer.exe")
                    .arg(format!("/select,{}", zip_path.display()))
                    .spawn();
                Ok(zip_path)
            }
            Ok(o) => {
                let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
                Err(if err.is_empty() {
                    format!("Compress-Archive exited with {}", o.status)
                } else {
                    err
                })
            }
            Err(e) => Err(e.to_string()),
        }
    }

    fn open_github_hardware_report(&self) {
        let driver = self
            .hw
            .driver_version
            .as_deref()
            .unwrap_or("unknown");
        let rebar = match self.hw.rebar_supported {
            Some(true) => "ON",
            Some(false) => "OFF",
            None => "unknown",
        };
        let fg_mult = if self.cfg.mode == LaunchMode::Native {
            "off"
        } else {
            self.effective_fg_multiplier()
        };
        let title = format!("[Hardware Report] {} — v{APP_VERSION}", self.hw.gpu_name);
        let body = format!(
            "### PC / FPS Report — Vodka Battlemage v{APP_VERSION}\n\
            - **GPU:** {} ({:.1} GB VRAM)\n\
            - **Driver:** `{driver}` | **ReBAR:** `{rebar}`\n\
            - **CPU:** {} ({} threads)\n\
            - **RAM:** {:.1} GB (`{}`)\n\
            - **Preset:** `{:?}` | **Resolution:** `{}` | **Display:** `{}` | **FG:** `{fg_mult}`\n\n\
            ### Performance & Stability (please fill in)\n\
            - **Average Native FPS:** \n\
            - **FPS with Frame Generation:** \n\
            - **Stability / Glitches / Notes:** \n",
            self.hw.gpu_name,
            self.hw.vram_mb as f64 / 1024.0,
            self.hw.cpu_name,
            self.hw.cpu_threads,
            self.hw.ram_mb as f64 / 1024.0,
            self.hw.ram_tier_label(),
            self.cfg.mode,
            self.cfg.resolution,
            self.cfg.display_mode,
        );
        let url = format!(
            "https://github.com/{}/issues/new?title={}&body={}",
            updater::GITHUB_REPO,
            url_encode_query(&title),
            url_encode_query(&body),
        );
        open_url(&url);
    }
}

fn url_encode_query(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => {
                use std::fmt::Write;
                let _ = write!(&mut out, "%{b:02X}");
            }
        }
    }
    out
}

const MAX_AUTO_SAVE_BACKUPS: usize = 5;

fn auto_backup_saves_before_launch() -> std::io::Result<Option<PathBuf>> {
    let Some(saves_root) = saves_root_dir() else {
        return Ok(None);
    };
    let Some(data_dir) = title_data_dir() else {
        return Ok(None);
    };
    let backups_dir = data_dir.join("saves_autobackup");
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let stamp = format!("auto_{ts:012}");
    auto_backup_saves_with_stamp(&saves_root, &backups_dir, &stamp, MAX_AUTO_SAVE_BACKUPS)
}

fn auto_backup_saves_with_stamp(
    saves_root: &Path,
    backups_dir: &Path,
    stamp: &str,
    max_keep: usize,
) -> std::io::Result<Option<PathBuf>> {
    let has_files = saves_root.is_dir()
        && std::fs::read_dir(saves_root)
            .map(|mut rd| rd.next().is_some())
            .unwrap_or(false);
    if !has_files {
        return Ok(None);
    }

    std::fs::create_dir_all(backups_dir)?;
    let dst = backups_dir.join(stamp);
    if !dst.exists() {
        copy_dir_recursive(saves_root, &dst)?;
    }

    let mut entries: Vec<(String, PathBuf)> = std::fs::read_dir(backups_dir)?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.is_dir() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("auto_") {
                    return Some((name, p));
                }
            }
            None
        })
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    if entries.len() > max_keep {
        let remove_count = entries.len() - max_keep;
        for (_, old_path) in entries.into_iter().take(remove_count) {
            let _ = std::fs::remove_dir_all(old_path);
        }
    }
    Ok(Some(dst))
}

fn open_url(url: &str) {
    let _ = Command::new("cmd.exe")
        .args(["/C", "start", "", url])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

const DEFAULT_XUID_DIR: &str = "0009000000000001";
const DEFAULT_SCID_DIR: &str = "00000000-0000-0000-0000-00007952987a";

fn saves_root_dir() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(
        PathBuf::from(local)
            .join("larp")
            .join("data")
            .join("7952987A")
            .join("saves"),
    )
}

fn open_saves_folder() {
    if let Some(dir) = saves_root_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = Command::new("explorer.exe").arg(&dir).spawn();
    }
}

enum SaveImportErr {
    InvalidLayout,
    Io(String),
}

enum SavePayload {
    /// Directory containing XUID folder(s) like `0009000000000001`
    SavesRoot(PathBuf),
    /// Directory containing SCID folder(s) like `00000000-0000-0000-0000-00007952987a`
    XuidRoot(PathBuf),
    /// Directory containing save containers like `SARC0015~...`, `Player~...`
    ScidRoot(PathBuf),
    /// A single save container folder itself (e.g. `SARC0015~...`)
    SingleContainer(PathBuf),
}

fn contains_manifest_recursive(dir: &Path, depth: u32) -> bool {
    if depth > 6 {
        return false;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_file() {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|n| n.eq_ignore_ascii_case("manifest"))
            {
                return true;
            }
        } else if path.is_dir() && contains_manifest_recursive(&path, depth + 1) {
            return true;
        }
    }
    false
}

fn is_hex_16(name: &str) -> bool {
    name.len() == 16 && name.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_uuid_like(name: &str) -> bool {
    name.len() == 36
        && name.chars().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}

fn is_container_dir(dir: &Path) -> bool {
    if dir.join("manifest").is_file() {
        return true;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() && p.join("manifest").is_file() {
            return true;
        }
    }
    false
}

fn detect_save_payload(dir: &Path, depth: u32) -> Option<SavePayload> {
    if depth > 5 || !dir.is_dir() {
        return None;
    }
    let entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    let subdirs: Vec<&PathBuf> = entries.iter().filter(|p| p.is_dir()).collect();

    if subdirs
        .iter()
        .any(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(is_hex_16))
    {
        return Some(SavePayload::SavesRoot(dir.to_path_buf()));
    }
    if subdirs
        .iter()
        .any(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(is_uuid_like))
    {
        return Some(SavePayload::XuidRoot(dir.to_path_buf()));
    }
    if subdirs.iter().any(|p| is_container_dir(p)) {
        return Some(SavePayload::ScidRoot(dir.to_path_buf()));
    }
    if is_container_dir(dir) {
        return Some(SavePayload::SingleContainer(dir.to_path_buf()));
    }

    // Unwrap wrapper directories (e.g. zip extracted into a single folder or `data/7952987A/saves`)
    for sub in subdirs {
        if let Some(found) = detect_save_payload(sub, depth + 1) {
            return Some(found);
        }
    }
    None
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            std::fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

fn import_save_dir_impl(src: &Path) -> Result<Option<String>, SaveImportErr> {
    if !contains_manifest_recursive(src, 0) {
        return Err(SaveImportErr::InvalidLayout);
    }
    let Some(payload) = detect_save_payload(src, 0) else {
        return Err(SaveImportErr::InvalidLayout);
    };
    let Some(saves_root) = saves_root_dir() else {
        return Err(SaveImportErr::Io("LOCALAPPDATA not set".to_string()));
    };

    // Automatic backup of any existing non-empty saves directory
    let mut backup_name = None;
    let has_existing = saves_root.is_dir()
        && std::fs::read_dir(&saves_root)
            .map(|mut rd| rd.next().is_some())
            .unwrap_or(false);
    if has_existing {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let name = format!("saves.bak_{ts}");
        let backup_path = saves_root.with_file_name(&name);
        copy_dir_recursive(&saves_root, &backup_path)
            .map_err(|e| SaveImportErr::Io(e.to_string()))?;
        backup_name = Some(name);
    }

    match payload {
        SavePayload::SavesRoot(p) => {
            copy_dir_recursive(&p, &saves_root).map_err(|e| SaveImportErr::Io(e.to_string()))?;
        }
        SavePayload::XuidRoot(p) => {
            let dst = saves_root.join(DEFAULT_XUID_DIR);
            copy_dir_recursive(&p, &dst).map_err(|e| SaveImportErr::Io(e.to_string()))?;
        }
        SavePayload::ScidRoot(p) => {
            let dst = saves_root.join(DEFAULT_XUID_DIR).join(DEFAULT_SCID_DIR);
            copy_dir_recursive(&p, &dst).map_err(|e| SaveImportErr::Io(e.to_string()))?;
        }
        SavePayload::SingleContainer(p) => {
            let folder_name = p
                .file_name()
                .ok_or(SaveImportErr::InvalidLayout)?;
            let dst = saves_root
                .join(DEFAULT_XUID_DIR)
                .join(DEFAULT_SCID_DIR)
                .join(folder_name);
            copy_dir_recursive(&p, &dst).map_err(|e| SaveImportErr::Io(e.to_string()))?;
        }
    }

    Ok(backup_name)
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--print-hw") {
        let hw = HardwareInfo::detect();
        println!(
            "GPU={} VID={:#06x} DID={:#06x} VRAM={}MB DRIVER={} REBAR={:?} NATIVE_RES={:?} PROFILE={:?} CPU={} THREADS={} RAM={}MB BUDGET={} UPSCALER={} FG={}",
            hw.gpu_name,
            hw.vendor_id,
            hw.device_id,
            hw.vram_mb,
            hw.driver_version.as_deref().unwrap_or("unknown"),
            hw.rebar_supported,
            hw.native_resolution,
            hw.profile,
            hw.cpu_name,
            hw.cpu_threads,
            hw.ram_mb,
            hw.recommended_stream_budget_mb(),
            hw.recommended_upscaler(),
            hw.recommended_frame_generator()
        );
        return Ok(());
    }
    let simulate_update = args.iter().any(|a| a == "--simulate-update");

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(format!("Vodka Battlemage v{APP_VERSION}"))
        .with_inner_size([700.0, 845.0])
        .with_min_inner_size([640.0, 680.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Vodka Battlemage",
        options,
        Box::new(move |cc| Ok(Box::new(VodkaBattlemageApp::new(cc, simulate_update)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_encode_query_escapes_special_chars() {
        assert_eq!(url_encode_query("Arc B580 + FG"), "Arc%20B580%20%2B%20FG");
        assert_eq!(url_encode_query("a=1&b=2\nc"), "a%3D1%26b%3D2%0Ac");
    }

    #[test]
    fn auto_backup_prunes_to_max_keep() {
        let base = std::env::temp_dir().join(format!(
            "vb_test_autobak_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let saves = base.join("saves");
        let backups = base.join("saves_autobackup");
        std::fs::create_dir_all(&saves).unwrap();
        std::fs::write(saves.join("manifest"), b"ok").unwrap();

        for i in 1..=7u32 {
            let stamp = format!("auto_{i:012}");
            let res = auto_backup_saves_with_stamp(&saves, &backups, &stamp, 5).unwrap();
            assert!(res.is_some());
        }

        let mut names: Vec<String> = std::fs::read_dir(&backups)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        assert_eq!(
            names,
            vec![
                "auto_000000000003",
                "auto_000000000004",
                "auto_000000000005",
                "auto_000000000006",
                "auto_000000000007",
            ]
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
