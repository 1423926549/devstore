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
    let client = crate::http::build();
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

pub fn silent_install(path: &Path, install_dir: Option<&str>) -> Result<(), String> {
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
        // NSIS 静默安装；/D=<dir> 指定安装目录（必须是最后一个参数、不能带引号）
        let mut cmd = Command::new(path);
        cmd.arg("/S");
        #[cfg(target_os = "windows")]
        {
            if let Some(dir) = install_dir {
                let d = dir.trim();
                if !d.is_empty() {
                    use std::os::windows::process::CommandExt;
                    cmd.raw_arg(format!("/D={}", d));
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = install_dir;
        }
        cmd.status()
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

pub fn detect_install(full: &str) -> Option<(PathBuf, Option<String>)> {
    let repo = full.split('/').last().unwrap_or(full);
    let key = normalize(repo);
    // 1) 先查 Windows 卸载注册表，拿到真实安装目录与版本（最可靠）
    if let Some(r) = find_in_uninstall(&key) {
        return Some(r);
    }
    // 2) 回退：扫描常见安装目录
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
                        return Some((exe, None));
                    }
                }
            }
        }
    }
    None
}

pub fn find_installed_exe(full: &str) -> Option<PathBuf> {
    detect_install(full).map(|(p, _)| p)
}

fn find_in_uninstall(name_norm: &str) -> Option<(PathBuf, Option<String>)> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;
    if name_norm.is_empty() {
        return None;
    }
    let sub_paths = [
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for sub in sub_paths {
            let base = match RegKey::predef(hive).open_subkey_with_flags(sub, KEY_READ) {
                Ok(k) => k,
                Err(_) => continue,
            };
            for k in base.enum_keys().flatten() {
                let entry = match base.open_subkey_with_flags(&k, KEY_READ) {
                    Ok(e) => e,
                    Err(_) => continue,
                };
                let disp: String = entry.get_value("DisplayName").unwrap_or_default();
                let dn = normalize(&disp);
                if dn.is_empty() {
                    continue;
                }
                if !(dn == name_norm || dn.contains(name_norm) || name_norm.contains(&dn)) {
                    continue;
                }
                let ver = entry
                    .get_value::<String, _>("DisplayVersion")
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                if let Ok(loc) = entry.get_value::<String, _>("InstallLocation") {
                    let l = loc.trim().trim_matches('"');
                    if !l.is_empty() {
                        let dir = Path::new(l);
                        if let Some(p) = find_exe_in(dir, 2) {
                            return Some((p, ver));
                        }
                    }
                }
                if let Ok(icon) = entry.get_value::<String, _>("DisplayIcon") {
                    let ic = icon.trim().trim_matches('"').split(',').next().unwrap_or("").trim();
                    let ip = Path::new(ic);
                    if ip.exists()
                        && ip
                            .extension()
                            .map(|e| e.eq_ignore_ascii_case("exe"))
                            .unwrap_or(false)
                    {
                        return Some((ip.to_path_buf(), ver));
                    }
                    if let Some(dir) = ip.parent() {
                        if let Some(p) = find_exe_in(dir, 1) {
                            return Some((p, ver));
                        }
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
    let mut cands: Vec<PathBuf> = Vec::new();
    let mut subdirs: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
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
                    if !name.contains("uninstall")
                        && !name.contains("setup")
                        && !name.contains("update")
                        && !name.contains("crash")
                    {
                        cands.push(p);
                    }
                }
            }
        }
    }
    for d in subdirs {
        if let Some(p) = find_exe_in(&d, depth - 1) {
            cands.push(p);
        }
    }
    // 选体积最大的 exe 作为主程序，避免误选辅助程序
    cands
        .into_iter()
        .max_by_key(|p| p.metadata().map(|m| m.len()).unwrap_or(0))
}

fn find_uninstall_string(full: &str) -> Option<String> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;
    let repo = full.split('/').last().unwrap_or(full);
    let name_norm = normalize(repo);
    if name_norm.is_empty() {
        return None;
    }
    let sub_paths = [
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for sub in sub_paths {
            let base = match RegKey::predef(hive).open_subkey_with_flags(sub, KEY_READ) {
                Ok(k) => k,
                Err(_) => continue,
            };
            for k in base.enum_keys().flatten() {
                let entry = match base.open_subkey_with_flags(&k, KEY_READ) {
                    Ok(e) => e,
                    Err(_) => continue,
                };
                let disp: String = entry.get_value("DisplayName").unwrap_or_default();
                let dn = normalize(&disp);
                if dn.is_empty()
                    || !(dn == name_norm
                        || dn.contains(name_norm.as_str())
                        || name_norm.contains(dn.as_str()))
                {
                    continue;
                }
                if let Ok(q) = entry.get_value::<String, _>("QuietUninstallString") {
                    let q = q.trim();
                    if !q.is_empty() {
                        return Some(q.to_string());
                    }
                }
                if let Ok(u) = entry.get_value::<String, _>("UninstallString") {
                    let u = u.trim();
                    if !u.is_empty() {
                        return Some(u.to_string());
                    }
                }
            }
        }
    }
    None
}

fn split_uninstall(raw: &str) -> (String, String) {
    let s = raw.trim();
    if s.starts_with('"') {
        if let Some(end) = s[1..].find('"') {
            let exe = s[1..1 + end].to_string();
            let args = s[1 + end + 1..].trim().to_string();
            return (exe, args);
        }
    }
    if let Some(i) = s.find(" /") {
        (s[..i].trim().to_string(), s[i..].trim().to_string())
    } else {
        (s.to_string(), String::new())
    }
}

fn ulog(msg: &str) {
    use std::io::Write;
    if let Ok(base) = std::env::var("APPDATA") {
        let p = std::path::Path::new(&base)
            .join("com.devstore.app")
            .join("uninstall.log");
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
            let _ = writeln!(f, "{}", msg);
        }
    }
}

pub fn uninstall(full: &str) -> Result<(), String> {
    let raw = find_uninstall_string(full)
        .ok_or_else(|| "未找到该应用的卸载程序（可能未安装或为免安装版）".to_string())?;
    ulog(&format!("uninstall {} raw={}", full, raw));
    let (exe, args) = split_uninstall(&raw);
    if !Path::new(&exe).exists() {
        ulog(&format!("uninstaller not found: {}", exe));
        return Err(format!("卸载程序不存在: {}", exe));
    }
    let mut cmd = Command::new(&exe);
    let mut has_silent = false;
    for a in args.split_whitespace() {
        if a.is_empty() {
            continue;
        }
        if a.to_lowercase().starts_with("/s") {
            has_silent = true;
        }
        cmd.arg(a);
    }
    if !has_silent {
        cmd.arg("/S");
    }
    let status = cmd
        .status()
        .map_err(|e| format!("启动卸载程序失败({}): {e}", exe))?;
    ulog(&format!("uninstaller exit={:?}", status.code()));
    if !status.success() {
        return Err(format!(
            "卸载程序返回码 {:?}（若应用正在运行，请先关闭它再卸载）",
            status.code()
        ));
    }
    Ok(())
}
