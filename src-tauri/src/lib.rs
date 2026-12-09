mod config;
mod github;
mod installer;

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
    github::discover(&app, &username).await
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ListAppsResult {
    apps: Vec<AppWithState>,
    errors: Vec<String>,
}

#[tauri::command]
async fn list_apps(app: AppHandle, refresh: bool) -> Result<ListAppsResult, String> {
    let cfg = config::load_config(&app);
    let installed = config::load_installed(&app);
    let mut apps = Vec::new();
    let mut errors = Vec::new();
    for full in &cfg.repos {
        match github::get_releases(&app, full, refresh).await {
            Ok(rel) => {
                let mut info = github::app_info(full, &rel);
                github::fill_meta(&mut info).await;
                let inst = installed.get(full);
                let has_update = match inst {
                    Some(r) => github::is_newer(&info.latest_version, &r.version),
                    None => false,
                };
                let notes = github::latest_of(&rel)
                    .map(|r| r.body.clone())
                    .unwrap_or_default();
                apps.push(AppWithState {
                    info,
                    installed_version: inst.map(|r| r.version.clone()),
                    has_update,
                    release_notes: notes,
                    updates_count: if has_update { 1 } else { 0 },
                });
            }
            Err(e) => errors.push(format!("{}: {}", full, e)),
        }
    }
    Ok(ListAppsResult { apps, errors })
}

#[tauri::command]
async fn get_app_detail(app: AppHandle, full_name: String) -> Result<AppDetail, String> {
    let rel = github::get_releases(&app, &full_name, true).await?;
    let mut info = github::app_info(&full_name, &rel);
    github::fill_meta(&mut info).await;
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
    let rel = github::get_releases(&app, &full_name, true).await?;
    let latest = github::latest_of(&rel)
        .cloned()
        .ok_or_else(|| "该仓库没有可用 Release".to_string())?;

    let want = cfg.installer_type.to_lowercase();
    let asset = latest
        .assets
        .iter()
        .filter(|a| github::is_installer(&a.name))
        .find(|a| a.kind == want)
        .or_else(|| latest.assets.iter().find(|a| a.kind == "exe"))
        .or_else(|| latest.assets.iter().find(|a| a.kind == "msi"))
        .cloned()
        .ok_or_else(|| "该版本没有 exe/msi 安装包".to_string())?;

    std::fs::create_dir_all(&cfg.download_dir).map_err(|e| e.to_string())?;
    let dest = std::path::PathBuf::from(&cfg.download_dir).join(&asset.name);

    installer::download(&app, &full_name, &asset.download_url, &dest).await?;

    if cfg.silent_install {
        installer::silent_install(&dest)?;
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

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            discover_repos,
            list_apps,
            get_app_detail,
            download_install,
            launch_app,
            open_download_dir,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
