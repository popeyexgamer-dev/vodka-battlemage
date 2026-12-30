use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GITHUB_REPO: &str = "popeyexgamer-dev/vodka-battlemage";
pub const RELEASES_PAGE_URL: &str =
    "https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub enum UpdateState {
    Checking,
    UpToDate,
    Available {
        latest_version: String,
        release_url: String,
        notes_preview: String,
        installer_url: Option<String>,
        installer_name: Option<String>,
        sha256sums_url: Option<String>,
    },
    #[allow(dead_code)]
    Failed(String),
}

#[derive(Debug, Clone)]
pub enum SelfUpdateMsg {
    Downloading {
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    },
    Verifying,
    ReadyToInstall(PathBuf),
    Failed(String),
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

pub fn check_latest_release() -> UpdateState {
    check_latest_release_for(APP_VERSION)
}

pub fn check_latest_release_for(current_version: &str) -> UpdateState {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(8))
        .build();

    let resp = match agent
        .get(&url)
        .set("User-Agent", &format!("VodkaBattlemage/{APP_VERSION}"))
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(r) => r,
        Err(ureq::Error::Status(404, _)) => return UpdateState::UpToDate,
        Err(e) => return UpdateState::Failed(e.to_string()),
    };

    let release: GitHubRelease = match resp.into_json() {
        Ok(j) => j,
        Err(e) => return UpdateState::Failed(e.to_string()),
    };

    let latest = release.tag_name.trim().trim_start_matches('v').to_string();
    if is_newer_version(&latest, current_version) {
        let notes_preview = clean_release_notes_preview(release.body.as_deref().unwrap_or(""));

        let installer = release.assets.iter().find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower.ends_with(".exe") && lower.contains("setup")
        });
        let sha256sums = release
            .assets
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"));

        UpdateState::Available {
            latest_version: release.tag_name,
            release_url: release.html_url,
            notes_preview,
            installer_url: installer.map(|a| a.browser_download_url.clone()),
            installer_name: installer.map(|a| a.name.clone()),
            sha256sums_url: sha256sums.map(|a| a.browser_download_url.clone()),
        }
    } else {
        UpdateState::UpToDate
    }
}

pub fn clean_release_notes_preview(body: &str) -> String {
    let mut parts = Vec::new();
    for raw_line in body.lines() {
        let line = raw_line.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.chars().all(|c| c == '-' || c == '=' || c == '*') {
            continue;
        }
        let cleaned = line
            .trim_start_matches('#')
            .trim()
            .trim_start_matches(['-', '*', '•'])
            .trim()
            .replace("**", "")
            .replace('`', "");
        if cleaned.is_empty() {
            continue;
        }
        parts.push(cleaned);
        if parts.len() >= 2 {
            break;
        }
    }
    let joined = parts.join(" — ");
    let mut out = String::new();
    for (i, ch) in joined.chars().enumerate() {
        if i >= 115 {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

pub fn download_and_verify_installer<F>(
    installer_url: &str,
    installer_name: &str,
    sha256sums_url: Option<&str>,
    mut on_progress: F,
) -> Result<PathBuf, String>
where
    F: FnMut(SelfUpdateMsg),
{
    let safe_name = Path::new(installer_name)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty() && n.to_ascii_lowercase().ends_with(".exe"))
        .unwrap_or("VodkaBattlemage-Setup.exe");

    let update_dir = std::env::temp_dir().join("VodkaBattlemage-Update");
    fs::create_dir_all(&update_dir).map_err(|e| format!("Cannot create temp folder: {e}"))?;

    let final_path = update_dir.join(safe_name);
    let part_path = update_dir.join(format!("{safe_name}.part"));
    let _ = fs::remove_file(&part_path);

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(60))
        .build();

    let resp = agent
        .get(installer_url)
        .set("User-Agent", &format!("VodkaBattlemage/{APP_VERSION}"))
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;

    let total_bytes = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());

    let mut reader = resp.into_reader();
    let mut file =
        File::create(&part_path).map_err(|e| format!("Cannot create temp installer: {e}"))?;

    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut downloaded: u64 = 0;
    let mut last_reported: u64 = 0;

    on_progress(SelfUpdateMsg::Downloading {
        downloaded_bytes: 0,
        total_bytes,
    });

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Read error while downloading: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Write error while saving update: {e}"))?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;

        if downloaded.saturating_sub(last_reported) >= 131_072
            || total_bytes.is_some_and(|t| downloaded >= t)
        {
            last_reported = downloaded;
            on_progress(SelfUpdateMsg::Downloading {
                downloaded_bytes: downloaded,
                total_bytes,
            });
        }
    }

    file.flush()
        .map_err(|e| format!("Flush error on downloaded update: {e}"))?;
    drop(file);

    if downloaded < 100_000 {
        let _ = fs::remove_file(&part_path);
        return Err("Downloaded installer looks too small or incomplete.".to_string());
    }

    let actual_sha256 = hex_lower(&hasher.finalize());

    if let Some(sums_url) = sha256sums_url {
        on_progress(SelfUpdateMsg::Verifying);
        let sums_resp = agent
            .get(sums_url)
            .set("User-Agent", &format!("VodkaBattlemage/{APP_VERSION}"))
            .call()
            .map_err(|e| {
                let _ = fs::remove_file(&part_path);
                format!("Could not fetch SHA256SUMS.txt: {e}")
            })?;
        let sums_text = sums_resp.into_string().map_err(|e| {
            let _ = fs::remove_file(&part_path);
            format!("Could not read SHA256SUMS.txt: {e}")
        })?;

        let expected = parse_sha256_for_file(&sums_text, safe_name).ok_or_else(|| {
            let _ = fs::remove_file(&part_path);
            format!("SHA256SUMS.txt does not list {safe_name}")
        })?;

        if !expected.eq_ignore_ascii_case(&actual_sha256) {
            let _ = fs::remove_file(&part_path);
            return Err(format!(
                "SHA-256 mismatch for {safe_name} (expected {expected}, got {actual_sha256})"
            ));
        }
    }

    let _ = fs::remove_file(&final_path);
    fs::rename(&part_path, &final_path)
        .map_err(|e| format!("Cannot finalize downloaded installer: {e}"))?;

    Ok(final_path)
}

pub fn spawn_silent_self_update(setup_exe: &Path, target_dir: &Path) -> Result<(), String> {
    let update_dir = setup_exe
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| std::env::temp_dir().join("VodkaBattlemage-Update"));
    fs::create_dir_all(&update_dir).map_err(|e| format!("Cannot prepare update helper: {e}"))?;

    let helper_script = update_dir.join("apply-update.ps1");
    let pid = std::process::id();
    let target_dir_clean = target_dir
        .to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .to_string();
    let target_exe = Path::new(&target_dir_clean).join("VodkaBattlemage.exe");

    let ps_setup = setup_exe.to_string_lossy().replace('\'', "''");
    let ps_target_dir = target_dir_clean.replace('\'', "''");
    let ps_target_exe = target_exe.to_string_lossy().replace('\'', "''");
    let ps_log = update_dir
        .join("update.log")
        .to_string_lossy()
        .replace('\'', "''");

    let script_content = format!(
        r#"$ErrorActionPreference = 'Stop'
$parentPid = {pid}
$setupExe = '{ps_setup}'
$targetDir = '{ps_target_dir}'
$targetExe = '{ps_target_exe}'
$logFile = '{ps_log}'

try {{
    try {{ Wait-Process -Id $parentPid -Timeout 20 -ErrorAction SilentlyContinue }} catch {{}}
    Start-Sleep -Milliseconds 500

    # Wait briefly if another VodkaBattlemage process still holds the exe handle
    for ($i = 0; $i -lt 10; $i++) {{
        $running = Get-Process -Name 'VodkaBattlemage' -ErrorAction SilentlyContinue
        if (-not $running) {{ break }}
        Start-Sleep -Milliseconds 300
    }}

    # NSIS requires /D= as the final unquoted parameter
    $proc = Start-Process -FilePath $setupExe -ArgumentList "/S /D=$targetDir" -Wait -PassThru
    if ($proc.ExitCode -ne 0) {{
        throw "NSIS silent installer exited with code $($proc.ExitCode)"
    }}

    if (Test-Path -LiteralPath $targetExe) {{
        Start-Process -FilePath $targetExe -WorkingDirectory $targetDir
    }}

    Remove-Item -LiteralPath $setupExe -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $logFile -Force -ErrorAction SilentlyContinue
}} catch {{
    $_ | Out-String | Set-Content -LiteralPath $logFile -Encoding UTF8 -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath $targetExe) {{
        Start-Process -FilePath $targetExe -WorkingDirectory $targetDir -ErrorAction SilentlyContinue
    }}
}} finally {{
    Remove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force -ErrorAction SilentlyContinue
}}
"#
    );

    fs::write(&helper_script, script_content)
        .map_err(|e| format!("Cannot write update helper script: {e}"))?;

    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&helper_script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Cannot launch update helper: {e}"))?;

    Ok(())
}

pub fn parse_sha256_for_file(sums_text: &str, filename: &str) -> Option<String> {
    for raw_line in sums_text.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let rest = parts.collect::<Vec<_>>().join(" ");
        let file = rest.trim_start_matches('*').trim();
        let base = Path::new(file)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file);
        if hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
            && base.eq_ignore_ascii_case(filename)
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn parse_semver(v: &str) -> (u64, u64, u64) {
    let core = v.trim().trim_start_matches('v').split('-').next().unwrap_or("");
    let mut parts = core.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_markdown_headings_from_preview() {
        let body = "## Vodka Battlemage v1.0.4 — Fresh-Install Intel Arc Settings Fix\n\n### What's fixed / Co poprawiono\n- Fixed settings\n";
        let preview = clean_release_notes_preview(body);
        assert!(!preview.contains("##"));
        assert!(!preview.contains("###"));
        assert!(preview.starts_with("Vodka Battlemage v1.0.4"));
    }

    #[test]
    fn parses_standard_and_bom_sha256sums() {
        let sums = "\u{feff}0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  VodkaBattlemage-Setup-v1.0.5.exe\n\
                    fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210 *VodkaBattlemage-v1.0.5-win64-portable.zip\n";
        assert_eq!(
            parse_sha256_for_file(sums, "VodkaBattlemage-Setup-v1.0.5.exe").as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        assert_eq!(
            parse_sha256_for_file(sums, "VodkaBattlemage-v1.0.5-win64-portable.zip").as_deref(),
            Some("fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210")
        );
    }

    #[test]
    fn semver_compare_works() {
        assert!(is_newer_version("v1.0.5", "1.0.4"));
        assert!(!is_newer_version("v1.0.5", "1.0.5"));
        assert!(!is_newer_version("v1.0.4", "1.0.5"));
    }

    #[test]
    fn hidden_powershell_helper_executes_cleanly() {
        let dir = std::env::temp_dir().join("vb_ps_spawn_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("ok.txt");
        let script = dir.join("test.ps1");
        fs::write(
            &script,
            format!(
                "Set-Content -LiteralPath '{}' -Value 'OK' -NoNewline\n",
                marker.to_string_lossy().replace('\'', "''")
            ),
        )
        .unwrap();

        let mut child = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(&script)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .expect("spawn hidden powershell failed");
        let status = child.wait().expect("wait failed");
        assert!(status.success(), "powershell exited with {status}");
        assert_eq!(fs::read_to_string(&marker).unwrap(), "OK");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore]
    fn live_github_download_and_sha256_verify() {
        let state = check_latest_release_for("0.0.1");
        match state {
            UpdateState::Available {
                latest_version,
                notes_preview,
                installer_url,
                installer_name,
                sha256sums_url,
                ..
            } => {
                println!("LIVE_LATEST={latest_version}");
                println!("PREVIEW={notes_preview}");
                assert!(!notes_preview.contains("##"));
                let url = installer_url.expect("installer_url missing in GitHub release");
                let name = installer_name.expect("installer_name missing in GitHub release");
                assert!(sha256sums_url.is_some(), "SHA256SUMS.txt missing in GitHub release");
                let mut verified = false;
                let path = download_and_verify_installer(
                    &url,
                    &name,
                    sha256sums_url.as_deref(),
                    |msg| {
                        if matches!(msg, SelfUpdateMsg::Verifying) {
                            verified = true;
                        }
                    },
                )
                .expect("download_and_verify_installer failed");
                assert!(verified, "SHA-256 verify stage should have run");
                assert!(path.is_file(), "downloaded installer missing");
                let size = fs::metadata(&path).unwrap().len();
                println!("DOWNLOADED_OK={} ({} bytes)", path.display(), size);
                let _ = fs::remove_file(&path);
            }
            other => panic!("Expected UpdateState::Available, got {other:?}"),
        }
    }
}
