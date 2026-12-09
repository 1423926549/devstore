use futures_util::StreamExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    full_name: String,
    downloaded: u64,
    total: u64,
    percent: f64,
    done: bool,
}

pub async fn download(
    app: &AppHandle,
    full: &str,
    url: &str,
    dest: &Path,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .user_agent("DevStore/0.1")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client.get(url).send().await.map_err(|e| format!("下载请求失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("下载失败: HTTP {}", resp.status().as_u16()));
    }
    let total = resp.content_length().unwrap_or(0);
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await.ok();
    }
    let mut file = tokio::fs::File::create(dest).await.map_err(|e| e.to_string())?;
    let mut downloaded: u64 = 0;
    let mut stream = resp.bytes_stream();
    let mut last = std::time::Instant::now();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;
        if last.elapsed().as_millis() > 120 {
            last = std::time::Instant::now();
            let pct = if total > 0 {
                downloaded as f64 / total as f64 * 100.0
            } else {
                0.0
            };
            let _ = app.emit(
                "download-progress",
                Progress {
                    full_name: full.to_string(),
                    downloaded,
                    total,
                    percent: pct,
                    done: false,
                },
            );
        }
    }
    file.flush().await.ok();
    let _ = app.emit(
        "download-progress",
        Progress {
            full_name: full.to_string(),
            downloaded,
            total: if total > 0 { total } else { downloaded },
            percent: 100.0,
            done: true,
        },
    );
    Ok(())
}

pub fn silent_install(path: &Path) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let status = if ext == "msi" {
        let p = path.to_string_lossy().to_string();
        Command::new("msiexec")
            .args(["/i", &p, "/qn", "/norestart"])
            .status()
    } else {
        // NSIS silent install
        Command::new(path).arg("/S").status()
    }
    .map_err(|e| format!("启动安装程序失败: {e}"))?;
    if !status.success() {
        return Err(format!(
            "安装程序返回非零退出码: {:?}",
            status.code()
        ));
    }
    Ok(())
}

pub fn run_installer(path: &Path) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let res = if ext == "msi" {
        Command::new("msiexec").arg("/i").arg(path).spawn()
    } else {
        Command::new(path).spawn()
    };
    res.map(|_| ()).map_err(|e| e.to_string())
}

pub fn launch(exe: &Path) -> Result<(), String> {
    Command::new("cmd")
        .args(["/C", "start", "", &exe.to_string_lossy()])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

pub fn find_installed_exe(full: &str) -> Option<PathBuf> {
    let repo = full.split('/').last().unwrap_or(full);
    let key = normalize(repo);
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let mut roots: Vec<PathBuf> = vec![
        PathBuf::from(format!("{}\\AppData\\Local", home)),
        PathBuf::from(format!("{}\\AppData\\Local\\Programs", home)),
        PathBuf::from(format!("{}\\AppData\\Roaming", home)),
        PathBuf::from("C:\\Program Files"),
        PathBuf::from("C:\\Program Files (x86)"),
    ];
    roots.dedup();
    for root in roots {
        if let Ok(rd) = std::fs::read_dir(&root) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                let dirname = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();
                let nd = normalize(&dirname);
                if nd == key || (nd.len() > 3 && (nd.contains(&key) || key.contains(&nd))) {
                    if let Some(exe) = find_exe_in(&p, 2) {
                        return Some(exe);
                    }
                }
            }
        }
    }
    None
}

fn find_exe_in(dir: &Path, depth: u32) -> Option<PathBuf> {
    if depth == 0 {
        return None;
    }
    let rd = std::fs::read_dir(dir).ok()?;
    let mut subdirs = vec![];
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            subdirs.push(p);
        } else if let Some(ext) = p.extension().and_then(|x| x.to_str()) {
            if ext.eq_ignore_ascii_case("exe") {
                let name = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if !name.contains("uninstall") && !name.contains("setup") && !name.contains("update") {
                    return Some(p);
                }
            }
        }
    }
    for d in subdirs {
        if let Some(p) = find_exe_in(&d, depth - 1) {
            return Some(p);
        }
    }
    None
}
