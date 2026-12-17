mod config;
mod github;
mod http;
mod installer;
mod oauth;

use config::{AppConfig, InstalledRecord};
use github::{AppDetail, AppWithState, DiscoveredRepo};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

fn now_millis() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().to_string())
        .unwrap_or_else(|_| "0".into())
}

#[tauri::command]
fn get_config(app: AppHandle) -> Result<AppConfig, String> {
    Ok(config::load_config(&app))
}

#[tauri::command]
fn save_config(app: AppHandle, config: AppConfig) -> Result<(), String> {
    config::save_config(&app, &config)
}

#[tauri::command]
async fn discover_repos(app: AppHandle, username: String) -> Result<Vec<DiscoveredRepo>, String> {
    let cfg = config::load_config(&app);
    let token = cfg.github_token.clone();
    github::discover(&app, &username, Some(&token)).await
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthStatus {
    login: String,
    limit: u64,
    remaining: u64,
    reset: u64,
}

#[tauri::command]
async fn github_auth_status(token: String) -> Result<AuthStatus, String> {
    let (login, limit, remaining, reset) = github::auth_status(&token).await?;
    Ok(AuthStatus {
        login,
        limit,
        remaining,
        reset,
    })
}

#[tauri::command]
async fn oauth_login_start(app: AppHandle) -> Result<github::OauthStart, String> {
    let cfg = config::load_config(&app);
    github::oauth_start(&cfg.oauth_client_id, "read:user public_repo").await
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct LoginResult {
    token: String,
    login: String,
    limit: u64,
    remaining: u64,
    reset: u64,
}

#[tauri::command]
async fn oauth_login_wait(
    app: AppHandle,
    device_code: String,
    interval: u64,
) -> Result<LoginResult, String> {
    let mut cfg = config::load_config(&app);
    let (token, login, limit, remaining, reset) =
        github::oauth_wait(&cfg.oauth_client_id, &device_code, interval).await?;
    cfg.github_token = token.clone();
    config::save_config(&app, &cfg)?;
    Ok(LoginResult {
        token,
        login,
        limit,
        remaining,
        reset,
    })
}

#[tauri::command]
async fn oauth_login_pkce(app: AppHandle) -> Result<oauth::LoginResult, String> {
    let mut cfg = config::load_config(&app);
    let res = oauth::login_pkce(&app, &cfg.oauth_client_id, &cfg.oauth_client_secret).await?;
    cfg.github_token = res.token.clone();
    config::save_config(&app, &cfg)?;
    Ok(res)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ListAppsResult {
    apps: Vec<AppWithState>,
    errors: Vec<String>,
    store_name: String,
}

#[tauri::command]
async fn list_apps(app: AppHandle, refresh: bool) -> Result<ListAppsResult, String> {
    let cfg = config::load_config(&app);
    let mut installed = config::load_installed(&app);
    let token = cfg.github_token.clone();
    let mut apps = Vec::new();
    let mut errors = Vec::new();
    let mut store_name = String::new();
    let mut changed = false;

    // 1) 从中央清单读取上架的应用列表（支持字符串或对象条目 {repo,name,icon}）
    let entries = match github::get_catalog(&app, &cfg.catalog_url, Some(&token), refresh).await {
        Ok(cat) => {
            if let Some(n) = cat.name {
                store_name = n;
            }
            cat.apps
        }
        Err(e) => {
            errors.push(e);
            Vec::new()
        }
    };

    // 2) 逐个拉取 Release 并合并本地安装状态
    for entry in &entries {
        let full = entry.repo().to_string();
        match github::get_releases(&app, &full, Some(&token), refresh).await {
            Ok(rel) => {
                let mut info = github::app_info(&full, &rel);
                github::fill_meta(&app, &mut info, Some(&token), refresh).await;
                if let Some(nm) = entry.name() {
                    if !nm.trim().is_empty() {
                        info.display_name = Some(nm.trim().to_string());
                    }
                }
                if let Some(ip) = entry.icon() {
                    info.icon_data_url =
                        github::get_icon(&app, &full, ip, Some(&token), refresh).await;
                }

                // 已安装状态：始终以注册表（真实安装）为准，回退到本地记录
                let is_self = full.as_str() == "1423926549/devstore";
                let rec_version = installed.get(&full).map(|r| r.version.clone());
                let mut detected = crate::installer::detect_install(&full);
                if detected.is_none() && is_self {
                    if let Ok(p) = std::env::current_exe() {
                        detected = Some((p, None));
                    }
                }
                let installed_version = if let Some((exe_path, ver)) = detected {
                    let iv = ver
                        .filter(|s| !s.trim().is_empty())
                        .or_else(|| rec_version.clone())
                        .unwrap_or_else(|| info.latest_version.clone());
                    installed.insert(
                        full.clone(),
                        InstalledRecord {
                            version: iv.clone(),
                            exe_path: Some(exe_path.to_string_lossy().to_string()),
                            installed_at: now_millis(),
                        },
                    );
                    changed = true;
                    Some(iv)
                } else {
                    rec_version
                };

                let has_update = match &installed_version {
                    Some(v) => github::is_newer(&info.latest_version, v),
                    None => false,
                };
                let notes = github::latest_of(&rel)
                    .map(|r| r.body.clone())
                    .unwrap_or_default();
                apps.push(AppWithState {
                    info,
                    installed_version,
                    has_update,
                    release_notes: notes,
                    updates_count: if has_update { 1 } else { 0 },
                });
            }
            Err(e) => errors.push(format!("{}: {}", full, e)),
        }
    }

    if changed {
        let _ = config::save_installed(&app, &installed);
    }

    Ok(ListAppsResult {
        apps,
        errors,
        store_name,
    })
}

#[tauri::command]
async fn get_app_detail(app: AppHandle, full_name: String) -> Result<AppDetail, String> {
    let cfg = config::load_config(&app);
    let token = cfg.github_token.clone();
    let rel = github::get_releases(&app, &full_name, Some(&token), false).await?;
    let mut info = github::app_info(&full_name, &rel);
    github::fill_meta(&app, &mut info, Some(&token), false).await;
    let installed = config::load_installed(&app);
    let rec = installed.get(&full_name);
    Ok(AppDetail {
        info,
        releases: rel,
        installed_version: rec.map(|r| r.version.clone()),
        installed_exe: rec.and_then(|r| r.exe_path.clone()),
    })
}

#[tauri::command]
async fn download_install(app: AppHandle, full_name: String) -> Result<String, String> {
    let cfg = config::load_config(&app);
    let rel = github::get_releases(&app, &full_name, Some(&cfg.github_token), true).await?;
    let latest = github::latest_of(&rel)
        .cloned()
        .ok_or_else(|| "该仓库没有可用 Release".to_string())?;

    // store.json 对象条目里的 installer 字段：手动指定安装版资产
    let hint: Option<String> = match github::get_catalog(&app, &cfg.catalog_url, Some(&cfg.github_token), false).await {
        Ok(cat) => cat
            .apps
            .iter()
            .find(|e| e.repo() == full_name)
            .and_then(|e| e.installer().map(|s| s.to_string())),
        Err(_) => None,
    };

    // Tauri updater latest.json → platforms.*.url 指向的包（通常是安装版）
    let mut updater_urls: Vec<String> = Vec::new();
    if let Some(uja) = latest
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("latest.json"))
    {
        if let Ok(resp) = crate::http::build().get(&uja.download_url).send().await {
            if let Ok(v) = resp.json::<serde_json::Value>().await {
                if let Some(pl) = v.get("platforms").and_then(|p| p.as_object()) {
                    for (_, pv) in pl {
                        if let Some(u) = pv.get("url").and_then(|u| u.as_str()) {
                            updater_urls.push(u.to_string());
                        }
                    }
                }
            }
        }
    }

    let want = cfg.installer_type.to_lowercase();
    let asset = github::pick_installer_asset(&latest.assets, &want, hint.as_deref(), &updater_urls)
        .cloned()
        .ok_or_else(|| "该版本没有 exe/msi 安装包".to_string())?;

    std::fs::create_dir_all(&cfg.download_dir).map_err(|e| e.to_string())?;
    let dest = std::path::PathBuf::from(&cfg.download_dir).join(&asset.name);

    installer::download(&app, &full_name, &asset.download_url, &dest).await?;

    // 计算静默安装目录：<安装目录>\<应用名>；留空则用安装包默认（一般在 C 盘）
    let install_dir: Option<String> = {
        let base = cfg.install_dir.trim().trim_end_matches(|c| c == '\\' || c == '/');
        if base.is_empty() {
            None
        } else {
            let folder = full_name.split('/').last().unwrap_or("app");
            Some(format!("{}\\{}", base, folder))
        }
    };

    if cfg.silent_install {
        installer::silent_install(&dest, install_dir.as_deref())?;
    } else {
        installer::run_installer(&dest)?;
    }

    let exe = installer::find_installed_exe(&full_name);
    let mut installed = config::load_installed(&app);
    installed.insert(
        full_name.clone(),
        InstalledRecord {
            version: latest.tag.clone(),
            exe_path: exe.as_ref().map(|p| p.to_string_lossy().to_string()),
            installed_at: now_millis(),
        },
    );
    config::save_installed(&app, &installed)?;

    if cfg.auto_launch {
        if let Some(p) = &exe {
            let _ = installer::launch(p);
        }
    }

    let launched = if cfg.auto_launch && exe.is_some() {
        "，已自动启动"
    } else {
        ""
    };
    Ok(format!("已安装 {} {}{}", full_name, latest.tag, launched))
}

#[tauri::command]
fn launch_app(app: AppHandle, full_name: String) -> Result<String, String> {
    if full_name == "1423926549/devstore" {
        return Ok("DevStore 已在运行".into());
    }
    let installed = config::load_installed(&app);
    if let Some(rec) = installed.get(&full_name) {
        if let Some(p) = &rec.exe_path {
            let path = std::path::Path::new(p);
            if path.exists() {
                installer::launch(path)?;
                return Ok("已启动".into());
            }
        }
    }
    if let Some(p) = installer::find_installed_exe(&full_name) {
        installer::launch(&p)?;
        return Ok("已启动".into());
    }
    Err("未找到可启动的程序，可能尚未安装".into())
}

#[tauri::command]
fn uninstall_app(app: AppHandle, full_name: String) -> Result<String, String> {
    if full_name == "1423926549/devstore" {
        return Err("不能卸载 DevStore 自身".into());
    }
    installer::uninstall(&full_name)?;
    let mut installed = config::load_installed(&app);
    installed.remove(&full_name);
    let _ = config::save_installed(&app, &installed);
    Ok(format!("已卸载 {}", full_name))
}

#[tauri::command]
fn open_download_dir(app: AppHandle) -> Result<(), String> {
    let cfg = config::load_config(&app);
    std::fs::create_dir_all(&cfg.download_dir).ok();
    std::process::Command::new("cmd")
        .args(["/C", "start", "", &cfg.download_dir])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", &url])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SelfUpdate {
    current: String,
    latest: String,
    has_update: bool,
}

#[tauri::command]
async fn check_self_update(app: AppHandle) -> Result<SelfUpdate, String> {
    let cfg = config::load_config(&app);
    let rel =
        github::get_releases(&app, "1423926549/devstore", Some(&cfg.github_token), true).await?;
    let latest = github::latest_of(&rel)
        .map(|r| r.tag.clone())
        .unwrap_or_default();
    let current = env!("CARGO_PKG_VERSION").to_string();
    let has_update = github::is_newer(&latest, &current);
    Ok(SelfUpdate {
        current,
        latest,
        has_update,
    })
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            discover_repos,
            github_auth_status,
            oauth_login_start,
            oauth_login_wait,
            oauth_login_pkce,
            app_version,
            check_self_update,
            list_apps,
            get_app_detail,
            download_install,
            launch_app,
            uninstall_app,
            open_download_dir,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
