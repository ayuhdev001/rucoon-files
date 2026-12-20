//! One-click OAuth2 (authorization code + PKCE) for OneDrive, Google Drive and
//! Dropbox. Tokens never leave the machine: the refresh token is written to
//! `~/.config/rustyfm/tokens.json` with mode 0600, and the app only uses it to
//! talk to the provider. No third-party server is involved.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub struct Provider {
    pub key: &'static str,
    pub label: &'static str,
    pub auth_url: &'static str,
    pub token_url: &'static str,
    pub scope: &'static str,
    pub needs_secret: bool,
}

pub const PROVIDERS: [Provider; 3] = [
    Provider {
        key: "microsoft",
        label: "OneDrive",
        auth_url: "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize",
        token_url: "https://login.microsoftonline.com/consumers/oauth2/v2.0/token",
        scope: "Files.ReadWrite.All offline_access User.Read",
        needs_secret: false,
    },
    Provider {
        key: "google",
        label: "Google Drive",
        auth_url: "https://accounts.google.com/o/oauth2/v2/auth",
        token_url: "https://oauth2.googleapis.com/token",
        scope: "https://www.googleapis.com/auth/drive",
        needs_secret: true,
    },
    Provider {
        key: "dropbox",
        label: "Dropbox",
        auth_url: "https://www.dropbox.com/oauth2/authorize",
        token_url: "https://api.dropboxapi.com/oauth2/token",
        scope: "files.content.read files.content.write account_info.read",
        needs_secret: false,
    },
];

const REDIRECT_PORT: u16 = 53682;

fn config_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    home.join(".config").join("rustyfm")
}

fn creds_path() -> PathBuf {
    config_dir().join("oauth.json")
}

fn tokens_path() -> PathBuf {
    config_dir().join("tokens.json")
}

fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn random_string(n: usize) -> String {
    use rand::Rng;
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    let mut rng = rand::thread_rng();
    (0..n)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

fn urlenc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn urldec(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn query_param(request: &str, name: &str) -> Option<String> {
    let first = request.lines().next()?;
    let path = first.split_whitespace().nth(1)?;
    let query = path.split('?').nth(1)?;
    for pair in query.split('&') {
        let mut it = pair.splitn(2, '=');
        let k = it.next()?;
        if k == name {
            return Some(urldec(it.next().unwrap_or("")));
        }
    }
    None
}

/// Reads client id / secret from `~/.config/rustyfm/oauth.json`, then env vars.
pub fn client_creds(key: &str) -> (String, String) {
    if let Ok(s) = std::fs::read_to_string(creds_path()) {
        if let Ok(v) = serde_json::from_str::<Value>(&s) {
            let id = v[key]["client_id"].as_str().unwrap_or("").to_string();
            let secret = v[key]["client_secret"].as_str().unwrap_or("").to_string();
            if !id.is_empty() {
                return (id, secret);
            }
        }
    }
    let env = format!("RUSTYFM_{}_CLIENT_ID", key.to_uppercase());
    let secret_env = format!("RUSTYFM_{}_CLIENT_SECRET", key.to_uppercase());
    (
        std::env::var(env).unwrap_or_default(),
        std::env::var(secret_env).unwrap_or_default(),
    )
}

pub fn save_creds(key: &str, client_id: &str, client_secret: &str) -> Result<(), String> {
    std::fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
    let mut root: Value = std::fs::read_to_string(creds_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    root[key] = serde_json::json!({ "client_id": client_id, "client_secret": client_secret });
    let text = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    std::fs::write(creds_path(), text).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(creds_path(), std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn has_token(key: &str) -> bool {
    token_for(key).map(|t| !t.is_empty()).unwrap_or(false)
}

pub fn token_for(key: &str) -> Option<String> {
    let s = std::fs::read_to_string(tokens_path()).ok()?;
    let v: Value = serde_json::from_str(&s).ok()?;
    v[key].as_str().map(|t| t.to_string())
}

fn store_token(key: &str, refresh: &str) -> Result<(), String> {
    std::fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
    let mut root: Value = std::fs::read_to_string(tokens_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    root[key] = Value::String(refresh.to_string());
    let text = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    std::fs::write(tokens_path(), text).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(tokens_path(), std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn logout(key: &str) {
    if let Ok(s) = std::fs::read_to_string(tokens_path()) {
        if let Ok(mut v) = serde_json::from_str::<Value>(&s) {
            if let Some(obj) = v.as_object_mut() {
                obj.remove(key);
            }
            let _ = std::fs::write(tokens_path(), serde_json::to_string_pretty(&v).unwrap_or_default());
        }
    }
}

fn open_browser(url: &str) {
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn wait_for_code(state: &str) -> Result<String, String> {
    let listener = TcpListener::bind(("127.0.0.1", REDIRECT_PORT))
        .map_err(|e| format!("port {} busy ({}) - close the other browser tab", REDIRECT_PORT, e))?;
    listener.set_nonblocking(true).ok();
    let start = Instant::now();
    loop {
        if start.elapsed() > Duration::from_secs(300) {
            return Err("login timed out - did you press Allow in the browser?".into());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let body = "<!doctype html><meta charset=utf-8><body style=\"font-family:system-ui;padding:48px;background:#f6f6f8\"><h2>RustyFM</h2><p>Login ho gaya. Ye tab band kar sakte ho.</p></body>";
                let _ = stream.write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                    .as_bytes(),
                );
                let _ = stream.flush();
                if let Some(err) = query_param(&req, "error") {
                    return Err(format!("provider refused: {}", err));
                }
                if let Some(code) = query_param(&req, "code") {
                    if let Some(st) = query_param(&req, "state") {
                        if st != state {
                            return Err("state mismatch - request rejected".into());
                        }
                    }
                    return Ok(code);
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Opens the browser, waits for the redirect, exchanges the code, stores the
/// refresh token and returns it.
pub fn login(p: &Provider) -> Result<String, String> {
    let (client_id, client_secret) = client_creds(p.key);
    if client_id.is_empty() {
        return Err(format!(
            "{} has no client ID - see docs/REGISTER_APPS.md",
            p.label
        ));
    }
    let verifier = random_string(64);
    let challenge = b64url(Sha256::digest(verifier.as_bytes()).as_slice());
    let state = random_string(24);
    let redirect = format!("http://127.0.0.1:{}/callback", REDIRECT_PORT);

    let mut auth = format!(
        "{}?client_id={}&response_type=code&redirect_uri={}&scope={}&state={}&code_challenge={}&code_challenge_method=S256",
        p.auth_url,
        urlenc(&client_id),
        urlenc(&redirect),
        urlenc(p.scope),
        state,
        challenge
    );
    if p.key == "dropbox" {
        auth.push_str("&token_access_type=offline");
    }
    open_browser(&auth);

    let code = wait_for_code(&state)?;

    let mut form: Vec<(&str, String)> = vec![
        ("client_id", client_id),
        ("grant_type", "authorization_code".to_string()),
        ("code", code),
        ("redirect_uri", redirect),
        ("code_verifier", verifier),
    ];
    if !client_secret.is_empty() {
        form.push(("client_secret", client_secret));
    }

    let pairs: Vec<(&str, &str)> = form.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let resp = ureq::post(p.token_url)
        .send_form(&pairs)
        .map_err(|e| format!("token exchange failed: {}", e))?;
    let v: Value = resp
        .into_json()
        .map_err(|e| format!("could not parse the token response: {}", e))?;
    let refresh = v["refresh_token"].as_str().unwrap_or("").to_string();
    if refresh.is_empty() {
        return Err(format!("no refresh token received: {}", v));
    }
    store_token(p.key, &refresh)?;
    Ok(refresh)
}
