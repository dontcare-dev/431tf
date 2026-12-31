use axum::http::{HeaderMap, HeaderName, HeaderValue, Request, Response};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr},
    sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type HmacSha256 = Hmac<Sha256>;
const WINDOW: Duration = Duration::from_secs(60);
const COOKIE_LIFETIME: u64 = 5 * 60;
const CHALLENGE_LIFETIME: u64 = 5 * 60;
const MAX_BUCKETS: usize = 16_384;
static CHALLENGE_NONCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
pub struct WafState {
    buckets: Arc<Mutex<HashMap<(IpAddr, &'static str), Bucket>>>,
    pub trust_proxy_headers: bool,
}
struct Bucket { minute_started: Instant, minute_requests: u16, burst_started: Instant, burst_requests: u16 }

impl WafState {
    pub fn new(trust_proxy_headers: bool) -> Self {
        Self { buckets: Arc::new(Mutex::new(HashMap::new())), trust_proxy_headers }
    }

    pub fn allow_request(&self, ip: IpAddr, path: &str) -> bool {
        let (group, minute_limit, burst_limit) = if path == "/_gate/verify" { ("verify", 5, 2) }
            else if path.starts_with("/api/") { ("api", 12, 3) }
            else if path.starts_with("/assets/") { ("assets", 180, 24) }
            else { ("page", 30, 6) };

        let mut buckets = self.buckets.lock().unwrap_or_else(|error| error.into_inner());
        if !buckets.contains_key(&(ip, group)) && buckets.len() >= MAX_BUCKETS {
            buckets.retain(|_, bucket| bucket.minute_started.elapsed() < Duration::from_secs(300));
            if buckets.len() >= MAX_BUCKETS { return false; }
        }
        let bucket = buckets.entry((ip, group)).or_insert_with(|| Bucket {
            minute_started: Instant::now(), minute_requests: 0,
            burst_started: Instant::now(), burst_requests: 0,
        });
        if bucket.minute_started.elapsed() >= WINDOW {
            bucket.minute_started = Instant::now();
            bucket.minute_requests = 0;
        }
        if bucket.burst_started.elapsed() >= Duration::from_secs(10) {
            bucket.burst_started = Instant::now();
            bucket.burst_requests = 0;
        }
        bucket.minute_requests = bucket.minute_requests.saturating_add(1);
        bucket.burst_requests = bucket.burst_requests.saturating_add(1);
        bucket.minute_requests <= minute_limit && bucket.burst_requests <= burst_limit
    }
}

pub fn client_ip<B>(request: &Request<B>, remote_ip: IpAddr, trust_proxy_headers: bool) -> IpAddr {
    client_ip_from_headers(request.headers(), remote_ip, trust_proxy_headers)
}

pub fn client_ip_from_headers(headers: &HeaderMap, remote_ip: IpAddr, trust_proxy_headers: bool) -> IpAddr {
    if !trust_proxy_headers { return remote_ip; }
    if let Some(ip) = headers.get("x-vercel-forwarded-for").and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next()).and_then(|v| v.trim().parse::<IpAddr>().ok()) {
        return ip;
    }
    remote_ip
}

pub fn is_protected_path(path: &str) -> bool {
    path == "/" || path.starts_with("/api/") || path.starts_with("/assets/")
}

pub fn is_preview_crawler(user_agent: &str) -> bool {
    let ua = user_agent.to_ascii_lowercase();
    const PREVIEW_CRAWLERS: &[&str] = &[
        "discordbot", "twitterbot", "facebookexternalhit", "facebot",
        "linkedinbot", "slackbot", "telegrambot", "whatsapp",
        "pinterest", "embedly", "skypeuripreview",
    ];
    PREVIEW_CRAWLERS.iter().any(|crawler| ua.contains(crawler))
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn percent_decode_once(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex_nibble(bytes[index + 1]), hex_nibble(bytes[index + 2])) {
                output.push((high << 4) | low);
                index += 3;
                continue;
            }
        }
        output.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

pub fn is_suspicious_request(path: &str, query: Option<&str>, headers: &HeaderMap) -> bool {
    if path.len() > 2048 || is_suspicious_path(path) { return true; }
    if let Some(query) = query {
        if query.len() > 2048 { return true; }
        let decoded = percent_decode_once(&percent_decode_once(query)).to_ascii_lowercase();
        const QUERY_ATTACKS: &[&str] = &[
            "<script", "</script", "javascript:", "data:text/html", "union select",
            "information_schema", "sleep(", "benchmark(", "load_file(", "into outfile",
            "or 1=1", "and 1=1", "../", "%00", "base64_decode",
            "php://", "file://", "expect://", "cmd.exe", "/bin/sh", "powershell -",
            "pg_sleep(", "xp_cmdshell", "<iframe", "onerror=", "document.cookie",
            "union/**/select", ";/bin/", "curl ", "wget ",
        ];
        if QUERY_ATTACKS.iter().any(|pattern| decoded.contains(pattern)) { return true; }
    }
    let Some(host) = headers.get("host").and_then(|value| value.to_str().ok()) else { return true; };
    if host.is_empty() || host.len() > 255 || host.bytes().any(|byte| byte <= 0x20 || byte == 0x7f) {
        return true;
    }
    let Some(user_agent) = headers.get("user-agent").and_then(|value| value.to_str().ok()) else {
        return true;
    };
    if user_agent.len() > 512 || user_agent.bytes().any(|byte| byte < 0x20 && byte != b'\t') {
        return true;
    }
    let ua = user_agent.to_ascii_lowercase();
    const SCANNERS: &[&str] = &[
        "sqlmap", "nikto", "masscan", "zgrab", "nmap", "nessus", "acunetix",
        "dirbuster", "gobuster", "ffuf", "nuclei", "wpscan", "whatweb", "arachni",
        "dirsearch", "feroxbuster", "burpsuite", "zaproxy", "httpx",
    ];
    SCANNERS.iter().any(|scanner| ua.contains(scanner))
}

pub fn is_suspicious_path(path: &str) -> bool {
    let mut normalized = path.to_owned();
    for _ in 0..6 {
        let decoded = percent_decode_once(&normalized);
        if decoded == normalized { break; }
        normalized = decoded;
    }
    let normalized = normalized.replace('\\', "/").to_ascii_lowercase();
    if normalized.bytes().any(|byte| byte == 0 || byte < 0x20 || byte == 0x7f) { return true; }
    if normalized.split('/').any(|part| part == ".." || part == ".") { return true; }
    const BLOCKED: &[&str] = &[
        "/.git", "/.env", "/.svn", "/.hg", "/.aws", "/.ssh", "/.docker", "/.kube",
        "/.ds_store", "/.well-known/security.txt", "/wp-admin", "/wp-login.php",
        "/xmlrpc.php", "/phpmyadmin", "/phpunit", "/cgi-bin", "/etc/passwd",
        "/server-status", "/actuator", "/vendor/phpunit", "/config.php",
        "/backup", "/dump.sql", "/database.sql", "/web.config", "/id_rsa",
        "/graphql", "/swagger", "/openapi.json", "/jenkins", "/solr",
        "/console", "/debug", "/telescope", "/.idea", "/.vscode",
    ];
    BLOCKED.iter().any(|pattern| normalized.contains(pattern))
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
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_nanos();
    let sequence = CHALLENGE_NONCE.fetch_add(1, Ordering::Relaxed);
    let nonce = nanos ^ u128::from(sequence);
    let payload = format!("{}|{}|{}|{:x}", issued, ip, ua_hash(ua), nonce);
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
    let (Some(issued), Some(bound_ip), Some(bound_ua), Some(nonce), None) =
        (fields.next(), fields.next(), fields.next(), fields.next(), fields.next()) else { return false; };
    let Ok(issued) = issued.parse::<u64>() else { return false; };
    if nonce.is_empty() || u128::from_str_radix(nonce, 16).is_err() { return false; }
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
    digest[0] == 0 && (digest[1] & 3) == 0
}

pub fn verify_challenge(secret: &str, token: &str, counter: u64, ip: IpAddr, ua: &str) -> bool {
    counter <= 2_000_000 && verify_token(secret, token, ip, ua) && proof_is_valid(token, counter)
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
    let value = format!("aether_gate={}.{}; Path=/; Max-Age={}; HttpOnly; SameSite=Strict{}",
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
        ("cross-origin-opener-policy", "same-origin-allow-popups"),
        ("x-permitted-cross-domain-policies", "none"),
        ("x-download-options", "noopen"),
        ("strict-transport-security", "max-age=31536000; includeSubDomains"),
        ("content-security-policy", "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; form-action 'self'; script-src 'self' 'unsafe-inline' https://www.youtube.com https://s.ytimg.com; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com data:; img-src 'self' data: https://lastfm.freetls.fastly.net https://lastfm-img2.akamaized.net https://cdn.discordapp.com https://media.discordapp.net https://i.scdn.co https://i.ytimg.com https://cdn.jsdelivr.net; connect-src 'self' https://api.lanyard.rest wss://api.lanyard.rest https://api.open-meteo.com https://github-contributions-api.jogruber.de https://www.youtube.com; frame-src https://www.youtube.com https://www.youtube-nocookie.com; upgrade-insecure-requests"),
        ("x-robots-tag", "noindex, nofollow, noarchive"),
    ];
    for (name, value) in values {
        headers.insert(HeaderName::from_static(name), HeaderValue::from_static(value));
    }
    if !headers.contains_key("cache-control") {
        headers.insert(
            HeaderName::from_static("cache-control"),
            HeaderValue::from_static("private, no-store, max-age=0"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use std::net::{IpAddr, Ipv4Addr};

    #[test]
    fn request_inspector_rejects_payloads_and_scanner_agents() {
        let mut headers = HeaderMap::new();
        headers.insert("host", HeaderValue::from_static("example.com"));
        headers.insert("user-agent", HeaderValue::from_static("Mozilla/5.0"));
        assert!(!is_suspicious_request("/", None, &headers));
        assert!(is_suspicious_request("/", Some("q=%3Cscript%3E"), &headers));
        headers.insert("user-agent", HeaderValue::from_static("sqlmap/1.8"));
        assert!(is_suspicious_request("/", None, &headers));
    }

    #[test]
    fn recognizes_social_preview_crawlers_without_whitelisting_normal_browsers() {
        assert!(is_preview_crawler("Discordbot/2.0"));
        assert!(is_preview_crawler("Twitterbot/1.0"));
        assert!(is_preview_crawler("facebookexternalhit/1.1"));
        assert!(!is_preview_crawler("Mozilla/5.0"));
    }

    #[test]
    fn cache_policy_keeps_explicit_static_asset_caching() {
        let mut response = Response::new(());
        response.headers_mut().insert(
            "cache-control",
            HeaderValue::from_static("public, max-age=31536000, immutable"),
        );
        add_security_headers(&mut response);
        assert_eq!(
            response.headers().get("cache-control").unwrap().to_str().unwrap(),
            "public, max-age=31536000, immutable",
        );
    }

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
        for _ in 0..3 { assert!(state.allow_request(ip, "/api/lastfm")); }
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
    #[test]
    fn blocks_double_encoded_traversal_and_backslash_paths() {
        assert!(is_suspicious_path("/%252e%252e%252fetc/passwd"));
        assert!(is_suspicious_path("/safe/%2e%2e/.env"));
        assert!(is_suspicious_path("/..\\.git/config"));
        assert!(!is_suspicious_path("/assets/study.webp"));
        assert!(!is_suspicious_path("/projects/enhanced"));
    }

    #[test]
    fn challenge_tokens_are_unique_even_within_the_same_second() {
        let secret = "test-secret-long-enough-for-hmac-256!";
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let ua = "test browser";
        let first = create_challenge_token(secret, ip, ua).unwrap();
        let second = create_challenge_token(secret, ip, ua).unwrap();
        assert_ne!(first, second);
    }
}
