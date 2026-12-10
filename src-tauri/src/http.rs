use std::time::Duration;

/// 读取 Windows 系统代理（HKCU Internet Settings），并构建带代理的 reqwest 客户端。
/// 国内网络下浏览器/系统多用代理访问 github.com，程序直连会失败，需复用系统代理。
fn system_proxy() -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
        .ok()?;
    let enabled: u32 = key.get_value("ProxyEnable").unwrap_or(0);
    if enabled == 0 {
        return None;
    }
    let server: String = key.get_value("ProxyServer").ok()?;
    let server = server.trim().to_string();
    if server.is_empty() {
        return None;
    }
    // 形如 "http=127.0.0.1:7897;https=127.0.0.1:7897" 或 "127.0.0.1:7897"
    let chosen = if server.contains('=') {
        let mut https = None;
        let mut http = None;
        for part in server.split(';') {
            let mut kv = part.splitn(2, '=');
            let k = kv.next().unwrap_or("");
            let v = kv.next().unwrap_or("").trim().to_string();
            if v.is_empty() {
                continue;
            }
            if k.eq_ignore_ascii_case("https") {
                https = Some(v);
            } else if k.eq_ignore_ascii_case("http") && http.is_none() {
                http = Some(v);
            }
        }
        https.or(http)?
    } else {
        server
    };
    let chosen = chosen.trim();
    if chosen.starts_with("http://")
        || chosen.starts_with("https://")
        || chosen.starts_with("socks5://")
        || chosen.starts_with("socks5h://")
        || chosen.starts_with("socks4://")
    {
        Some(chosen.to_string())
    } else {
        Some(format!("http://{}", chosen))
    }
}

pub fn build() -> reqwest::Client {
    let mut b = reqwest::Client::builder()
        .user_agent("DevStore/0.1 (+https://github.com/1423926549)")
        .timeout(Duration::from_secs(60))
        .connect_timeout(Duration::from_secs(20));
    if let Some(p) = system_proxy() {
        if let Ok(proxy) = reqwest::Proxy::all(&p) {
            b = b.proxy(proxy);
        }
    }
    b.build().unwrap_or_else(|_| reqwest::Client::new())
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    #[ignore]
    async fn proxy_reaches_github() {
        let c = super::build();
        let r = c.get("https://github.com/login/oauth/access_token").send().await;
        match r {
            Ok(resp) => println!("github reachable, status={}", resp.status()),
            Err(e) => panic!("github NOT reachable through client: {e}"),
        }
    }
}
