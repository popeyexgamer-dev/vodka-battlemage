use serde::Deserialize;
use std::time::Duration;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GITHUB_REPO: &str = "popeyexgamer-dev/vodka-battlemage";
pub const RELEASES_PAGE_URL: &str =
    "https://github.com/popeyexgamer-dev/vodka-battlemage/releases/latest";

#[derive(Debug, Clone)]
pub enum UpdateState {
    Checking,
    UpToDate,
    Available {
        latest_version: String,
        release_url: String,
        notes_preview: String,
    },
    #[allow(dead_code)]
    Failed(String),
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
}

pub fn check_latest_release() -> UpdateState {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(6))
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
    if is_newer_version(&latest, APP_VERSION) {
        let notes_preview = release
            .body
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .take(2)
            .collect::<Vec<_>>()
            .join(" — ");
        UpdateState::Available {
            latest_version: release.tag_name,
            release_url: release.html_url,
            notes_preview,
        }
    } else {
        UpdateState::UpToDate
    }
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
