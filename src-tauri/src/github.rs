use crate::config;
use base64::{engine::general_purpose::STANDARD, Engine as _};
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
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub icon_data_url: Option<String>,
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

/// 中央清单 store.json 的结构。apps 支持「字符串」或「对象 {repo,name,icon}」。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AppEntry {
    Simple(String),
    Detailed {
        repo: String,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        icon: Option<String>,
        #[serde(default)]
        installer: Option<String>,
    },
}

impl AppEntry {
    pub fn repo(&self) -> &str {
        match self {
            AppEntry::Simple(s) => s,
            AppEntry::Detailed { repo, .. } => repo,
        }
    }
    pub fn name(&self) -> Option<&str> {
        match self {
            AppEntry::Detailed { name, .. } => name.as_deref(),
            _ => None,
        }
    }
    pub fn icon(&self) -> Option<&str> {
        match self {
            AppEntry::Detailed { icon, .. } => icon.as_deref(),
            _ => None,
        }
    }
    /// store.json 里可选的 installer 字段：手动指定「安装版」资产（完整文件名或其中一段，不区分大小写）
    pub fn installer(&self) -> Option<&str> {
        match self {
            AppEntry::Detailed { installer, .. } => installer.as_deref(),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub apps: Vec<AppEntry>,
}

#[derive(Serialize, Deserialize)]
struct CatalogCache {
    fetched_at: i64,
    name: Option<String>,
    apps: Vec<AppEntry>,
}

fn client() -> reqwest::Client {
    crate::http::build()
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

/// 文件名看起来像「便携版/免安装版」
pub fn looks_portable(name: &str) -> bool {
    let n = name.to_lowercase();
    [
        "portable",
        "便携",
        "免安装",
        "绿色",
        "green",
        "standalone",
        "no-install",
        "noinstall",
        "single-file",
    ]
    .iter()
    .any(|k| n.contains(k))
}

/// 文件名看起来像「安装版」（setup / installer / install / 安装 / .msi）
pub fn looks_installer(name: &str) -> bool {
    let n = name.to_lowercase();
    n.ends_with(".msi") || ["setup", "installer", "install", "安装"].iter().any(|k| n.contains(k))
}

fn url_basename(u: &str) -> &str {
    let no_q = u.split('?').next().unwrap_or(u);
    no_q.rsplit('/').next().unwrap_or(no_q)
}

/// 从 release assets 里挑「安装版」而不是「便携版」。
/// 顺序：手动 hint → Tauri 更新器 latest.json 指向的资产 → 文件名特征 → 安装类型偏好。
pub fn pick_installer_asset<'a>(
    assets: &'a [Asset],
    want: &str,
    hint: Option<&str>,
    updater_urls: &[String],
) -> Option<&'a Asset> {
    let all: Vec<&Asset> = assets
        .iter()
        .filter(|a| a.kind == "exe" || a.kind == "msi")
        .collect();
    if all.is_empty() {
        return None;
    }
    let plausible: Vec<&Asset> = all.iter().cloned().filter(|a| !looks_portable(&a.name)).collect();
    let pool: Vec<&Asset> = if plausible.is_empty() { all.clone() } else { plausible };

    // 1) 手动指定（store.json 的 installer 字段）
    if let Some(h) = hint {
        let h = h.trim().to_lowercase();
        if !h.is_empty() {
            if let Some(a) = pool.iter().find(|a| a.name.to_lowercase() == h) {
                return Some(a);
            }
            if let Some(a) = pool.iter().find(|a| a.name.to_lowercase().contains(&h)) {
                return Some(a);
            }
        }
    }

    // 2) Tauri updater latest.json 的 platforms.*.url 指向的包（通常是安装版）
    for u in updater_urls {
        let base = url_basename(u);
        if !base.is_empty() {
            if let Some(a) = pool.iter().find(|a| a.name == base) {
                return Some(a);
            }
        }
    }

    // 3) 文件名像安装包
    let inst: Vec<&Asset> = pool.iter().cloned().filter(|a| looks_installer(&a.name)).collect();
    if !inst.is_empty() {
        if let Some(a) = inst.iter().find(|a| a.kind == want) {
            return Some(a);
        }
        return inst.first().copied();
    }

    // 4) 按偏好类型兜底
    if let Some(a) = pool.iter().find(|a| a.kind == want) {
        return Some(a);
    }
    pool.first().copied()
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
        display_name: None,
        icon_data_url: None,
    }
}

pub async fn fill_meta(
    app: &AppHandle,
    info: &mut AppInfo,
    token: Option<&str>,
    refresh: bool,
) {
    if let Ok((desc, url)) = get_repo_meta(app, &info.full_name, token, refresh).await {
        if !desc.is_empty() {
            info.description = desc;
        }
        if !url.is_empty() {
            info.html_url = url;
        }
    }
}

#[derive(Serialize, Deserialize)]
struct MetaCache {
    fetched_at: i64,
    description: String,
    html_url: String,
}

/// 仓库元数据（描述/主页）带 30 分钟缓存，减少请求。
pub async fn get_repo_meta(
    app: &AppHandle,
    full: &str,
    token: Option<&str>,
    refresh: bool,
) -> Result<(String, String), String> {
    let cf = config::cache_dir(app).join(format!("meta__{}.json", full.replace('/', "__")));
    if !refresh {
        if let Ok(s) = fs::read_to_string(&cf) {
            if let Ok(c) = serde_json::from_str::<MetaCache>(&s) {
                if now_secs() - c.fetched_at < CACHE_TTL_SECS {
                    return Ok((c.description, c.html_url));
                }
            }
        }
    }
    let meta = fetch_repo_meta(full, token).await?;
    let desc = meta.description.unwrap_or_default();
    let url = if meta.html_url.is_empty() {
        format!("https://github.com/{}", full)
    } else {
        meta.html_url
    };
    if let Ok(s) = serde_json::to_string(&MetaCache {
        fetched_at: now_secs(),
        description: desc.clone(),
        html_url: url.clone(),
    }) {
        let _ = fs::write(&cf, s);
    }
    Ok((desc, url))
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

pub async fn get_catalog(
    app: &AppHandle,
    url: &str,
    token: Option<&str>,
    refresh: bool,
) -> Result<Catalog, String> {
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
    // 支持 api.github.com 的 contents 接口（Accept: raw 直接返回文件内容），
    // 也兼容普通 raw URL。带上 token 可提高额度并访问私有仓库。
    let mut rb = client()
        .get(url)
        .header("Accept", "application/vnd.github.raw");
    if let Some(t) = token {
        if !t.trim().is_empty() {
            rb = rb.bearer_auth(t.trim());
        }
    }
    let resp = rb.send().await.map_err(|e| format!("网络错误: {e}"))?;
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

#[derive(Serialize, Deserialize)]
struct IconCache {
    fetched_at: i64,
    data_url: String,
}

/// 取应用图标并转成 data URL。spec 可为仓库内相对路径或完整 URL。缓存 7 天。
pub async fn get_icon(
    app: &AppHandle,
    full: &str,
    spec: &str,
    token: Option<&str>,
    refresh: bool,
) -> Option<String> {
    const TTL: i64 = 7 * 24 * 3600;
    let dir = config::cache_dir(app).join("icons");
    let _ = fs::create_dir_all(&dir);
    let cf = dir.join(format!("{}.json", full.replace('/', "__")));
    if !refresh {
        if let Ok(s) = fs::read_to_string(&cf) {
            if let Ok(c) = serde_json::from_str::<IconCache>(&s) {
                if now_secs() - c.fetched_at < TTL {
                    return Some(c.data_url);
                }
            }
        }
    }
    let spec = spec.trim();
    if spec.is_empty() {
        return None;
    }
    let bytes: Option<Vec<u8>> = if spec.starts_with("http://") || spec.starts_with("https://") {
        match crate::http::build().get(spec).send().await {
            Ok(r) if r.status().is_success() => r.bytes().await.ok().map(|b| b.to_vec()),
            _ => None,
        }
    } else {
        let url = format!(
            "https://api.github.com/repos/{}/contents/{}",
            full,
            spec.trim_start_matches('/')
        );
        let mut rb = client().get(&url).header("Accept", "application/vnd.github.raw");
        if let Some(t) = token {
            if !t.trim().is_empty() {
                rb = rb.bearer_auth(t.trim());
            }
        }
        match rb.send().await {
            Ok(r) if r.status().is_success() => r.bytes().await.ok().map(|b| b.to_vec()),
            _ => None,
        }
    };
    let bytes = bytes?;
    let low = spec.to_lowercase();
    let mime = if low.ends_with(".svg") {
        "image/svg+xml"
    } else if low.ends_with(".ico") {
        "image/x-icon"
    } else if low.ends_with(".jpg") || low.ends_with(".jpeg") {
        "image/jpeg"
    } else {
        "image/png"
    };
    let data_url = format!("data:{};base64,{}", mime, STANDARD.encode(&bytes));
    if let Ok(s) = serde_json::to_string(&IconCache {
        fetched_at: now_secs(),
        data_url: data_url.clone(),
    }) {
        let _ = fs::write(&cf, s);
    }
    Some(data_url)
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

/// OAuth 设备流启动返回。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OauthStart {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

/// 启动 GitHub OAuth 设备流（无需 client_secret）。
pub async fn oauth_start(client_id: &str, scope: &str) -> Result<OauthStart, String> {
    let resp = reqwest::Client::builder()
        .user_agent("DevStore/0.1")
        .build()
        .map_err(|e| e.to_string())?
        .post("https://github.com/login/device/code")
        .header("Accept", "application/json")
        .form(&[("client_id", client_id), ("scope", scope)])
        .send()
        .await
        .map_err(|e| format!("网络错误: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("启动登录失败: HTTP {}", resp.status().as_u16()));
    }
    let v: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(OauthStart {
        device_code: v["device_code"].as_str().unwrap_or("").to_string(),
        user_code: v["user_code"].as_str().unwrap_or("").to_string(),
        verification_uri: v["verification_uri"]
            .as_str()
            .unwrap_or("https://github.com/login/device")
            .to_string(),
        expires_in: v["expires_in"].as_u64().unwrap_or(900),
        interval: v["interval"].as_u64().unwrap_or(5),
    })
}

/// 轮询设备流，直到用户授权或超时。返回 (token, login, limit, remaining, reset)。
pub async fn oauth_wait(
    client_id: &str,
    device_code: &str,
    interval0: u64,
) -> Result<(String, String, u64, u64, u64), String> {
    let http = reqwest::Client::builder()
        .user_agent("DevStore/0.1")
        .build()
        .map_err(|e| e.to_string())?;
    let mut interval = interval0.max(5);
    let start = now_secs();
    loop {
        if now_secs() - start > 900 {
            return Err("登录超时，请重试".into());
        }
        tokio::time::sleep(std::time::Duration::from_secs(interval)).await;
        let resp = http
            .post("https://github.com/login/oauth/access_token")
            .header("Accept", "application/json")
            .form(&[
                ("client_id", client_id),
                ("device_code", device_code),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ])
            .send()
            .await
            .map_err(|e| format!("网络错误: {e}"))?;
        let v: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if let Some(err) = v["error"].as_str() {
            match err {
                "authorization_pending" => continue,
                "slow_down" => {
                    interval += 5;
                    continue;
                }
                "expired_token" => return Err("授权码已过期，请重新登录".into()),
                "access_denied" => return Err("你取消了授权".into()),
                other => return Err(format!("登录失败: {other}")),
            }
        }
        let token = v["access_token"].as_str().unwrap_or("").to_string();
        if token.is_empty() {
            continue;
        }
        let (login, limit, remaining, reset) = auth_status(&token).await?;
        return Ok((token, login, limit, remaining, reset));
    }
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
