use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// 中央清单地址：客户端从中读取"上架哪些应用"。
/// 用 api.github.com 的 contents 接口（raw.githubusercontent.com 在部分网络会被屏蔽）。
pub const DEFAULT_CATALOG_URL: &str =
    "https://api.github.com/repos/1423926549/devstore/contents/store.json?ref=main";

/// GitHub OAuth App 的 client_id / secret（授权码 + PKCE）。
/// 通过构建时环境变量注入，避免把 secret 写进公开仓库：
///   DEVSTORE_CLIENT_ID / DEVSTORE_CLIENT_SECRET
pub const DEFAULT_OAUTH_CLIENT_ID: &str = match option_env!("DEVSTORE_CLIENT_ID") {
    Some(v) => v,
    None => "",
};
pub const DEFAULT_OAUTH_CLIENT_SECRET: &str = match option_env!("DEVSTORE_CLIENT_SECRET") {
    Some(v) => v,
    None => "",
};

/// 旧设备流使用的 GitHub CLI client_id，迁移时清空。
const LEGACY_GH_CLIENT_ID: &str = "Iv1.b507a08c87ecfe98";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub catalog_url: String,
    pub github_token: String,
    #[serde(default = "default_oauth_client_id")]
    pub oauth_client_id: String,
    #[serde(default)]
    pub oauth_client_secret: String,
    pub download_dir: String,
    pub installer_type: String,
    #[serde(default)]
    pub install_dir: String,
    pub silent_install: bool,
    pub auto_launch: bool,
    pub theme: String,
    pub check_on_startup: bool,
}

fn default_oauth_client_id() -> String {
    DEFAULT_OAUTH_CLIENT_ID.into()
}

impl Default for AppConfig {
    fn default() -> Self {
        let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Public".into());
        AppConfig {
            catalog_url: DEFAULT_CATALOG_URL.into(),
            github_token: String::new(),
            oauth_client_id: DEFAULT_OAUTH_CLIENT_ID.into(),
            oauth_client_secret: DEFAULT_OAUTH_CLIENT_SECRET.into(),
            download_dir: format!("{}\\Downloads\\DevStore", home),
            installer_type: "exe".into(),
            install_dir: String::new(),
            silent_install: true,
            auto_launch: true,
            theme: "light".into(),
            check_on_startup: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledRecord {
    pub version: String,
    #[serde(default)]
    pub exe_path: Option<String>,
    pub installed_at: String,
}

pub fn data_dir(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn cache_dir(app: &AppHandle) -> PathBuf {
    let dir = data_dir(app).join("cache");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_path(app: &AppHandle) -> PathBuf {
    data_dir(app).join("config.json")
}

pub fn installed_path(app: &AppHandle) -> PathBuf {
    data_dir(app).join("installed.json")
}

pub fn load_config(app: &AppHandle) -> AppConfig {
    let p = config_path(app);
    if let Ok(s) = fs::read_to_string(&p) {
        if let Ok(c) = serde_json::from_str::<AppConfig>(&s) {
            let mut c = c;
            // 迁移旧版本：把被墙的 raw.githubusercontent 地址换成 API contents 地址
            if c.catalog_url.trim().is_empty()
                || c.catalog_url
                    .contains("raw.githubusercontent.com/1423926549/devstore")
            {
                c.catalog_url = DEFAULT_CATALOG_URL.into();
                let _ = save_config(app, &c);
            }
            // 迁移旧版本：设备流的 gh client_id 不适用于 PKCE，清空让用户填自己的
            if c.oauth_client_id == LEGACY_GH_CLIENT_ID {
                c.oauth_client_id = String::new();
                let _ = save_config(app, &c);
            }
            // 若配置里没有 OAuth 应用信息，则用构建时内置的默认值填充
            if c.oauth_client_id.trim().is_empty() && !DEFAULT_OAUTH_CLIENT_ID.is_empty() {
                c.oauth_client_id = DEFAULT_OAUTH_CLIENT_ID.into();
                let _ = save_config(app, &c);
            }
            if c.oauth_client_secret.trim().is_empty() && !DEFAULT_OAUTH_CLIENT_SECRET.is_empty() {
                c.oauth_client_secret = DEFAULT_OAUTH_CLIENT_SECRET.into();
                let _ = save_config(app, &c);
            }
            return c;
        }
    }
    let cfg = AppConfig::default();
    let _ = save_config(app, &cfg);
    cfg
}

pub fn save_config(app: &AppHandle, cfg: &AppConfig) -> Result<(), String> {
    let p = config_path(app);
    let s = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&p, s).map_err(|e| e.to_string())
}

pub fn load_installed(app: &AppHandle) -> HashMap<String, InstalledRecord> {
    let p = installed_path(app);
    if let Ok(s) = fs::read_to_string(&p) {
        if let Ok(m) = serde_json::from_str::<HashMap<String, InstalledRecord>>(&s) {
            return m;
        }
    }
    HashMap::new()
}

pub fn save_installed(
    app: &AppHandle,
    m: &HashMap<String, InstalledRecord>,
) -> Result<(), String> {
    let p = installed_path(app);
    let s = serde_json::to_string_pretty(m).map_err(|e| e.to_string())?;
    fs::write(&p, s).map_err(|e| e.to_string())
}
