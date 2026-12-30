#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hw;
mod i18n;
mod updater;

use eframe::egui;
use hw::{GpuProfile, HardwareInfo};
use i18n::{Lang, strings};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use updater::{APP_VERSION, RELEASES_PAGE_URL, UpdateState};

const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum LaunchMode {
    FrameGen2x,
    Native,
    Native1080pFg2x,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LauncherConfig {
    game_dir: String,
    mode: LaunchMode,
    resolution: String,
    display_mode: String,
    lang: Option<String>,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            game_dir: String::new(),
            mode: LaunchMode::FrameGen2x,
            resolution: "1920x1080".to_string(),
            display_mode: "borderless".to_string(),
            lang: None,
        }
    }
}

enum RuntimeInstallMsg {
    Line(String),
    Done(Result<(), String>),
}

struct VodkaBattlemageApp {
    hw: HardwareInfo,
    cfg: LauncherConfig,
    lang: Lang,
    exe_dir: PathBuf,
    update_state: UpdateState,
    update_rx: Option<Receiver<UpdateState>>,
    install_rx: Option<Receiver<RuntimeInstallMsg>>,
    install_log: Vec<String>,
    install_and_launch: bool,
    close_after_launch: bool,
    status_error: Option<String>,
    show_licenses: bool,
    logo_tex: Option<egui::TextureHandle>,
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
        let cfg = load_config();
        let lang = match cfg.lang.as_deref() {
            Some("pl") => Lang::Pl,
            Some("en") => Lang::En,
            _ => Lang::detect_system(),
        };

        let logo_tex = load_logo_texture(&cc.egui_ctx);

        let mut app = Self {
            hw,
            cfg,
            lang,
            exe_dir,
            update_state: UpdateState::Checking,
            update_rx: None,
            install_rx: None,
            install_log: Vec::new(),
            install_and_launch: false,
            close_after_launch: false,
            status_error: None,
            show_licenses: false,
            logo_tex,
            simulate_update,
        };
        app.start_update_check();
        app
    }

    fn start_update_check(&mut self) {
        if self.simulate_update {
            self.update_state = UpdateState::Available {
                latest_version: "v1.0.1".to_string(),
                release_url: RELEASES_PAGE_URL.to_string(),
                notes_preview: "Simulated update preview".to_string(),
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

        let console_profile = match self.cfg.mode {
            LaunchMode::Native1080pFg2x => "series-x",
            LaunchMode::FrameGen2x | LaunchMode::Native => "series-s",
        };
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
            .env("LARP_SKIP_BINK", "1")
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

        // Verified Intel Arc Battlemage B580 / B570 stability settings
        if self.hw.is_intel() {
            cmd.env("LARP_D3D12_DRED", "")
                .env("LARP_LIST_CUT", "256")
                .env("LARP_LIST_CUT_MESH", "16")
                .env("LARP_ALLOCATOR_PER_LIST", "1")
                .env("LARP_SEND_AS_PREPARED", "0")
                .env("LARP_ASYNC_COMPUTE", "0")
                .env("LARP_DEFER_LISTS", "1")
                .env("LARP_KEEP_DRAWN_PIPELINES", "1")
                .env("LARP_LAZY_PIPELINES", "1")
                .env("LARP_LAZY_DRAWN_REPLAY", "1")
                .env("LARP_PRELOAD_NO_DEPTH", "auto")
                .env("LARP_CUT_PSO_PRELOAD", "1")
                .env("LARP_WARM_SIBLINGS", "1");
        }

        // Seed a tuned Intel Arc settings.ini on fresh installs (never overwrites existing user settings)
        if self.hw.is_intel() {
            seed_default_intel_settings_if_missing();
        }

        // Mode-specific upscaler & Frame Generation settings
        match self.cfg.mode {
            LaunchMode::Native => {
                cmd.env("LARP_UPSCALER_SCALE", "0.6666667")
                    .env("LARP_FRAME_GENERATION", "off")
                    .env("LARP_FRAME_GENERATOR", "")
                    .env("LARP_XESS_FG", "");
            }
            LaunchMode::FrameGen2x => {
                cmd.env("LARP_UPSCALER_SCALE", "0.6666667")
                    .env("LARP_FRAME_GENERATION", "2x")
                    .env("LARP_FRAME_GENERATOR", fg_gen);
                if fg_gen == "xess" {
                    cmd.env("LARP_XESS_FG", "2x");
                }
            }
            LaunchMode::Native1080pFg2x => {
                cmd.env("LARP_UPSCALER_SCALE", "1.0")
                    .env("LARP_SHARPENING", "0.2")
                    .env("LARP_FRAME_GENERATION", "2x")
                    .env("LARP_FRAME_GENERATOR", fg_gen);
                if fg_gen == "xess" {
                    cmd.env("LARP_XESS_FG", "2x");
                }
            }
        }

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

        // No background polling once the game has spawned; launcher closes cleanly
    }
}

impl eframe::App for VodkaBattlemageApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background();
        if self.close_after_launch {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.update_rx.is_some() || self.install_rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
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
                        let en_sel = self.lang == Lang::En;
                        if ui.selectable_label(en_sel, "EN").clicked() {
                            self.lang = Lang::En;
                            self.cfg.lang = Some("en".to_string());
                            save_config(&self.cfg);
                        }
                        let pl_sel = self.lang == Lang::Pl;
                        if ui.selectable_label(pl_sel, "PL").clicked() {
                            self.lang = Lang::Pl;
                            self.cfg.lang = Some("pl".to_string());
                            save_config(&self.cfg);
                        }
                    });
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

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(s.licenses_btn).clicked() {
                                self.show_licenses = true;
                            }
                            if ui.small_button(s.github_btn).clicked() {
                                open_url(&format!("https://github.com/{}", updater::GITHUB_REPO));
                            }
                            if ui.small_button(s.update_check_btn).clicked() {
                                self.start_update_check();
                            }
                        });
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
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // PROMINENT RED UPDATE BANNER ON MAIN PAGE
                    if let UpdateState::Available {
                        latest_version,
                        release_url,
                        notes_preview,
                    } = self.update_state.clone()
                    {
                        egui::Frame::NONE
                            .fill(egui::Color32::from_rgb(168, 24, 36))
                            .stroke(egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 95, 105)))
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} {latest_version}",
                                                s.update_banner_prefix
                                            ))
                                            .size(15.0)
                                            .strong()
                                            .color(egui::Color32::WHITE),
                                        );
                                        if !notes_preview.is_empty() {
                                            ui.label(
                                                egui::RichText::new(notes_preview)
                                                    .size(11.5)
                                                    .color(egui::Color32::from_rgb(255, 220, 220)),
                                            );
                                        }
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let btn = egui::Button::new(
                                                egui::RichText::new(s.update_download_btn)
                                                    .strong()
                                                    .color(egui::Color32::from_rgb(150, 18, 28)),
                                            )
                                            .fill(egui::Color32::WHITE);
                                            if ui.add(btn).clicked() {
                                                open_url(&release_url);
                                            }
                                        },
                                    );
                                });
                            });
                        ui.add_space(10.0);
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
                                let gpu_text = format!(
                                    "{} ({:.1} GB VRAM)",
                                    self.hw.gpu_name,
                                    self.hw.vram_mb as f64 / 1024.0
                                );
                                let gpu_col = if self.hw.is_battlemage() {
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
                                let threads_word = if self.lang == Lang::Pl { "wątków" } else { "threads" };
                                ui.label(format!(
                                    "{} ({} {threads_word})",
                                    self.hw.cpu_name, self.hw.cpu_threads
                                ));
                                ui.end_row();

                                ui.label(
                                    egui::RichText::new(s.ram_label)
                                        .color(egui::Color32::from_rgb(160, 175, 195)),
                                );
                                ui.label(format!("{:.1} GB", self.hw.ram_mb as f64 / 1024.0));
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
                            ui.label(s.resolution_label);
                            egui::ComboBox::from_id_salt("res_combo")
                                .selected_text(&self.cfg.resolution)
                                .show_ui(ui, |ui| {
                                    for r in ["1920x1080", "2560x1440", "1280x720"] {
                                        if ui
                                            .selectable_value(
                                                &mut self.cfg.resolution,
                                                r.to_string(),
                                                r,
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });

                            ui.add_space(16.0);
                            ui.label(s.display_label);
                            egui::ComboBox::from_id_salt("disp_combo")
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
                        });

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
    let img = image::load_from_memory(ICON_PNG).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("vb_logo", color, egui::TextureOptions::LINEAR))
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

/// Seeds a tuned Intel Arc B580 / B570 `settings.ini` on fresh installations
/// so first-time users get smooth performance and clean water/glass reflections
/// out of the box. Never overwrites an existing user `settings.ini`.
fn seed_default_intel_settings_if_missing() {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let dir = PathBuf::from(local)
        .join("larp")
        .join("data")
        .join("7952987A");
    let path = dir.join("settings.ini");
    if path.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(&dir);
    let content = "\
[picture]
display_mode = borderless
frame_rate = 60
upscaler = xess
upscaler_mode = quality
upscaler_sharpening = 0.3
ray_reconstruction = off
frame_generation = 2x
frame_generator = xess
reflex = off
texture_detail = full
motion_blur = off
neural_rendering = off

[graphics]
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
ssro_sample_count = 2
tree_quality = low
imposter_quality = low
vehicle_texture_limit = high
vehicle_hd_count = 1
volumetrics_lighting_quality = low
water_reflection_res_x = 1024
water_reflection_res_y = 512
";
    let _ = std::fs::write(path, content);
}

fn open_url(url: &str) {
    let _ = Command::new("cmd.exe")
        .args(["/C", "start", "", url])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--print-hw") {
        let hw = HardwareInfo::detect();
        println!(
            "GPU={} VID={:#06x} DID={:#06x} VRAM={}MB PROFILE={:?} CPU={} THREADS={} RAM={}MB BUDGET={} UPSCALER={} FG={}",
            hw.gpu_name,
            hw.vendor_id,
            hw.device_id,
            hw.vram_mb,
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
        .with_inner_size([680.0, 845.0])
        .with_min_inner_size([620.0, 680.0]);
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
