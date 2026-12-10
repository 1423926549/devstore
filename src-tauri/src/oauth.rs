use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub const CALLBACK_ADDR: &str = "127.0.0.1:43521";
pub const CALLBACK_URL: &str = "http://127.0.0.1:43521/callback";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResult {
    pub token: String,
    pub login: String,
    pub limit: u64,
    pub remaining: u64,
    pub reset: u64,
}

fn rnd(n: usize) -> Vec<u8> {
    use rand::RngCore;
    let mut v = vec![0u8; n];
    rand::thread_rng().fill_bytes(&mut v);
    v
}

fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn urlencode(s: &str) -> String {
    let mut o = String::new();
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                o.push(b as char)
            }
            _ => o.push_str(&format!("%{:02X}", b)),
        }
    }
    o
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut o: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                o.push(v);
                i += 3;
                continue;
            }
        }
        if b[i] == b'+' {
            o.push(b' ');
        } else {
            o.push(b[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&o).to_string()
}

fn query_param(path: &str, name: &str) -> Option<String> {
    let q = path.splitn(2, '?').nth(1)?;
    for pair in q.split('&') {
        let mut it = pair.splitn(2, '=');
        if it.next() == Some(name) {
            return it.next().map(percent_decode);
        }
    }
    None
}

fn olog(app: &AppHandle, msg: &str) {
    use std::io::Write;
    let p = crate::config::data_dir(app).join("oauth.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{}] {}", ts, msg);
    }
}

fn truncate(s: &str, n: usize) -> String {
    if s.len() <= n {
        s.to_string()
    } else {
        format!("{}…", &s[..n.min(s.len())])
    }
}

async fn exchange(
    app: &AppHandle,
    client_id: &str,
    client_secret: &str,
    code: &str,
    verifier: &str,
) -> Result<String, String> {
    let resp = reqwest::Client::builder()
        .user_agent("DevStore/0.1")
        .build()
        .map_err(|e| e.to_string())?
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .form(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("code", code),
            ("redirect_uri", CALLBACK_URL),
            ("code_verifier", verifier),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await;
    let resp = match resp {
        Ok(r) => r,
        Err(e) => {
            let m = format!("网络错误: {e}");
            olog(app, &m);
            return Err(m);
        }
    };
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    olog(app, &format!("exchange status={} body_len={}", status, text.len()));
    let v: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            olog(app, &format!("exchange parse err: {e} body={}", truncate(&text, 400)));
            return Err(format!("解析 token 失败: {e} ({})", truncate(&text, 200)));
        }
    };
    if let Some(err) = v["error"].as_str() {
        let desc = v["error_description"].as_str().unwrap_or("");
        olog(app, &format!("exchange error={} desc={}", err, desc));
        return Err(format!("授权失败: {err} {desc}"));
    }
    match v["access_token"].as_str() {
        Some(t) => {
            olog(app, &format!("exchange OK token_len={}", t.len()));
            Ok(t.to_string())
        }
        None => {
            olog(app, &format!("no access_token body={}", truncate(&text, 400)));
            Err("未获取到 access_token".into())
        }
    }
}

fn open_in_browser(url: &str) -> Result<(), String> {
    webbrowser::open(url)
        .map(|_| ())
        .map_err(|e| format!("打开浏览器失败: {e}"))
}

async fn accept_code(listener: &TcpListener, state: &str) -> Result<String, String> {
    loop {
        let (mut sock, _) = listener.accept().await.map_err(|e| e.to_string())?;
        let mut buf = [0u8; 8192];
        let n = sock.read(&mut buf).await.unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]);
        let path = req
            .lines()
            .next()
            .unwrap_or("")
            .split_whitespace()
            .nth(1)
            .unwrap_or("")
            .to_string();
        if let Some(code) = query_param(&path, "code") {
            let st = query_param(&path, "state").unwrap_or_default();
            let body = "<!doctype html><html><head><meta charset='utf-8'><title>DevStore</title></head>\
<body style='font-family:Segoe UI,sans-serif;text-align:center;padding:64px;color:#101322'>\
<div style='font-size:44px'>✅</div><h2>已收到 GitHub 授权</h2>\
<p style='color:#6b7183'>正在完成登录，请回到 DevStore 查看。可以关闭本页面。</p>\
<script>setTimeout(function(){try{window.close()}catch(e){}},800)</script>\
</body></html>";
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.as_bytes().len(),
                body
            );
            let _ = sock.write_all(resp.as_bytes()).await;
            let _ = sock.flush().await;
            if st != state {
                return Err("state 校验失败，请重试".into());
            }
            return Ok(code);
        }
        let _ = sock
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await;
    }
}

/// 完整 PKCE 授权流程：应用内窗口打开 GitHub 授权页 → 本地回环接收 code → 用 PKCE 换 token。
pub async fn login_pkce(
    app: &AppHandle,
    client_id: &str,
    client_secret: &str,
) -> Result<LoginResult, String> {
    if client_id.trim().is_empty() || client_secret.trim().is_empty() {
        return Err("请先在设置里填写 GitHub OAuth App 的 Client ID 和 Client Secret（回调设为 http://127.0.0.1:43521/callback）".into());
    }
    let verifier = b64(&rnd(32));
    let digest = Sha256::digest(verifier.as_bytes());
    let challenge = b64(&digest);
    let state = b64(&rnd(16));

    let listener = TcpListener::bind(CALLBACK_ADDR)
        .await
        .map_err(|e| format!("本地回调端口 43521 被占用或不可用: {e}"))?;

    let auth_url = format!(
        "https://github.com/login/oauth/authorize?client_id={}&redirect_uri={}&scope={}&state={}&code_challenge={}&code_challenge_method=S256",
        urlencode(client_id.trim()),
        urlencode(CALLBACK_URL),
        urlencode("read:user public_repo"),
        urlencode(&state),
        urlencode(&challenge),
    );

    // 用系统默认浏览器打开授权页：复用浏览器里已登录的 GitHub 会话
    olog(
        app,
        &format!(
            "login start client_id_len={} secret_len={} redirect={} auth_url={}",
            client_id.trim().len(),
            client_secret.trim().len(),
            CALLBACK_URL,
            auth_url
        ),
    );
    open_in_browser(&auth_url)?;

    let result = tokio::time::timeout(Duration::from_secs(300), accept_code(&listener, &state)).await;
    let code = match result {
        Ok(r) => r?,
        Err(_) => {
            olog(app, "accept timeout");
            return Err("登录超时，请重试".into());
        }
    };
    olog(app, &format!("got code len={}", code.len()));

    let token = exchange(app, client_id.trim(), client_secret.trim(), &code, &verifier).await?;

    // 取用户信息失败不影响登录（token 已拿到）
    let (login, limit, remaining, reset) = match crate::github::auth_status(&token).await {
        Ok(v) => v,
        Err(e) => {
            olog(app, &format!("auth_status err: {e}"));
            (String::from("已登录"), 5000, 0, 0)
        }
    };
    olog(app, "login done");

    // 授权完成后把应用主窗口切回前台
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }

    Ok(LoginResult {
        token,
        login,
        limit,
        remaining,
        reset,
    })
}
