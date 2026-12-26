use axum::http::{HeaderMap, HeaderName, HeaderValue, Request, Response};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr},
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type HmacSha256 = Hmac<Sha256>;
const WINDOW: Duration = Duration::from_secs(60);
const COOKIE_LIFETIME: u64 = 10 * 60;
const CHALLENGE_LIFETIME: u64 = 5 * 60;
const MAX_BUCKETS: usize = 16_384;

#[derive(Clone)]
pub struct WafState {
    buckets: Arc<Mutex<HashMap<(IpAddr, &'static str), Bucket>>>,
    pub trust_proxy_headers: bool,
}
struct Bucket { started: Instant, requests: u16 }

impl WafState {
    pub fn new(trust_proxy_headers: bool) -> Self {
        Self { buckets: Arc::new(Mutex::new(HashMap::new())), trust_proxy_headers }
    }

    pub fn allow_request(&self, ip: IpAddr, path: &str) -> bool {
        let (group, limit) = if path == "/_gate/verify" { ("verify", 5) }
            else if path.starts_with("/api/") { ("api", 5) }
            else if path.starts_with("/assets/") { ("assets", 40) }
            else { ("page", 10) };

        let mut buckets = self.buckets.lock().unwrap_or_else(|error| error.into_inner());
        if !buckets.contains_key(&(ip, group)) && buckets.len() >= MAX_BUCKETS {
            buckets.retain(|_, bucket| bucket.started.elapsed() < Duration::from_secs(300));
            if buckets.len() >= MAX_BUCKETS { return false; }
        }
        let bucket = buckets.entry((ip, group)).or_insert_with(|| Bucket {
            started: Instant::now(), requests: 0,
        });
        if bucket.started.elapsed() >= WINDOW {
            bucket.started = Instant::now();
            bucket.requests = 0;
        }
        bucket.requests = bucket.requests.saturating_add(1);
        bucket.requests <= limit
    }
}

pub fn client_ip<B>(request: &Request<B>, remote_ip: IpAddr, trust_proxy_headers: bool) -> IpAddr {
    client_ip_from_headers(request.headers(), remote_ip, trust_proxy_headers)
}

pub fn client_ip_from_headers(headers: &HeaderMap, remote_ip: IpAddr, trust_proxy_headers: bool) -> IpAddr {
    if !trust_proxy_headers { return remote_ip; }
    for name in ["x-vercel-forwarded-for", "x-real-ip", "x-forwarded-for"] {
        if let Some(ip) = headers.get(name).and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(',').next()).and_then(|v| v.trim().parse::<IpAddr>().ok()) {
            return ip;
        }
    }
    remote_ip
}

pub fn is_protected_path(path: &str) -> bool {
    path == "/" || path.starts_with("/api/") || path.starts_with("/assets/")
}

pub fn is_suspicious_path(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    const BLOCKED: [&str; 27] = [
        "../", "%2e%2e", "/.git", "/.env", "/wp-admin", "/wp-login.php",
        "/phpmyadmin", "/phpunit", "/cgi-bin", "/etc/passwd", "/server-status",
        "/actuator", "/vendor/phpunit", "/.well-known/security.txt", "/config.php",
        "/backup", "/dump.sql", "/database.sql", "/.svn", "/.hg", "/.DS_Store",
        "/web.config", "/id_rsa", "/.aws", "/graphql", "/swagger", "/openapi.json",
    ];
    BLOCKED.iter().any(|pattern| path.contains(pattern))
}

fn now_seconds() -> Option<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|v| v.as_secs())
}
fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 15) as usize] as char);
    }
    out
}
fn decode_hex(value: &str) -> Result<Vec<u8>, ()> {
    if value.len() % 2 != 0 { return Err(()); }
    let mut out = Vec::with_capacity(value.len() / 2);
    for pair in value.as_bytes().chunks_exact(2) {
        let hi = (pair[0] as char).to_digit(16).ok_or(())?;
        let lo = (pair[1] as char).to_digit(16).ok_or(())?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}
fn ua_hash(ua: &str) -> String { hex_encode(&Sha256::digest(ua.as_bytes())) }
fn signing_key(secret: &str) -> Option<HmacSha256> {
    if secret.as_bytes().len() < 32 { return None; }
    HmacSha256::new_from_slice(secret.as_bytes()).ok()
}

pub fn create_challenge_token(secret: &str, ip: IpAddr, ua: &str) -> Option<String> {
    let issued = now_seconds()?;
    let payload = format!("{}|{}|{}", issued, ip, ua_hash(ua));
    let encoded = URL_SAFE_NO_PAD.encode(payload.as_bytes());
    let mut mac = signing_key(secret)?;
    mac.update(encoded.as_bytes());
    Some(format!("{}.{}", encoded, hex_encode(&mac.finalize().into_bytes())))
}

fn verify_token(secret: &str, token: &str, ip: IpAddr, ua: &str) -> bool {
    let Some((encoded, signature)) = token.split_once('.') else { return false; };
    let Ok(signature_bytes) = decode_hex(signature) else { return false; };
    let Some(mut mac) = signing_key(secret) else { return false; };
    mac.update(encoded.as_bytes());
    if mac.verify_slice(&signature_bytes).is_err() { return false; }
    let Ok(payload_bytes) = URL_SAFE_NO_PAD.decode(encoded) else { return false; };
    let Ok(payload) = String::from_utf8(payload_bytes) else { return false; };
    let mut fields = payload.split('|');
    let (Some(issued), Some(bound_ip), Some(bound_ua), None) =
        (fields.next(), fields.next(), fields.next(), fields.next()) else { return false; };
    let Ok(issued) = issued.parse::<u64>() else { return false; };
    let Some(now) = now_seconds() else { return false; };
    issued <= now + 30 && now.saturating_sub(issued) <= CHALLENGE_LIFETIME
        && bound_ip == ip.to_string() && bound_ua == ua_hash(ua)
}

pub fn proof_is_valid(token: &str, counter: u64) -> bool {
    let mut hash = Sha256::new();
    hash.update(token.as_bytes());
    hash.update(b":");
    hash.update(counter.to_string().as_bytes());
    let digest = hash.finalize();
    digest[0] == 0 && digest[1] == 0 && (digest[2] & 15) == 0
}

pub fn verify_challenge(secret: &str, token: &str, counter: u64, ip: IpAddr, ua: &str) -> bool {
    counter <= 15_000_000 && verify_token(secret, token, ip, ua) && proof_is_valid(token, counter)
}

pub fn has_valid_gate_cookie(headers: &HeaderMap, secret: &str, ip: IpAddr, ua: &str) -> bool {
    let Some(cookies) = headers.get(axum::http::header::COOKIE).and_then(|v| v.to_str().ok()) else { return false; };
    let Some(value) = cookies.split(';').map(str::trim).find_map(|v| v.strip_prefix("aether_gate=")) else { return false; };
    let Some((token, counter)) = value.rsplit_once('.') else { return false; };
    let Ok(counter) = counter.parse::<u64>() else { return false; };
    verify_challenge(secret, token, counter, ip, ua)
}

pub fn gate_cookie(token: &str, counter: u64, secure: bool) -> Option<HeaderValue> {
    let suffix = if secure { "; Secure" } else { "" };
    let value = format!("aether_gate={}.{}; Path=/; Max-Age={}; HttpOnly; SameSite=Lax{}",
        token, counter, COOKIE_LIFETIME, suffix);
    HeaderValue::from_str(&value).ok()
}

pub fn local_remote_ip() -> IpAddr { IpAddr::V4(Ipv4Addr::LOCALHOST) }

pub fn add_security_headers<B>(response: &mut Response<B>) {
    let headers = response.headers_mut();
    let values = [
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        ("permissions-policy", "camera=(), microphone=(), geolocation=()"),
        ("cross-origin-resource-policy", "same-origin"),
        ("strict-transport-security", "max-age=31536000; includeSubDomains"),
        ("content-security-policy", "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; form-action 'self'; script-src 'self' 'unsafe-inline' https://www.youtube.com https://s.ytimg.com; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com data:; img-src 'self' data: https://lastfm.freetls.fastly.net https://lastfm-img2.akamaized.net https://cdn.discordapp.com https://media.discordapp.net https://i.scdn.co https://i.ytimg.com https://cdn.jsdelivr.net; connect-src 'self' https://api.lanyard.rest wss://api.lanyard.rest https://api.open-meteo.com https://github-contributions-api.jogruber.de https://www.youtube.com; frame-src https://www.youtube.com https://www.youtube-nocookie.com; upgrade-insecure-requests"),
        ("cache-control", "private, no-store, max-age=0"),
        ("x-robots-tag", "noindex, nofollow, noarchive"),
    ];
    for (name, value) in values {
        headers.insert(HeaderName::from_static(name), HeaderValue::from_static(value));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use std::net::{IpAddr, Ipv4Addr};

    #[test]
    fn protects_content_and_blocks_common_scanners() {
        assert!(is_protected_path("/"));
        assert!(is_protected_path("/api/lastfm"));
        assert!(is_protected_path("/assets/study.webp"));
        assert!(!is_protected_path("/healthz"));
        assert!(is_suspicious_path("/.git/config"));
        assert!(is_suspicious_path("/wp-admin/setup.php"));
    }

    #[test]
    fn separates_route_limits() {
        let state = WafState::new(false);
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        for _ in 0..5 { assert!(state.allow_request(ip, "/api/lastfm")); }
        assert!(!state.allow_request(ip, "/api/lastfm"));
        assert!(state.allow_request(ip, "/"));
    }

    #[test]
    fn ignores_proxy_headers_when_proxy_trust_is_disabled() {
        let req = Request::builder().header("x-forwarded-for", "203.0.113.5")
            .header("x-vercel-forwarded-for", "203.0.113.6").body(Body::empty()).unwrap();
        let remote = IpAddr::V4(Ipv4Addr::LOCALHOST);
        assert_eq!(client_ip(&req, remote, false), remote);
    }

    #[test]
    fn challenge_is_bound_to_ip_and_user_agent() {
        let secret = "test-secret-long-enough-for-hmac-256!";
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let ua = "test browser";
        let token = create_challenge_token(secret, ip, ua).unwrap();
        let counter = (0..=15_000_000).find(|n| proof_is_valid(&token, *n)).unwrap();
        assert!(verify_challenge(secret, &token, counter, ip, ua));
        assert!(!verify_challenge(secret, &token, counter, IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), ua));
        assert!(!verify_challenge(secret, &token, counter, ip, "different browser"));
    }
}
