use axum::{
    body::Body,
    http::{header, Request, Response},
};
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const WINDOW: Duration = Duration::from_secs(60);
const MAX_REQUESTS_PER_WINDOW: u16 = 120;

#[derive(Clone)]
pub struct WafState {
    buckets: Arc<Mutex<HashMap<IpAddr, Bucket>>>,
    pub trust_proxy_headers: bool,
}

struct Bucket {
    started: Instant,
    requests: u16,
}

impl WafState {
    pub fn new(trust_proxy_headers: bool) -> Self {
        Self {
            buckets: Arc::new(Mutex::new(HashMap::new())),
            trust_proxy_headers,
        }
    }

    pub fn allow_request(&self, ip: IpAddr) -> bool {
        let mut buckets = self.buckets.lock().unwrap_or_else(|error| error.into_inner());

        if buckets.len() > 4096 {
            buckets.retain(|_, bucket| bucket.started.elapsed() < Duration::from_secs(300));
        }

        let bucket = buckets.entry(ip).or_insert_with(|| Bucket {
            started: Instant::now(),
            requests: 0,
        });

        if bucket.started.elapsed() >= WINDOW {
            bucket.started = Instant::now();
            bucket.requests = 0;
        }

        bucket.requests = bucket.requests.saturating_add(1);
        bucket.requests <= MAX_REQUESTS_PER_WINDOW
    }
}

pub fn client_ip<B>(request: &Request<B>, remote_ip: IpAddr, trust_proxy_headers: bool) -> IpAddr {
    if !trust_proxy_headers {
        return remote_ip;
    }

    if let Some(ip) = request
        .headers()
        .get("cf-connecting-ip")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<IpAddr>().ok())
    {
        return ip;
    }

    request
        .headers()
        .get(header::X_FORWARDED_FOR)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .and_then(|value| value.trim().parse::<IpAddr>().ok())
        .unwrap_or(remote_ip)
}

pub fn is_suspicious_path(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    const BLOCKED: [&str; 12] = [
        "../",
        "%2e%2e",
        "/.git",
        "/.env",
        "/wp-admin",
        "/wp-login.php",
        "/phpmyadmin",
        "/phpunit",
        "/cgi-bin",
        "/etc/passwd",
        "/server-status",
        "/actuator",
    ];

    BLOCKED.iter().any(|pattern| path.contains(pattern))
}

pub fn add_security_headers<B>(response: &mut Response<B>) {
    let headers = response.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        "nosniff".parse().expect("valid header"),
    );
    headers.insert(
        header::X_FRAME_OPTIONS,
        "DENY".parse().expect("valid header"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        "strict-origin-when-cross-origin".parse().expect("valid header"),
    );
    headers.insert(
        header::PERMISSIONS_POLICY,
        "camera=(), microphone=(), geolocation=()"
            .parse()
            .expect("valid header"),
    );
    headers.insert(
        header::STRICT_TRANSPORT_SECURITY,
        "max-age=31536000; includeSubDomains"
            .parse()
            .expect("valid header"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; form-action 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com data:; img-src 'self' data: https://cdn.discordapp.com https://media.discordapp.net https://i.scdn.co; connect-src 'self' wss://api.lanyard.rest https://api.lanyard.rest; upgrade-insecure-requests"
            .parse()
            .expect("valid header"),
    );
    headers.insert(
        header::CACHE_CONTROL,
        "no-store".parse().expect("valid header"),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};

    #[test]
    fn blocks_common_scanner_paths() {
        assert!(is_suspicious_path("/.git/config"));
        assert!(is_suspicious_path("/wp-admin/setup.php"));
        assert!(is_suspicious_path("/anything/%2e%2e/etc/passwd"));
    }

    #[test]
    fn allows_normal_site_paths() {
        assert!(!is_suspicious_path("/"));
        assert!(!is_suspicious_path("/healthz"));
        assert!(!is_suspicious_path("/projects"));
    }

    #[test]
    fn enforces_request_window() {
        let state = WafState::new(false);
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        for _ in 0..MAX_REQUESTS_PER_WINDOW {
            assert!(state.allow_request(ip));
        }
        assert!(!state.allow_request(ip));
    }

    #[test]
    fn does_not_trust_forwarded_headers_by_default() {
        let request = Request::builder()
            .header("x-forwarded-for", "203.0.113.5")
            .body(Body::empty())
            .unwrap();
        let remote = IpAddr::V4(Ipv4Addr::LOCALHOST);
        assert_eq!(client_ip(&request, remote, false), remote);
    }
}
