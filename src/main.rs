use axum::{
    body::Body,
    extract::{ConnectInfo, Extension, State},
    http::{header, HeaderName, HeaderValue, Request, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use std::{
    env,
    net::{IpAddr, Ipv4Addr, SocketAddr},
};
mod waf;
use waf::{add_security_headers_with_nonce, client_ip, create_csp_nonce, is_honeypot_path, is_suspicious_request, WafState};

mod site;
const PAGE: &str = site::PAGE;
include!(concat!(env!("OUT_DIR"), "/waf_secret.rs"));

#[derive(Clone)]
struct CspNonce(String);

#[derive(Clone)]
struct AppState {
    waf: WafState,
}

#[tokio::main]
async fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let address: SocketAddr = format!("0.0.0.0:{port}")
        .parse()
        .expect("PORT must be a valid TCP port");

    let trust_proxy_headers = env::var("TRUST_PROXY_HEADERS")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let state = AppState {
        waf: WafState::new(trust_proxy_headers),
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/terms", get(terms))
        .route("/assets/aether-icon.webp", get(aether_icon_image))
        .route("/assets/aether-icon.svg", get(aether_icon_svg))
        .route("/healthz", get(health))
        .route("/robots.txt", get(robots))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            waf_middleware,
        ))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("failed to bind server");

    println!("Aether is listening on http://{address}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server stopped unexpectedly");
}

async fn index(Extension(CspNonce(nonce)): Extension<CspNonce>) -> Response {
    let owner = "Nyxieepieee";
    let title = format!("{} · 431TF", owner);
    let description = format!("Personal website, projects and software by {}.", owner);
    let page = PAGE
        .replace("__SOCIAL_TITLE__", &title)
        .replace("__SOCIAL_DESCRIPTION__", &description)
        .replace("__CSP_NONCE__", &nonce);
    let canary = format!(
        "<a hidden aria-hidden=\"true\" tabindex=\"-1\" rel=\"nofollow\" href=\"/__waf/canary/{}\">.</a>",
        nonce
    );
    let page = page.replace("</body>", &format!("{canary}</body>"));
    let mut response = Html(page).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store"),
    );
    response
}

async fn aether_icon_svg() -> Response {
    let mut response = Response::new(Body::from(include_str!("../static/aether-icon.svg")));
    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("image/svg+xml"));
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400, immutable"));
    response
}

async fn aether_icon_image() -> Response {
    let mut response = Response::new(Body::from(include_bytes!("../static/aether-icon.webp").to_vec()));
    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("image/webp"));
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400, immutable"));
    response
}

async fn health() -> &'static str {
    "ok"
}

async fn robots() -> &'static str {
    "User-agent: *\nDisallow: /\n\nUser-agent: GPTBot\nDisallow: /\n\nUser-agent: OAI-SearchBot\nDisallow: /\n\nUser-agent: ClaudeBot\nDisallow: /\n\nUser-agent: Google-Extended\nDisallow: /\n\nUser-agent: CCBot\nDisallow: /\n\nUser-agent: Bytespider\nDisallow: /\n\nUser-agent: PerplexityBot\nDisallow: /\n\nUser-agent: Applebot-Extended\nDisallow: /\n\nUser-agent: OpenGraph.io\nAllow: /\n\nUser-agent: Discordbot\nAllow: /\n\nUser-agent: Twitterbot\nAllow: /\n"
}

async fn terms() -> Response {
    let page = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="robots" content="noindex,nofollow">
<meta name="theme-color" content="#090909">
<title>Terms of Use · 431TF</title>
<style>
:root{color-scheme:dark}
*{box-sizing:border-box}
body{margin:0;min-height:100vh;background:#090909;color:#eee;font:16px/1.7 system-ui,sans-serif}
main{width:min(720px,calc(100% - 40px));margin:0 auto;padding:64px 0}
a{color:#b8b8ff;text-decoration:none}
h1{font-size:clamp(30px,6vw,48px);line-height:1.1;margin:0 0 12px}
h2{font-size:19px;margin:30px 0 8px}
p{color:#aaa;margin:8px 0}
small{color:#777}
</style>
</head>
<body>
<main>
<a href="/">← 431TF</a>
<h1>Terms of Use</h1>
<small>Effective January 1, 2027</small>
<p>431TF is a personal website and portfolio. By accessing it, you agree to use it lawfully and without interfering with the service or other visitors.</p>
<h2>Automated access and extraction</h2>
<p>Unless you have prior written permission, you may not use bots, scripts, crawlers, browser automation, scraping tools, or other automated systems to copy, harvest, index, mirror, bulk-download, or extract the site's content or data.</p>
<p>This restriction does not grant permission to bypass access controls, rate limits, verification checks, or other technical protections. Social link-preview services may retrieve the limited metadata and preview image provided for that purpose.</p>
<h2>Content and ownership</h2>
<p>Site content is provided for personal viewing. No licence to reproduce, redistribute, train datasets on, or commercially exploit content is granted by access to the site.</p>
<h2>Availability and contact</h2>
<p>The site may limit, challenge, or deny requests to protect availability and security. Permission requests can be directed through the site's published contact channels.</p>
<p><a href="/">Return to 431TF</a></p>
</main>
</body>
</html>"##;
    let mut response = Html(page).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store, max-age=0"),
    );
    response.headers_mut().insert(
        HeaderName::from_static("x-robots-tag"),
        HeaderValue::from_static("noindex, nofollow, noarchive"),
    );
    response
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "Not found")
}

async fn waf_middleware(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let remote_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let ip = client_ip(&req, remote_ip, state.waf.trust_proxy_headers);
    let path = req.uri().path().to_owned();
    let query = req.uri().query().map(str::to_owned);
    let nonce = create_csp_nonce(WAF_SECRET);
    req.extensions_mut().insert(CspNonce(nonce.clone()));

    let rejection = if is_suspicious_request(&path, query.as_deref(), req.headers()) {
        Some((StatusCode::NOT_FOUND, "Not found", None))
    } else if !matches!(req.method().as_str(), "GET" | "HEAD") {
        Some((StatusCode::METHOD_NOT_ALLOWED, "Method not allowed", Some("GET, HEAD")))
    } else if req.headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .is_some_and(|length| length > 16_384)
    {
        Some((StatusCode::PAYLOAD_TOO_LARGE, "Request too large", None))
    } else if !state.waf.allow_request(ip, &path) {
        Some((StatusCode::TOO_MANY_REQUESTS, "Too many requests", None))
    } else {
        None
    };

    let mut response = match rejection {
        Some((status, message, allow)) => {
            if is_honeypot_path(&path) {
                eprintln!("{}", serde_json::json!({"component":"aether_waf","event":"honeypot_trigger","path":path}));
            }
            let mut response = (status, message).into_response();
            if let Some(methods) = allow {
                response.headers_mut().insert(header::ALLOW, HeaderValue::from_static(methods));
            }
            if status == StatusCode::TOO_MANY_REQUESTS {
                response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
            }
            response
        }
        None => next.run(req).await,
    };

    add_security_headers_with_nonce(&mut response, &nonce);
    response
}
