use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::Sender;
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CATALOG_MANIFEST_FILE: &str = ".vb_catalog.json";
const USER_AGENT: &str = concat!("VodkaBattlemage/", env!("CARGO_PKG_VERSION"));

/// Files that a third-party mod archive must never copy into `mods\`.
const BLOCKED_COPY_FILES: &[&str] = &[
    "sdl3.dll",
    "d3d12core.dll",
    "d3d12sdklayers.dll",
    "xinput1_4.dll",
    "vodka.exe",
    "larp.exe",
    "vodkabattlemage.exe",
    "install.bat",
    "update.bat",
    "restore-save.bat",
    "install.sh",
    "update.sh",
    "sha256sums.txt",
    "license",
    "license.txt",
    "readme.md",
    "readme.txt",
    "changelog.md",
    "install.txt",
    "start here.txt",
];

/// Plugin hosts that load `.asi` files sitting beside them themselves (matches engine `mods.rs`).
const ASI_HOSTS: &[&str] = &["vicehook.dll"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModKind {
    Dll,
    Asi,
}

#[derive(Debug, Clone)]
pub struct InstalledMod {
    /// Display filename without `.disabled`/`.off`, e.g. `ViceX.dll` or `Kerosene.asi`.
    pub display_name: String,
    /// Current path on disk (may end in `.disabled` or `.off`).
    pub path: PathBuf,
    pub kind: ModKind,
    pub enabled: bool,
    pub via_vice_hook: bool,
    pub size_bytes: u64,
    /// True if located in `%LOCALAPPDATA%\larp\mods` rather than `<exe-dir>\mods`.
    pub from_shared_larp_dir: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct CatalogModDef {
    pub id: &'static str,
    pub name: &'static str,
    pub repo: &'static str,
    pub desc_en: &'static str,
    pub desc_pl: &'static str,
    pub desc_de: &'static str,
    pub desc_ru: &'static str,
    /// Exact or substring asset matching rule applied in `pick_release_asset`.
    pub asset_rule: AssetMatchRule,
}

#[derive(Debug, Clone, Copy)]
pub enum AssetMatchRule {
    ExactIgnoreCase(&'static str),
    ZipContaining(&'static str),
    ZipPrefixExcluding {
        prefix: &'static str,
        exclude: &'static str,
    },
}

pub const CATALOG_MODS: &[CatalogModDef] = &[
    CatalogModDef {
        id: "vicex",
        name: "ViceX",
        repo: "DracoZs/ViceX",
        desc_en: "Feature-rich in-game trainer & menu (spawner, teleport, player & world tools)",
        desc_pl: "Rozbudowany trainer i menu w grze (spawner, teleport, opcje gracza i świata)",
        desc_de: "Umfangreicher In-Game-Trainer & Menü (Spawner, Teleport, Spieler- & Welt-Tools)",
        desc_ru: "Функциональный трейнер и меню в игре (спавнер, телепорт, настройки мира)",
        asset_rule: AssetMatchRule::ZipPrefixExcluding {
            prefix: "vicex-",
            exclude: "pengvin",
        },
    },
    CatalogModDef {
        id: "kerosene",
        name: "Kerosene",
        repo: "ACDevkit/Kerosene",
        desc_en: "Community trainer & spawner menu with ViceHook ASI loader",
        desc_pl: "Popularny trainer, spawner pojazdów/broni oraz loader ViceHook dla modów .asi",
        desc_de: "Community-Trainer & Spawner-Menü inkl. ViceHook ASI-Loader",
        desc_ru: "Популярный трейнер и спавнер с загрузчиком ViceHook для .asi модов",
        asset_rule: AssetMatchRule::ZipContaining("-larp.zip"),
    },
    CatalogModDef {
        id: "modmee",
        name: "Modmee Character Editor",
        repo: "Modmee/modmee-character-editor",
        desc_en: "Character appearance, outfit & body customization editor",
        desc_pl: "Edytor wyglądu postaci, ubrań i sylwetki w grze",
        desc_de: "Charakter-, Outfit- und Körper-Editor im Spiel",
        desc_ru: "Редактор внешности, одежды и фигуры персонажа",
        asset_rule: AssetMatchRule::ZipContaining("-universal.zip"),
    },
    CatalogModDef {
        id: "x3gps",
        name: "x3GPS",
        repo: "Alexr03/x3GPS",
        desc_en: "Enhanced GPS routing & minimap navigation mod",
        desc_pl: "Ulepszony GPS i nawigacja na minimapie",
        desc_de: "Verbesserte GPS-Routenführung & Minimap-Navigation",
        desc_ru: "Улучшенный GPS и навигация на миникарте",
        asset_rule: AssetMatchRule::ZipPrefixExcluding {
            prefix: "x3gps",
            exclude: "src",
        },
    },
    CatalogModDef {
        id: "achievements",
        name: "Achievements",
        repo: "Sumo1433/SumoNoir-Achievements",
        desc_en: "In-game achievement tracker and unlock popups",
        desc_pl: "System osiągnięć i powiadomień podczas gry",
        desc_de: "In-Game-Erfolge und Benachrichtigungen",
        desc_ru: "Система достижений и уведомлений в игре",
        asset_rule: AssetMatchRule::ExactIgnoreCase("Achievements.dll"),
    },
    CatalogModDef {
        id: "exitgame",
        name: "Exit Game",
        repo: "Geofferey/larp-exit-game",
        desc_en: "Adds a clean Exit Game option directly to the pause menu",
        desc_pl: "Dodaje opcję czystego wyjścia z gry prosto w menu pauzy",
        desc_de: "Fügt eine saubere Spiel-beenden-Option im Pausenmenü hinzu",
        desc_ru: "Добавляет корректный выход из игры прямо в меню паузы",
        asset_rule: AssetMatchRule::ExactIgnoreCase("larp_exit_game.dll"),
    },
    CatalogModDef {
        id: "pandamart",
        name: "PandaMart",
        repo: "Leering/PandaMart",
        desc_en: "In-game shops & purchasable items expansion (~290 MB)",
        desc_pl: "Rozszerzenie sklepów i przedmiotów do kupienia w grze (~290 MB)",
        desc_de: "In-Game-Shops & kaufbare Gegenstände (~290 MB)",
        desc_ru: "Магазины и новые предметы для покупки в игре (~290 МБ)",
        asset_rule: AssetMatchRule::ZipPrefixExcluding {
            prefix: "pandamart-",
            exclude: "build-assets",
        },
    },
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CatalogManifest {
    pub installed: BTreeMap<String, CatalogInstalledEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogInstalledEntry {
    pub version: String,
    /// Relative paths inside `mods\` (files and top-level directories created by this mod).
    pub paths: Vec<String>,
}

pub enum CatalogOpMsg {
    Progress {
        mod_id: String,
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    },
    Extracting {
        mod_id: String,
    },
    Done {
        mod_id: String,
        result: Result<String, String>,
    },
}

pub fn primary_mods_dir(exe_dir: &Path) -> PathBuf {
    exe_dir.join("mods")
}

pub fn shared_larp_mods_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("larp").join("mods"))
}

pub fn load_catalog_manifest(mods_dir: &Path) -> CatalogManifest {
    let p = mods_dir.join(CATALOG_MANIFEST_FILE);
    fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_catalog_manifest(mods_dir: &Path, manifest: &CatalogManifest) -> Result<(), String> {
    fs::create_dir_all(mods_dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(manifest).map_err(|e| e.to_string())?;
    fs::write(mods_dir.join(CATALOG_MANIFEST_FILE), json).map_err(|e| e.to_string())
}

/// Parses a filename in `mods\` into `(display_name, ModKind, enabled)`.
pub fn parse_mod_filename(file_name: &str) -> Option<(String, ModKind, bool)> {
    let lower = file_name.to_ascii_lowercase();
    let (base_name, enabled) = if lower.ends_with(".disabled") {
        (&file_name[..file_name.len() - ".disabled".len()], false)
    } else if lower.ends_with(".off") {
        (&file_name[..file_name.len() - ".off".len()], false)
    } else {
        (file_name, true)
    };

    let base_lower = base_name.to_ascii_lowercase();
    let kind = if base_lower.ends_with(".dll") {
        ModKind::Dll
    } else if base_lower.ends_with(".asi") {
        ModKind::Asi
    } else {
        return None;
    };

    Some((base_name.to_string(), kind, enabled))
}

fn scan_single_mods_dir(dir: &Path, from_shared_larp_dir: bool) -> Vec<InstalledMod> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut raw: Vec<InstalledMod> = Vec::new();
    let mut has_active_host = false;

    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some((display_name, kind, enabled)) = parse_mod_filename(name) else {
            continue;
        };
        if enabled && ASI_HOSTS.contains(&display_name.to_ascii_lowercase().as_str()) {
            has_active_host = true;
        }
        let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
        raw.push(InstalledMod {
            display_name,
            path,
            kind,
            enabled,
            via_vice_hook: false,
            size_bytes,
            from_shared_larp_dir,
        });
    }

    if has_active_host {
        for m in &mut raw {
            if m.kind == ModKind::Asi {
                m.via_vice_hook = true;
            }
        }
    }

    raw.sort_by(|a, b| {
        a.display_name
            .to_ascii_lowercase()
            .cmp(&b.display_name.to_ascii_lowercase())
    });
    raw
}

/// Scans `<exe-dir>\mods` and `%LOCALAPPDATA%\larp\mods` (the exact folders `vodka.exe` loads).
pub fn scan_installed_mods(exe_dir: &Path) -> Vec<InstalledMod> {
    let primary = primary_mods_dir(exe_dir);
    let mut out = scan_single_mods_dir(&primary, false);

    if let Some(shared) = shared_larp_mods_dir() {
        let same = fs::canonicalize(&primary).ok() == fs::canonicalize(&shared).ok();
        if !same {
            let extra = scan_single_mods_dir(&shared, true);
            out.extend(extra);
        }
    }
    out
}

/// Toggles an installed mod ON/OFF by renaming `<name>` <-> `<name>.disabled`.
/// This never touches `LARP_*` env vars, keeping shader cache (`Cache: NONE`) 100% intact.
pub fn toggle_mod_enabled(entry: &InstalledMod, enable: bool) -> Result<PathBuf, String> {
    let parent = entry
        .path
        .parent()
        .ok_or_else(|| "Invalid mod path".to_string())?;
    let target = if enable {
        parent.join(&entry.display_name)
    } else {
        parent.join(format!("{}.disabled", entry.display_name))
    };
    if target == entry.path {
        return Ok(target);
    }
    if target.exists() {
        return Err(format!(
            "Target file already exists: {}",
            target.file_name().unwrap_or_default().to_string_lossy()
        ));
    }
    fs::rename(&entry.path, &target)
        .map_err(|e| format!("Could not toggle mod (is the game running?): {e}"))?;
    Ok(target)
}

pub fn delete_mod_file(entry: &InstalledMod) -> Result<(), String> {
    fs::remove_file(&entry.path)
        .map_err(|e| format!("Could not remove mod (close the game first): {e}"))
}

/// Imports a user-selected `.dll`, `.asi`, or `.zip` file into `mods_dir`.
/// Returns the list of top-level relative paths installed.
pub fn import_mod_file(src: &Path, mods_dir: &Path) -> Result<Vec<String>, String> {
    fs::create_dir_all(mods_dir).map_err(|e| e.to_string())?;
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "dll" | "asi" => {
            let name = src
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| "Invalid mod filename".to_string())?;
            if is_blocked_copy_name(name) {
                return Err(format!("Refusing to overwrite runtime file: {name}"));
            }
            let dst = mods_dir.join(name);
            fs::copy(src, &dst).map_err(|e| format!("Failed to copy {name}: {e}"))?;
            Ok(vec![name.to_string()])
        }
        "zip" => import_mod_zip(src, mods_dir),
        _ => Err("Unsupported file type — pick a .dll, .asi, or .zip archive.".to_string()),
    }
}

fn is_blocked_copy_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    BLOCKED_COPY_FILES.contains(&lower.as_str())
        || lower.ends_with(".bat")
        || lower.ends_with(".cmd")
        || lower.ends_with(".sh")
        || lower.ends_with(".ps1")
}

fn dir_has_direct_mod_binary(dir: &Path) -> bool {
    let Ok(rd) = fs::read_dir(dir) else {
        return false;
    };
    rd.flatten().any(|e| {
        let p = e.path();
        p.is_file()
            && p.extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x.eq_ignore_ascii_case("dll") || x.eq_ignore_ascii_case("asi"))
            && p.file_name()
                .and_then(|n| n.to_str())
                .is_none_or(|n| !is_blocked_copy_name(n))
    })
}

/// Finds the right payload folder inside an extracted mod archive.
/// Supports:
/// - `<root>/mods/` (ViceX, Kerosene, PandaMart, standard larp mod packs)
/// - `<root>/payload/editor/plugins/` (Modmee Character Editor)
/// - `<root>/` directly containing `.dll` / `.asi` (x3GPS, flat archives)
/// - Single top-level wrapper folder (e.g. `MyMod-v1.0/mods/` or `MyMod-v1.0/MyMod.dll`)
/// - Shallow recursive fallback up to depth 3.
pub fn resolve_mod_payload_root(extracted_dir: &Path) -> Option<PathBuf> {
    // 1. Explicit `mods/` folder at root
    let mods_sub = extracted_dir.join("mods");
    if mods_sub.is_dir() && dir_has_direct_mod_binary(&mods_sub) {
        return Some(mods_sub);
    }

    // 2. Modmee layout (`payload/editor/plugins`)
    let modmee_sub = extracted_dir.join("payload").join("editor").join("plugins");
    if modmee_sub.is_dir() && dir_has_direct_mod_binary(&modmee_sub) {
        return Some(modmee_sub);
    }

    // 3. Direct `.dll` / `.asi` at root
    if dir_has_direct_mod_binary(extracted_dir) {
        return Some(extracted_dir.to_path_buf());
    }

    // 4. Single wrapper directory at root
    if let Ok(rd) = fs::read_dir(extracted_dir) {
        let entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        if entries.len() == 1 && entries[0].is_dir() {
            if let Some(found) = resolve_mod_payload_root(&entries[0]) {
                return Some(found);
            }
        }
    }

    // 5. BFS up to depth 3 for first folder containing a `.dll` or `.asi`
    let mut queue: Vec<(PathBuf, usize)> = vec![(extracted_dir.to_path_buf(), 0)];
    while let Some((dir, depth)) = queue.first().cloned() {
        queue.remove(0);
        if depth >= 3 {
            continue;
        }
        if let Ok(rd) = fs::read_dir(&dir) {
            let mut subdirs: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            subdirs.sort();
            for sub in subdirs {
                let name_lower = sub
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if matches!(name_lower.as_str(), "sdl3" | "bin" | "d3d12" | "licenses") {
                    continue;
                }
                if dir_has_direct_mod_binary(&sub) {
                    return Some(sub);
                }
                queue.push((sub, depth + 1));
            }
        }
    }

    None
}

fn copy_dir_recursive_safe(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if is_blocked_copy_name(name) {
            continue;
        }
        let target = dst.join(name);
        if p.is_dir() {
            copy_dir_recursive_safe(&p, &target)?;
        } else if p.is_file() {
            fs::copy(&p, &target).map_err(|e| format!("Copy failed ({name}): {e}"))?;
        }
    }
    Ok(())
}

/// Copies a resolved mod payload folder into `mods_dir` safely and returns installed top-level names.
pub fn copy_mod_payload_into(payload_root: &Path, mods_dir: &Path) -> Result<Vec<String>, String> {
    fs::create_dir_all(mods_dir).map_err(|e| e.to_string())?;
    let mut installed_paths = Vec::new();
    let mut copied_binary = false;

    for entry in fs::read_dir(payload_root)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let p = entry.path();
        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if is_blocked_copy_name(name) {
            continue;
        }
        // Skip standalone `.exe` installer wrappers at archive root
        if p.is_file()
            && p.extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x.eq_ignore_ascii_case("exe"))
        {
            continue;
        }

        let target = mods_dir.join(name);
        if p.is_dir() {
            copy_dir_recursive_safe(&p, &target)?;
            installed_paths.push(name.to_string());
        } else if p.is_file() {
            if p.extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x.eq_ignore_ascii_case("dll") || x.eq_ignore_ascii_case("asi"))
            {
                copied_binary = true;
            }
            fs::copy(&p, &target).map_err(|e| format!("Copy failed ({name}): {e}"))?;
            installed_paths.push(name.to_string());
        }
    }

    if !copied_binary {
        return Err("No .dll or .asi mod file found in the archive.".to_string());
    }
    installed_paths.sort();
    Ok(installed_paths)
}

pub fn import_mod_zip(zip_path: &Path, mods_dir: &Path) -> Result<Vec<String>, String> {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let temp_dir = std::env::temp_dir().join(format!("vb_mod_zip_{ts}"));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;

    let ps_src = zip_path.to_string_lossy().replace('\'', "''");
    let ps_dst = temp_dir.to_string_lossy().replace('\'', "''");
    let ps_cmd = format!(
        "$ProgressPreference='SilentlyContinue'; Expand-Archive -LiteralPath '{ps_src}' -DestinationPath '{ps_dst}' -Force"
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
        Ok(o) if o.status.success() => match resolve_mod_payload_root(&temp_dir) {
            Some(payload_root) => copy_mod_payload_into(&payload_root, mods_dir),
            None => Err("No .dll or .asi mod file found inside this .zip archive.".to_string()),
        },
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("Expand-Archive failed ({})", o.status)
            } else {
                err
            })
        }
        Err(e) => Err(e.to_string()),
    };

    let _ = fs::remove_dir_all(&temp_dir);
    res
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

fn pick_release_asset<'a>(assets: &'a [GhAsset], rule: AssetMatchRule) -> Option<&'a GhAsset> {
    match rule {
        AssetMatchRule::ExactIgnoreCase(target) => assets
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(target)),
        AssetMatchRule::ZipContaining(needle) => {
            let n = needle.to_ascii_lowercase();
            assets.iter().find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.ends_with(".zip") && lower.contains(&n)
            })
        }
        AssetMatchRule::ZipPrefixExcluding { prefix, exclude } => {
            let p = prefix.to_ascii_lowercase();
            let ex = exclude.to_ascii_lowercase();
            assets.iter().find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.ends_with(".zip") && lower.starts_with(&p) && !lower.contains(&ex)
            })
        }
    }
}

/// Downloads and installs a popular community mod from its official GitHub latest release.
pub fn install_catalog_mod_worker(def: CatalogModDef, mods_dir: PathBuf, tx: Sender<CatalogOpMsg>) {
    let mod_id = def.id.to_string();
    let res = (|| -> Result<String, String> {
        let api_url = format!("https://api.github.com/repos/{}/releases/latest", def.repo);
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(60))
            .build();

        let resp = agent
            .get(&api_url)
            .set("User-Agent", USER_AGENT)
            .set("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| format!("GitHub API error: {e}"))?;

        let release: GhRelease = resp
            .into_json()
            .map_err(|e| format!("Invalid GitHub release JSON: {e}"))?;

        let asset = pick_release_asset(&release.assets, def.asset_rule)
            .ok_or_else(|| format!("No compatible release file found in {}", release.tag_name))?;

        let tmp_file = std::env::temp_dir().join(format!("vb_cat_{}_{}", def.id, asset.name));
        let _ = fs::remove_file(&tmp_file);

        let dl_resp = agent
            .get(&asset.browser_download_url)
            .set("User-Agent", USER_AGENT)
            .call()
            .map_err(|e| format!("Download failed: {e}"))?;

        let total_bytes = dl_resp
            .header("Content-Length")
            .and_then(|s| s.parse::<u64>().ok());

        let mut reader = dl_resp.into_reader();
        let mut out = fs::File::create(&tmp_file).map_err(|e| e.to_string())?;
        let mut buf = [0u8; 64 * 1024];
        let mut downloaded = 0u64;
        loop {
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            downloaded += n as u64;
            let _ = tx.send(CatalogOpMsg::Progress {
                mod_id: mod_id.clone(),
                downloaded_bytes: downloaded,
                total_bytes,
            });
        }
        out.flush().map_err(|e| e.to_string())?;
        drop(out);

        let _ = tx.send(CatalogOpMsg::Extracting {
            mod_id: mod_id.clone(),
        });

        let installed_paths = import_mod_file(&tmp_file, &mods_dir);
        let _ = fs::remove_file(&tmp_file);
        let paths = installed_paths?;

        let mut manifest = load_catalog_manifest(&mods_dir);
        manifest.installed.insert(
            def.id.to_string(),
            CatalogInstalledEntry {
                version: release.tag_name.clone(),
                paths,
            },
        );
        save_catalog_manifest(&mods_dir, &manifest)?;

        Ok(format!("{} {}", def.name, release.tag_name))
    })();

    let _ = tx.send(CatalogOpMsg::Done {
        mod_id,
        result: res,
    });
}

/// Removes ONLY the files/folders recorded for a catalog mod, leaving all other mods untouched.
pub fn remove_catalog_mod(mod_id: &str, mods_dir: &Path) -> Result<(), String> {
    let mut manifest = load_catalog_manifest(mods_dir);
    let Some(entry) = manifest.installed.get(mod_id).cloned() else {
        return Ok(());
    };

    // Never delete a shared file (like ViceHook.dll) if another installed catalog mod also uses it
    let other_paths: HashSet<String> = manifest
        .installed
        .iter()
        .filter(|(k, _)| k.as_str() != mod_id)
        .flat_map(|(_, v)| v.paths.iter().map(|p| p.to_ascii_lowercase()))
        .collect();

    for rel in &entry.paths {
        if other_paths.contains(&rel.to_ascii_lowercase()) {
            continue;
        }
        let target = mods_dir.join(rel);
        let disabled = mods_dir.join(format!("{rel}.disabled"));
        let off = mods_dir.join(format!("{rel}.off"));
        for candidate in [target, disabled, off] {
            if candidate.is_dir() {
                fs::remove_dir_all(&candidate)
                    .map_err(|e| format!("Could not delete {rel} (close the game first): {e}"))?;
            } else if candidate.is_file() {
                fs::remove_file(&candidate)
                    .map_err(|e| format!("Could not delete {rel} (close the game first): {e}"))?;
            }
        }
    }

    manifest.installed.remove(mod_id);
    save_catalog_manifest(mods_dir, &manifest)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_test_dir(tag: &str) -> PathBuf {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("vb_mods_test_{tag}_{ts}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parse_mod_filename_handles_enabled_and_disabled() {
        assert_eq!(
            parse_mod_filename("ViceX.dll"),
            Some(("ViceX.dll".into(), ModKind::Dll, true))
        );
        assert_eq!(
            parse_mod_filename("Kerosene.asi.disabled"),
            Some(("Kerosene.asi".into(), ModKind::Asi, false))
        );
        assert_eq!(
            parse_mod_filename("Trainer.ASI.OFF"),
            Some(("Trainer.ASI".into(), ModKind::Asi, false))
        );
        assert_eq!(parse_mod_filename("README.txt"), None);
        assert_eq!(parse_mod_filename(".vb_catalog.json"), None);
    }

    #[test]
    fn scan_and_toggle_detects_vicehook_and_renames_cleanly() {
        let root = temp_test_dir("toggle");
        let mods_dir = root.join("mods");
        fs::create_dir_all(&mods_dir).unwrap();
        fs::write(mods_dir.join("ViceHook.dll"), b"vh").unwrap();
        fs::write(mods_dir.join("Kerosene.asi"), b"ker").unwrap();
        fs::write(mods_dir.join("x3GPS.dll.disabled"), b"gps").unwrap();

        let items = scan_single_mods_dir(&mods_dir, false);
        assert_eq!(items.len(), 3);
        let ker = items.iter().find(|m| m.display_name == "Kerosene.asi").unwrap();
        assert!(ker.enabled);
        assert!(ker.via_vice_hook);

        let gps = items.iter().find(|m| m.display_name == "x3GPS.dll").unwrap();
        assert!(!gps.enabled);

        let re_enabled = toggle_mod_enabled(gps, true).unwrap();
        assert_eq!(re_enabled, mods_dir.join("x3GPS.dll"));
        assert!(re_enabled.is_file());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn resolve_mod_payload_root_handles_all_community_layouts() {
        // 1. Kerosene/ViceX layout: <root>/mods/
        let d1 = temp_test_dir("kerosene");
        fs::create_dir_all(d1.join("mods")).unwrap();
        fs::create_dir_all(d1.join("sdl3")).unwrap();
        fs::write(d1.join("sdl3").join("SDL3.dll"), b"bad").unwrap();
        fs::write(d1.join("mods").join("Kerosene.asi"), b"ok").unwrap();
        assert_eq!(resolve_mod_payload_root(&d1), Some(d1.join("mods")));

        // 2. Modmee layout: <root>/payload/editor/plugins/
        let d2 = temp_test_dir("modmee");
        let plugins = d2.join("payload").join("editor").join("plugins");
        fs::create_dir_all(&plugins).unwrap();
        fs::write(plugins.join("modmee.asi"), b"ok").unwrap();
        assert_eq!(resolve_mod_payload_root(&d2), Some(plugins));

        // 3. Flat x3GPS layout: <root>/x3GPS.dll
        let d3 = temp_test_dir("flat");
        fs::write(d3.join("x3GPS.dll"), b"ok").unwrap();
        fs::write(d3.join("LICENSE.txt"), b"mit").unwrap();
        assert_eq!(resolve_mod_payload_root(&d3), Some(d3.clone()));

        let _ = fs::remove_dir_all(&d1);
        let _ = fs::remove_dir_all(&d2);
        let _ = fs::remove_dir_all(&d3);
    }

    #[test]
    fn catalog_remove_preserves_shared_vicehook_and_other_mods() {
        let root = temp_test_dir("remove");
        let mods_dir = root.join("mods");
        fs::create_dir_all(mods_dir.join("Kerosene")).unwrap();
        fs::write(mods_dir.join("Kerosene.asi"), b"k").unwrap();
        fs::write(mods_dir.join("ViceHook.dll"), b"v").unwrap();
        fs::write(mods_dir.join("CustomMod.dll"), b"c").unwrap();

        let mut manifest = CatalogManifest::default();
        manifest.installed.insert(
            "kerosene".into(),
            CatalogInstalledEntry {
                version: "v0.15.6".into(),
                paths: vec![
                    "Kerosene".into(),
                    "Kerosene.asi".into(),
                    "ViceHook.dll".into(),
                ],
            },
        );
        manifest.installed.insert(
            "other".into(),
            CatalogInstalledEntry {
                version: "v1.0".into(),
                paths: vec!["ViceHook.dll".into()],
            },
        );
        save_catalog_manifest(&mods_dir, &manifest).unwrap();

        remove_catalog_mod("kerosene", &mods_dir).unwrap();
        assert!(!mods_dir.join("Kerosene.asi").exists());
        assert!(!mods_dir.join("Kerosene").exists());
        // Shared ViceHook.dll and unrelated CustomMod.dll remain untouched!
        assert!(mods_dir.join("ViceHook.dll").is_file());
        assert!(mods_dir.join("CustomMod.dll").is_file());

        let _ = fs::remove_dir_all(&root);
    }
}
