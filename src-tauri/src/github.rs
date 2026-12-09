use crate::config;
use serde::{Deserialize, Serialize};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

const CACHE_TTL_SECS: i64 = 1800; // 30 min

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub download_url: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub body: String,
    pub published_at: String,
    pub prerelease: bool,
    pub html_url: String,
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub full_name: String,
    pub owner: String,
    pub name: String,
    pub description: String,
    pub html_url: String,
    pub latest_version: String,
    pub latest_published_at: String,
    pub release_count: usize,
    pub asset_count: usize,
    pub installer_downloads: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppWithState {
    #[serde(flatten)]
    pub info: AppInfo,
    pub installed_version: Option<String>,
    pub has_update: bool,
    pub release_notes: String,
    pub updates_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDetail {
    pub info: AppInfo,
    pub releases: Vec<Release>,
    pub installed_version: Option<String>,
    pub installed_exe: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredRepo {
    pub name: String,
    pub full_name: String,
    pub description: String,
    pub html_url: String,
    pub has_releases: bool,
    pub latest_tag: String,
}

// ---- Raw GitHub JSON ----
#[allow(dead_code)]
#[derive(Deserialize)]
struct GhRepo {
    name: String,
    full_name: String,
    description: Option<String>,
    html_url: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    published_at: Option<String>,
    prerelease: bool,
    draft: bool,
    html_url: String,
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

#[derive(Serialize, Deserialize)]
struct CacheFile {
    fetched_at: i64,
    releases: Vec<Release>,
}

/// 中央清单 store.json 的结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub apps: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct CatalogCache {
    fetched_at: i64,
    name: Option<String>,
    apps: Vec<String>,
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent("DevStore/0.1 (+https://github.com/1423926549)")
        .build()
        .unwrap_or_default()
}

/// GET 请求构造：带上可选的 Bearer Token（登录后可提升额度到 5000/小时）。
fn gget(c: &reqwest::Client, url: &str, token: Option<&str>) -> reqwest::RequestBuilder {
    let rb = c.get(url).header("Accept", "application/vnd.github+json");
    match token {
        Some(t) if !t.trim().is_empty() => rb.bearer_auth(t.trim()),
        _ => rb,
    }
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn asset_kind(name: &str) -> String {
    let n = name.to_lowercase();
    if n.ends_with(".exe") {
        "exe".into()
    } else if n.ends_with(".msi") {
        "msi".into()
    } else if n.ends_with(".sig") {
        "sig".into()
    } else if n.ends_with(".json") {
        "json".into()
    } else if n.ends_with(".zip") || n.ends_with(".gz") || n.ends_with(".7z") {
        "archive".into()
    } else {
        "other".into()
    }
}

pub fn is_installer(name: &str) -> bool {
    let k = asset_kind(name);
    k == "exe" || k == "msi"
}

fn map_release(g: GhRelease) -> Release {
    Release {
        tag: g.tag_name,
        name: g.name.unwrap_or_default(),
        body: g.body.unwrap_or_default(),
        published_at: g.published_at.unwrap_or_default(),
        prerelease: g.prerelease,
        html_url: g.html_url,
        assets: g
            .assets
            .into_iter()
            .map(|a| Asset {
                kind: asset_kind(&a.name),
                name: a.name,
                size: a.size,
                download_url: a.browser_download_url,
            })
            .collect(),
    }
}

async fn fetch_releases_raw(full: &str, token: Option<&str>) -> Result<Vec<GhRelease>, String> {
    let url = format!("https://api.github.com/repos/{}/releases?per_page=100", full);
    let resp = gget(&client(), &url, token)
        .send()
        .await
        .map_err(|e| format!("网络错误: {e}"))?;
    let status = resp.status();
    if status.as_u16() == 403 || status.as_u16() == 429 {
        let remaining = resp
            .headers()
            .get("x-ratelimit-remaining")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("?");
        return Err(format!(
            "GitHub API 限流（HTTP {}，剩余额度 {}）。未登录每小时仅 60 次，请在设置里登录以提升到 5000 次/小时。",
            status.as_u16(),
            remaining
        ));
    }
    if !status.is_success() {
        return Err(format!("GitHub API 错误: HTTP {}", status.as_u16()));
    }
    resp.json::<Vec<GhRelease>>()
        .await
        .map_err(|e| format!("解析 Release 失败: {e}"))
}

async fn fetch_repo_meta(full: &str, token: Option<&str>) -> Result<GhRepo, String> {
    let url = format!("https://api.github.com/repos/{}", full);
    let resp = gget(&client(), &url, token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    resp.json::<GhRepo>().await.map_err(|e| e.to_string())
}

fn cache_file(app: &AppHandle, full: &str) -> std::path::PathBuf {
    let safe = full.replace('/', "__");
    config::cache_dir(app).join(format!("{}.json", safe))
}

pub async fn get_releases(
    app: &AppHandle,
    full: &str,
    token: Option<&str>,
    refresh: bool,
) -> Result<Vec<Release>, String> {
    let cf = cache_file(app, full);
    if !refresh {
        if let Ok(s) = fs::read_to_string(&cf) {
            if let Ok(c) = serde_json::from_str::<CacheFile>(&s) {
                if now_secs() - c.fetched_at < CACHE_TTL_SECS {
                    return Ok(c.releases);
                }
            }
        }
    }
    let raw = fetch_releases_raw(full, token).await?;
    let releases: Vec<Release> = raw
        .into_iter()
        .filter(|r| !r.draft)
        .map(map_release)
        .collect();
    let cf_data = CacheFile {
        fetched_at: now_secs(),
        releases: releases.clone(),
    };
    if let Ok(s) = serde_json::to_string(&cf_data) {
        let _ = fs::write(&cf, s);
    }
    Ok(releases)
}

pub fn latest_of(releases: &[Release]) -> Option<&Release> {
    releases
        .iter()
        .find(|r| !r.prerelease)
        .or_else(|| releases.first())
}

pub fn app_info(full: &str, releases: &[Release]) -> AppInfo {
    let (owner, name) = full.split_once('/').unwrap_or((full, full));
    let latest = latest_of(releases);
    let installer_downloads = latest
        .map(|r| {
            r.assets
                .iter()
                .filter(|a| is_installer(&a.name))
                .map(|a| a.size)
                .sum()
        })
        .unwrap_or(0);
    AppInfo {
        full_name: full.to_string(),
        owner: owner.to_string(),
        name: name.to_string(),
        description: String::new(),
        html_url: format!("https://github.com/{}", full),
        latest_version: latest.map(|r| r.tag.clone()).unwrap_or_default(),
        latest_published_at: latest.map(|r| r.published_at.clone()).unwrap_or_default(),
        release_count: releases.len(),
        asset_count: latest
            .map(|r| r.assets.iter().filter(|a| is_installer(&a.name)).count())
            .unwrap_or(0),
        installer_downloads,
    }
}

pub async fn fill_meta(info: &mut AppInfo, token: Option<&str>) {
    if let Ok(meta) = fetch_repo_meta(&info.full_name, token).await {
        if let Some(d) = meta.description {
            info.description = d;
        }
        if !meta.html_url.is_empty() {
            info.html_url = meta.html_url;
        }
    }
}

fn parse_ver(v: &str) -> Vec<u64> {
    v.trim_start_matches(|c: char| !c.is_ascii_digit())
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u64>().unwrap_or(0))
        .collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    if latest.is_empty() {
        return false;
    }
    parse_ver(latest) > parse_ver(current)
}

pub async fn get_catalog(app: &AppHandle, url: &str, refresh: bool) -> Result<Catalog, String> {
    let cf = config::cache_dir(app).join("catalog.json");
    if !refresh {
        if let Ok(s) = fs::read_to_string(&cf) {
            if let Ok(c) = serde_json::from_str::<CatalogCache>(&s) {
                if now_secs() - c.fetched_at < CACHE_TTL_SECS {
                    return Ok(Catalog {
                        name: c.name,
                        apps: c.apps,
                    });
                }
            }
        }
    }
    let resp = client()
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("网络错误: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("获取中央清单失败: HTTP {}", resp.status().as_u16()));
    }
    let text = resp.text().await.map_err(|e| e.to_string())?;
    let cat: Catalog =
        serde_json::from_str(&text).map_err(|e| format!("解析 store.json 失败: {e}"))?;
    if let Ok(s) = serde_json::to_string(&CatalogCache {
        fetched_at: now_secs(),
        name: cat.name.clone(),
        apps: cat.apps.clone(),
    }) {
        let _ = fs::write(&cf, s);
    }
    Ok(cat)
}

pub async fn discover(
    app: &AppHandle,
    username: &str,
    token: Option<&str>,
) -> Result<Vec<DiscoveredRepo>, String> {
    let _ = app;
    let url = format!(
        "https://api.github.com/users/{}/repos?per_page=100&sort=updated",
        username
    );
    let resp = gget(&client(), &url, token)
        .send()
        .await
        .map_err(|e| format!("网络错误: {e}"))?;
    let status = resp.status();
    if status.as_u16() == 403 || status.as_u16() == 429 {
        return Err("GitHub API 限流，请登录后重试".into());
    }
    if !status.is_success() {
        return Err(format!("获取仓库失败: HTTP {}", status.as_u16()));
    }
    let repos: Vec<GhRepo> = resp.json().await.map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in repos {
        let rel_url = format!(
            "https://api.github.com/repos/{}/releases?per_page=1",
            r.full_name
        );
        let mut has = false;
        let mut tag = String::new();
        if let Ok(rr) = gget(&client(), &rel_url, token).send().await {
            if rr.status().is_success() {
                if let Ok(list) = rr.json::<Vec<GhRelease>>().await {
                    if let Some(first) = list.into_iter().next() {
                        if !first.draft {
                            has = true;
                            tag = first.tag_name;
                        }
                    }
                }
            }
        }
        out.push(DiscoveredRepo {
            name: r.name,
            full_name: r.full_name,
            description: r.description.unwrap_or_default(),
            html_url: r.html_url,
            has_releases: has,
            latest_tag: tag,
        });
    }
    out.sort_by(|a, b| b.has_releases.cmp(&a.has_releases));
    Ok(out)
}

/// 校验令牌并返回 (登录名, 限额, 剩余, 重置时间戳)。
pub async fn auth_status(token: &str) -> Result<(String, u64, u64, u64), String> {
    if token.trim().is_empty() {
        return Err("请填写 GitHub Personal Access Token".into());
    }
    let c = client();
    let u_resp = gget(&c, "https://api.github.com/user", Some(token))
        .send()
        .await
        .map_err(|e| format!("网络错误: {e}"))?;
    if u_resp.status().as_u16() == 401 {
        return Err("令牌无效或已过期".into());
    }
    if !u_resp.status().is_success() {
        return Err(format!("校验失败: HTTP {}", u_resp.status().as_u16()));
    }
    let uj: serde_json::Value = u_resp.json().await.map_err(|e| e.to_string())?;
    let login = uj
        .get("login")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    let mut limit = 0u64;
    let mut remaining = 0u64;
    let mut reset = 0u64;
    if let Ok(r_resp) = gget(&c, "https://api.github.com/rate_limit", Some(token))
        .send()
        .await
    {
        if let Ok(rj) = r_resp.json::<serde_json::Value>().await {
            if let Some(core) = rj.get("resources").and_then(|r| r.get("core")) {
                limit = core.get("limit").and_then(|v| v.as_u64()).unwrap_or(0);
                remaining = core.get("remaining").and_then(|v| v.as_u64()).unwrap_or(0);
                reset = core.get("reset").and_then(|v| v.as_u64()).unwrap_or(0);
            }
        }
    }
    Ok((login, limit, remaining, reset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare_works() {
        assert!(is_newer("v0.1.6", "v0.1.5"));
        assert!(is_newer("v0.1.14", "v0.1.9"));
        assert!(is_newer("0.2.0", "0.1.99"));
        assert!(!is_newer("v0.1.5", "v0.1.5"));
        assert!(!is_newer("v0.1.5", "v0.1.6"));
        assert!(!is_newer("", "v1.0.0"));
        assert!(is_newer("v1.0.0", "0.9.9"));
    }

    #[test]
    fn asset_kind_detects_installers() {
        assert_eq!(asset_kind("NovaFiles_0.1.6_x64-setup.exe"), "exe");
        assert_eq!(asset_kind("FerroDB.Studio_0.1.14_x64_en-US.msi"), "msi");
        assert_eq!(asset_kind("latest.json"), "json");
        assert_eq!(asset_kind("app.exe.sig"), "sig");
        assert!(is_installer("A_0.1.2_x64-setup.exe"));
        assert!(is_installer("B_0.1.0_x64.msi"));
        assert!(!is_installer("latest.json"));
        assert!(!is_installer("x.exe.sig"));
    }

    #[test]
    fn latest_prefers_non_prerelease() {
        let rel = |tag: &str, pre: bool| Release {
            tag: tag.into(),
            name: String::new(),
            body: String::new(),
            published_at: String::new(),
            prerelease: pre,
            html_url: String::new(),
            assets: vec![],
        };
        let releases = vec![rel("v2.0.0-beta", true), rel("v1.5.0", false)];
        assert_eq!(latest_of(&releases).unwrap().tag, "v1.5.0");
    }

    #[tokio::test]
    #[ignore]
    async fn live_fetch_novafiles() {
        let reps = fetch_releases_raw("1423926549/novafiles", None)
            .await
            .expect("fetch releases");
        assert!(!reps.is_empty());
        let rels: Vec<Release> = reps.into_iter().map(map_release).collect();
        let latest = latest_of(&rels).unwrap();
        assert!(
            latest.assets.iter().any(|a| a.kind == "exe"),
            "expected an exe asset"
        );
    }
}
