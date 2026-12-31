use base64::Engine as _;
use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Extension, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, Request, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    extract::Query,
    Json, Router,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::{Mutex, OnceLock}, time::{Duration, Instant}};
use tower::ServiceBuilder;
use vercel_runtime::{axum::VercelLayer, Error};

#[path = "../src/waf.rs"]
mod waf;

use waf::{
    add_security_headers_with_nonce, client_ip, client_ip_from_headers,
    create_challenge_token, create_csp_nonce, gate_cookie, has_valid_gate_cookie,
    is_protected_path, is_suspicious_request, is_preview_crawler, is_honeypot_path, local_remote_ip,
    verify_challenge, WafState,
};

#[path = "../src/site.rs"]
mod site;
const PAGE: &str = site::PAGE;
include!(concat!(env!("OUT_DIR"), "/waf_secret.rs"));

#[derive(Clone)]
struct AppState { waf: WafState }

#[derive(Clone)]
struct CspNonce(String);

#[derive(Deserialize)]
struct VerifyPayload { token: String, counter: u64 }

static OWNER_NAME_CACHE: tokio::sync::OnceCell<String> =
    tokio::sync::OnceCell::const_new();

async fn owner_display_name() -> String {
    OWNER_NAME_CACHE.get_or_init(|| async {
        let resolved = async {
            let client = reqwest::Client::builder()
                .user_agent("431TF social preview")
                .timeout(Duration::from_secs(2))
                .build()
                .ok()?;
            let response = client
                .get("https://api.lanyard.rest/v1/users/1516912322512158875")
                .send()
                .await
                .ok()?;
            if !response.status().is_success() {
                return None;
            }
            let payload = response.json::<serde_json::Value>().await.ok()?;
            let user = payload.get("data")?.get("discord_user")?;
            ["global_name", "display_name", "username"]
                .iter()
                .find_map(|key| user.get(*key).and_then(|value| value.as_str()))
                .map(str::trim)
                .filter(|name| !name.is_empty() && name.len() <= 80)
                .map(str::to_owned)
        }.await;
        resolved.unwrap_or_else(|| "Nyxieepieee".to_owned())
    }).await.clone()
}

fn escape_html_attribute(value: &str) -> String {
    value.chars().fold(String::with_capacity(value.len()), |mut output, ch| {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(ch),
        }
        output
    })
}

async fn index(
    headers: HeaderMap,
    Extension(CspNonce(nonce)): Extension<CspNonce>,
) -> Response {
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    let owner = if is_preview_crawler(&user_agent) {
        owner_display_name().await
    } else {
        "Nyxieepieee".to_owned()
    };
    let title = escape_html_attribute(&format!("{} · 431TF", owner));
    let description = escape_html_attribute(&format!(
        "Personal website, projects and software by {}.",
        owner
    ));
    if is_preview_crawler(&user_agent) {
        let preview = format!(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{title}</title><meta name=\"description\" content=\"{description}\"><meta property=\"og:type\" content=\"website\"><meta property=\"og:site_name\" content=\"431TF\"><meta property=\"og:title\" content=\"{title}\"><meta property=\"og:description\" content=\"{description}\"><meta property=\"og:image\" content=\"https://431tf.vercel.app/assets/share-guitar.webp\"><meta property=\"og:image:width\" content=\"1024\"><meta property=\"og:image:height\" content=\"1536\"><meta name=\"twitter:card\" content=\"summary_large_image\"><meta name=\"twitter:title\" content=\"{title}\"><meta name=\"twitter:description\" content=\"{description}\"><meta name=\"twitter:image\" content=\"https://431tf.vercel.app/assets/share-guitar.webp\"></head><body></body></html>"
        );
        return Html(preview).into_response();
    }
    let page = PAGE
        .replace("__SOCIAL_TITLE__", &title)
        .replace("__SOCIAL_DESCRIPTION__", &description)
        .replace("__CSP_NONCE__", &nonce);
    let canary = format!(
        "<a hidden aria-hidden=\"true\" tabindex=\"-1\" rel=\"nofollow\" href=\"/__waf/canary/{}\">.</a>",
        nonce
    );
    let page = page.replace("</body>", &format!("{canary}</body>"));
    Html(page).into_response()
}

async fn challenge_verify(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<VerifyPayload>,
) -> Response {
    let ip = client_ip_from_headers(&headers, local_remote_ip(), true);
    if state.waf.challenge_is_blocked(ip) {
        let mut response = (StatusCode::TOO_MANY_REQUESTS, "Verification temporarily blocked").into_response();
        response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
        return response;
    }
    let path = "/_gate/verify";
    let user_agent = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()).unwrap_or("");
    let origin_uri = origin.parse::<axum::http::Uri>().ok();
    let origin_authority = origin_uri.as_ref().and_then(|uri| uri.authority()).map(|authority| authority.as_str()).unwrap_or("");
    let origin_scheme = origin_uri.as_ref().and_then(|uri| uri.scheme_str()).unwrap_or("");
    let forwarded_scheme = headers.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).unwrap_or("https");
    let fetch_site = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok()).unwrap_or("");
    if host.is_empty()
        || !host.eq_ignore_ascii_case(origin_authority)
        || !origin_scheme.eq_ignore_ascii_case(forwarded_scheme)
        || fetch_site != "same-origin"
    {
        let blocked = state.waf.record_challenge_failure(ip);
        let status = if blocked { StatusCode::TOO_MANY_REQUESTS } else { StatusCode::FORBIDDEN };
        waf_log("invalid_origin", ip, path, status.as_u16());
        let mut response = (status, "Invalid verification origin").into_response();
        if blocked {
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
        }
        return response;
    }
    if payload.token.is_empty() || payload.token.len() > 512 || user_agent.is_empty() || user_agent.len() > 512 {
        let blocked = state.waf.record_challenge_failure(ip);
        let status = if blocked { StatusCode::TOO_MANY_REQUESTS } else { StatusCode::BAD_REQUEST };
        waf_log("invalid_challenge_shape", ip, path, status.as_u16());
        let mut response = (status, "Invalid verification request").into_response();
        if blocked {
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
        }
        return response;
    }
    let secret = WAF_SECRET;
    if !verify_challenge(secret, &payload.token, payload.counter, ip, user_agent) {
        let blocked = state.waf.record_challenge_failure(ip);
        let status = if blocked { StatusCode::TOO_MANY_REQUESTS } else { StatusCode::FORBIDDEN };
        waf_log("invalid_proof", ip, path, status.as_u16());
        let mut response = (status, "Challenge failed").into_response();
        if blocked {
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
        }
        return response;
    }
    match consume_challenge_once(&payload.token).await {
        Ok(true) => {}
        Ok(false) => {
            let blocked = state.waf.record_challenge_failure(ip);
            let status = if blocked { StatusCode::TOO_MANY_REQUESTS } else { StatusCode::FORBIDDEN };
            waf_log("challenge_replay", ip, path, status.as_u16());
            let mut response = (status, "Challenge expired or already used").into_response();
            if blocked {
                response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
            }
            return response;
        }
        Err(()) => {
            waf_log("replay_store_unavailable", ip, path, StatusCode::SERVICE_UNAVAILABLE.as_u16());
            let mut response = (StatusCode::SERVICE_UNAVAILABLE, "Security service temporarily unavailable").into_response();
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("10"));
            return response;
        }
    }
    state.waf.clear_challenge_failures(ip);
    waf_log("challenge_passed", ip, path, StatusCode::OK.as_u16());
    let secure = headers.get("x-forwarded-proto").and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("https")).unwrap_or(true);
    let mut response = StatusCode::NO_CONTENT.into_response();
    if let Some(cookie) = gate_cookie(&payload.token, payload.counter, secure) {
        response.headers_mut().insert(header::SET_COOKIE, cookie);
    } else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Could not set session").into_response();
    }
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store, max-age=0"));
    response
}

static LOCAL_REPLAY_CACHE: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();

async fn consume_challenge_once(token: &str) -> Result<bool, ()> {
    let digest = Sha256::digest(token.as_bytes());
    let key = format!("{:x}", digest);
    let cache = LOCAL_REPLAY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let Ok(mut entries) = cache.lock() else { return Err(()); };
    entries.retain(|_, expires| *expires > Instant::now());
    if entries.len() >= 8192 || entries.contains_key(&key) { return Ok(false); }
    entries.insert(key, Instant::now() + Duration::from_secs(300));
    Ok(true)
}

fn waf_log(event: &str, ip: std::net::IpAddr, path: &str, status: u16) {
    let digest = Sha256::digest(ip.to_string().as_bytes());
    let ip_tag = digest[..8].iter().map(|byte| format!("{:02x}", byte)).collect::<String>();
    let safe_path = path.chars().take(160).collect::<String>();
    eprintln!("{}", serde_json::json!({"component":"aether_waf","event":event,"client":ip_tag,"path":safe_path,"status":status}));
}
#[derive(Deserialize)]
struct LyricsQuery { track_name: String, artist_name: String }

async fn lyrics(Query(query): Query<LyricsQuery>) -> Response {
    let track = query.track_name.trim();
    let artist = query.artist_name.trim();
    if track.is_empty() || artist.is_empty() || track.len() > 180 || artist.len() > 180 {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error":"Track and artist are required"}))).into_response();
    }
    let client = match reqwest::Client::builder()
        .user_agent("Aether/1.0 (https://431tf.vercel.app)")
        .timeout(Duration::from_secs(10))
        .build() {
        Ok(client) => client,
        Err(_) => return (StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error":"Could not create lyrics client"}))).into_response(),
    };
    let exact = client.get("https://lrclib.net/api/get")
        .query(&[("track_name", track), ("artist_name", artist)])
        .send().await;
    let result = match exact {
        Ok(response) if response.status().is_success() => response.json::<serde_json::Value>().await.ok(),
        Ok(response) if response.status() == StatusCode::NOT_FOUND => None,
        _ => return (StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error":"Lyrics provider is temporarily unavailable"}))).into_response(),
    };
    let data = if let Some(data) = result { Some(data) } else {
        match client.get("https://lrclib.net/api/search")
            .query(&[("track_name", track), ("artist_name", artist)])
            .send().await {
            Ok(response) if response.status().is_success() => response.json::<Vec<serde_json::Value>>().await.ok()
                .and_then(|items| {
                    let norm = |value: &str| value.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>();
                    items.into_iter().find(|item| {
                        item.get("syncedLyrics").and_then(|v| v.as_str()).is_some()
                            && item.get("trackName").and_then(|v| v.as_str()).map(|v| norm(v) == norm(track)).unwrap_or(false)
                            && item.get("artistName").and_then(|v| v.as_str()).map(|v| norm(v).contains(&norm(artist)) || norm(artist).contains(&norm(v))).unwrap_or(false)
                    })
                }),
            _ => None,
        }
    };
    match data {
        Some(value) if value.get("syncedLyrics").and_then(|v| v.as_str()).is_some() =>
            (StatusCode::OK, Json(value)).into_response(),
        _ => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error":"No synchronized lyrics found for this track"}))).into_response(),
    }
}

async fn lastfm() -> Response {
    let api_key = match std::env::var("LASTFM_API_KEY") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => return (StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"error":"Last.fm API key is not configured"}))).into_response(),
    };

    let client = match reqwest::Client::builder()
        .user_agent("Aether/1.0 (personal music display)")
        .timeout(Duration::from_secs(8)).build() {
        Ok(client) => client,
        Err(_) => return (StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error":"Could not create Last.fm client"}))).into_response(),
    };

    let result = client.get("https://ws.audioscrobbler.com/2.0/")
        .query(&[("method","user.getRecentTracks"),("user","Nyxieepie"),
            ("limit","5"),("api_key",api_key.as_str()),("format","json")])
        .send().await;

    match result {
        Ok(upstream) if upstream.status().is_success() => match upstream.json::<serde_json::Value>().await {
            Ok(data) if data.get("recenttracks").is_some() => Json(data).into_response(),
            Ok(_) => (StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({"error":"Last.fm returned an unexpected response"}))).into_response(),
            Err(_) => (StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({"error":"Could not read Last.fm response"}))).into_response(),
        },
        Ok(_) => (StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error":"Last.fm request failed"}))).into_response(),
        Err(_) => (StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error":"Last.fm is unreachable"}))).into_response(),
    }
}

async fn study_image() -> Response { image_response(include_bytes!("../static/study.webp")) }
async fn header_art_image() -> Response { image_response(include_bytes!("../static/header-art.webp")) }
async fn aether_icon_image() -> Response { image_response(include_bytes!("../static/aether-icon.webp")) }
async fn enhanced_image() -> Response { image_response(include_bytes!("../static/enhanced.webp")) }

static SHARE_GUITAR_BYTES: OnceLock<Vec<u8>> = OnceLock::new();

async fn share_guitar_image() -> Response {
    let bytes = SHARE_GUITAR_BYTES.get_or_init(|| {
        let encoded = concat!(
            include_str!("../static/share-guitar-01.b64"),
            include_str!("../static/share-guitar-02.b64"),
            include_str!("../static/share-guitar-03.b64"),
            include_str!("../static/share-guitar-04.b64"),
            include_str!("../static/share-guitar-05.b64"),
        );
        base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .expect("embedded guitar preview image must be valid base64")
    });
    let mut response = Response::new(Body::from(bytes.clone()));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("image/webp"),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=31536000, immutable"),
    );
    response.headers_mut().insert(
        HeaderName::from_static("cross-origin-resource-policy"),
        HeaderValue::from_static("cross-origin"),
    );
    response
}

async fn pavilion_model() -> Response {
    let mut response = Response::new(Body::from(include_bytes!("../static/hp_pavilion.glb").to_vec()));
    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("model/gltf-binary"));
    response.headers_mut().insert(header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=86400"));
    response
}

fn image_response(bytes: &'static [u8]) -> Response {
    let mut response = Response::new(Body::from(bytes.to_vec()));
    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("image/webp"));
    response.headers_mut().insert(header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store, max-age=0"));
    response
}

async fn health() -> &'static str { "ok" }
async fn robots() -> &'static str {
    "User-agent: *\nDisallow: /\n\nUser-agent: GPTBot\nDisallow: /\n\nUser-agent: OAI-SearchBot\nDisallow: /\n\nUser-agent: ChatGPT-User\nDisallow: /\n\nUser-agent: ClaudeBot\nDisallow: /\n\nUser-agent: Claude-Web\nDisallow: /\n\nUser-agent: anthropic-ai\nDisallow: /\n\nUser-agent: Google-Extended\nDisallow: /\n\nUser-agent: CCBot\nDisallow: /\n\nUser-agent: Bytespider\nDisallow: /\n\nUser-agent: Amazonbot\nDisallow: /\n\nUser-agent: Applebot-Extended\nDisallow: /\n\nUser-agent: PerplexityBot\nDisallow: /\n\nUser-agent: Meta-ExternalAgent\nDisallow: /\n\nUser-agent: Meta-ExternalFetcher\nDisallow: /\n\nUser-agent: cohere-ai\nDisallow: /\n\nUser-agent: Diffbot\nDisallow: /\n\nUser-agent: YouBot\nDisallow: /\n\nUser-agent: OpenGraph.io\nAllow: /\n\nUser-agent: Discordbot\nAllow: /\n\nUser-agent: Twitterbot\nAllow: /\n\nUser-agent: facebookexternalhit\nAllow: /\n\nUser-agent: Facebot\nAllow: /\n\nUser-agent: LinkedInBot\nAllow: /\n\nUser-agent: Slackbot\nAllow: /\n\nUser-agent: TelegramBot\nAllow: /\n\nUser-agent: WhatsApp\nAllow: /\n\nUser-agent: Pinterest\nAllow: /\n"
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
        header::HeaderName::from_static("x-robots-tag"),
        HeaderValue::from_static("noindex, nofollow, noarchive"),
    );
    response
}

async fn not_found() -> impl IntoResponse { (StatusCode::NOT_FOUND, "Not found") }

fn challenge_page(token: &str, nonce: &str) -> Response {
    let safe_token = serde_json::to_string(token).unwrap_or_else(|_| String::new());
    let icon_data = format!(
        "data:image/webp;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(include_bytes!("../static/aether-icon.webp"))
    );
    let page = r##"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="robots" content="noindex,nofollow"><meta name="theme-color" content="#000000">
<title>Checking browser · Aether</title>
<style>
*{box-sizing:border-box}
html,body{width:100%;min-height:100%;margin:0}
body{min-height:100vh;display:grid;place-items:center;background:#000;color:#eee;font:16px Arial,Helvetica,sans-serif}
main{width:min(370px,calc(100% - 40px));text-align:center;padding:34px 24px}
.spinner{width:25px;height:25px;border:2px solid #292929;border-top-color:#eee;border-radius:50%;margin:0 auto 25px;animation:spin .85s linear infinite}
h1{font-size:16px;font-weight:500;letter-spacing:.01em;margin:0}
p{color:#777;font-size:12px;line-height:1.6;margin:9px 0 0}
@keyframes spin{to{transform:rotate(360deg)}}
@media(prefers-reduced-motion:reduce){.spinner{animation:none}}
[hidden]{display:none!important}
#result{width:min(360px,calc(100% - 40px));min-height:0;padding:26px 20px;flex-direction:column;align-items:center;justify-content:center}
#result:not([hidden]){display:flex}
.aether-mark{display:block;width:170px;height:170px;max-width:52vw;max-height:52vw;object-fit:contain;opacity:.96;mix-blend-mode:screen;filter:none;animation:mark-in .55s ease-out both}
.result-state{display:flex;align-items:center;justify-content:center;gap:10px;margin-top:19px;color:#d7e1e4}
.result-state svg{width:25px;height:25px;flex:0 0 25px;overflow:visible;fill:none;stroke:currentColor;stroke-width:2.4;stroke-linecap:round;stroke-linejoin:round;filter:drop-shadow(0 0 5px currentColor)}
.result-state strong{font:650 18px/1 Arial,Helvetica,sans-serif;letter-spacing:.1em;text-transform:uppercase}
.result-state[data-status=verified]{color:#b3edc7}
.result-state[data-status=verified] svg{filter:drop-shadow(0 0 5px rgba(112,235,158,.48))}
.result-state[data-status=verified] strong{text-shadow:0 0 12px rgba(112,235,158,.22)}
.result-state[data-status=denied]{color:#f0a9ad}
.result-state[data-status=denied] svg{filter:drop-shadow(0 0 5px rgba(239,105,117,.48))}
.result-state[data-status=denied] strong{text-shadow:0 0 12px rgba(239,105,117,.22)}
#result-message{margin-top:12px;color:#74777d;font:12px/1.65 Arial,Helvetica,sans-serif;letter-spacing:.01em;max-width:290px}
#result:after{content:"";display:block;width:74px;height:1px;margin-top:25px;background:linear-gradient(90deg,transparent,rgba(255,255,255,.25),transparent)}
@keyframes mark-in{from{opacity:0;transform:translateY(5px)}to{opacity:.96;transform:translateY(0)}}
@media(max-width:480px){.aether-mark{width:148px;height:148px}.result-state{margin-top:16px}.result-state strong{font-size:16px}}
@media(prefers-reduced-motion:reduce){.aether-mark{animation:none}}
</style></head>
<body>
<main id="checking">
<h1 id="headline">Checking your browser</h1>
<div class="spinner" aria-hidden="true"></div>
<p id="state" aria-live="polite">Verifying this connection. This should only take a moment.</p>
</main>
<main id="result" hidden>
<img class="aether-mark" src="__AETHER_ICON__" alt="Aether">
<div class="result-state" id="result-state" data-status="verified">
<svg id="result-icon" viewBox="0 0 48 48" role="img" aria-label="Verified"><path d="M9 25l10 10L39 13"/></svg>
<strong id="result-word">VERIFIED</strong>
</div>
<p id="result-message" aria-live="polite">Connection verified successfully. Opening your site…</p>
</main>
<script nonce="__CSP_NONCE__">
const token=__TOKEN__;
const checking=document.getElementById("checking");
const result=document.getElementById("result");
const state=document.getElementById("state");
const resultState=document.getElementById("result-state");
const resultWord=document.getElementById("result-word");
const resultIcon=document.getElementById("result-icon");
const resultMessage=document.getElementById("result-message");
function showResult(status,message){
 checking.hidden=true;
 result.hidden=false;
 resultState.dataset.status=status;
 resultWord.textContent=status==="verified"?"Verified":"Denied";
 resultState.setAttribute("aria-label",status==="verified"?"Verified":"Denied");
 resultIcon.setAttribute("aria-label",status==="verified"?"Verified":"Denied");
 resultIcon.innerHTML=status==="verified"
  ?'<path d="M9 25l10 10L39 13"/>'
  :'<path d="M13 13l22 22M35 13L13 35"/>';
 resultMessage.textContent=message;
}
async function run(){
 try{
  if(navigator.webdriver===true)throw new Error("Automated browser sessions are not accepted.");
  const brands=navigator.userAgentData&&Array.isArray(navigator.userAgentData.brands)?navigator.userAgentData.brands.map(item=>String(item.brand).toLowerCase()):[];
  const ua=navigator.userAgent.toLowerCase();
  const claimsChromium=ua.includes("chrome/")||ua.includes("chromium/")||ua.includes("edg/");
  if(brands.length&&claimsChromium&&!brands.some(brand=>brand.includes("chromium")||brand.includes("google chrome")||brand.includes("microsoft edge")))throw new Error("Browser identity checks did not match.");
  if(!window.crypto||!crypto.subtle)throw new Error("Secure browser verification is unavailable.");
  let counter=0,found=false;
  const encoder=new TextEncoder();
  while(counter<2000000){
   const bytes=await crypto.subtle.digest("SHA-256",encoder.encode(token+":"+counter));
   const hash=new Uint8Array(bytes);
   if(hash[0]===0&&(hash[1]&31)===0){found=true;break;}
   counter++;
   if(counter%512===0)await new Promise(resolve=>setTimeout(resolve,0));
  }
  if(!found)throw new Error("Proof of work could not be completed. Refresh and try again.");
  const response=await fetch("/_gate/verify",{method:"POST",credentials:"same-origin",headers:{"Content-Type":"application/json"},body:JSON.stringify({token,counter})});
  if(!response.ok)throw new Error("The verification server denied this connection.");
  showResult("verified","Connection verified. Opening Aether…");
  setTimeout(()=>location.replace("/?verified=1"),850);
 }catch(error){showResult("denied",error.message||"This browser check could not be completed.");}
}
run();
</script></body></html>"##;
    let page = page
        .replace("__AETHER_ICON__", &icon_data)
        .replace("__TOKEN__", &safe_token)
        .replace("__CSP_NONCE__", nonce);
    let mut response = (StatusCode::FORBIDDEN, Html(page)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store, max-age=0"));
    response
}

async fn waf_middleware(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let ip = client_ip(&req, local_remote_ip(), state.waf.trust_proxy_headers);
    let path = req.uri().path().to_owned();
    let query = req.uri().query().map(str::to_owned);
    let user_agent = req.headers().get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
    let nonce = create_csp_nonce(WAF_SECRET);
    req.extensions_mut().insert(CspNonce(nonce.clone()));

    let method_allowed = match (req.method().as_str(), path.as_str()) {
        ("GET" | "HEAD", _) => true,
        ("POST", "/_gate/verify") => true,
        _ => false,
    };
    let invalid_content_length = req.headers()
        .get_all(header::CONTENT_LENGTH)
        .iter()
        .any(|value| value.to_str().ok().and_then(|text| text.parse::<u64>().ok()).is_none());
    let too_many_failures = path == "/_gate/verify" && state.waf.challenge_is_blocked(ip);

    let rejection = if is_suspicious_request(&path, query.as_deref(), req.headers()) {
        Some((StatusCode::NOT_FOUND, "Not found", None))
    } else if !method_allowed {
        Some((StatusCode::METHOD_NOT_ALLOWED, "Method not allowed", Some("GET, HEAD, POST")))
    } else if invalid_content_length {
        Some((StatusCode::BAD_REQUEST, "Invalid content length", None))
    } else if req.headers().get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok()).is_some_and(|length| length > 2048) {
        Some((StatusCode::PAYLOAD_TOO_LARGE, "Request too large", None))
    } else if too_many_failures {
        Some((StatusCode::TOO_MANY_REQUESTS, "Verification temporarily blocked", None))
    } else if state.waf.allow_request(ip, &path) {
        None
    } else {
        Some((StatusCode::TOO_MANY_REQUESTS, "Too many requests", None))
    };

    if let Some((status, message, allow)) = rejection {
        waf_log(
            if is_honeypot_path(&path) { "honeypot_trigger" }
            else if status == StatusCode::TOO_MANY_REQUESTS { "rate_limited" }
            else if status == StatusCode::NOT_FOUND { "suspicious_path" }
            else { "request_rejected" },
            ip, &path, status.as_u16(),
        );
        let mut response = (status, message).into_response();
        if let Some(methods) = allow {
            response.headers_mut().insert(header::ALLOW, HeaderValue::from_static(methods));
        }
        if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
            let retry_after = if too_many_failures { "600" } else { "60" };
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static(retry_after));
        }
        add_security_headers_with_nonce(&mut response, &nonce);
        return response;
    }

    if path == "/_gate/verify" {
        let mut response = next.run(req).await;
        add_security_headers_with_nonce(&mut response, &nonce);
        return response;
    }

    let public_preview_request =
        (path == "/" && is_preview_crawler(&user_agent))
            || path == "/assets/share-guitar.webp";

    if is_protected_path(&path) && !public_preview_request {
        let valid_cookie = has_valid_gate_cookie(req.headers(), WAF_SECRET, ip, &user_agent);
        if !valid_cookie {
            let token = match create_challenge_token(WAF_SECRET, ip, &user_agent) {
                Some(token) => token,
                None => {
                    let mut response = StatusCode::SERVICE_UNAVAILABLE.into_response();
                    add_security_headers_with_nonce(&mut response, &nonce);
                    return response;
                }
            };
            waf_log("challenge_issued", ip, &path, StatusCode::FORBIDDEN.as_u16());
            let mut response = challenge_page(&token, &nonce);
            response.headers_mut().insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, no-store, max-age=0"),
            );
            add_security_headers_with_nonce(&mut response, &nonce);
            return response;
        }
    }

    let mut response = next.run(req).await;
    add_security_headers_with_nonce(&mut response, &nonce);
    response
}
#[tokio::main]
async fn main() -> Result<(), Error> {
    let state = AppState { waf: WafState::new(true) };
    let router = Router::new()
        .route("/", get(index))
        .route("/terms", get(terms))
        .route("/_gate/verify", post(challenge_verify).layer(DefaultBodyLimit::max(1024)))
        .route("/api/lastfm", get(lastfm))
        .route("/api/lyrics", get(lyrics))
        .route("/assets/study.webp", get(study_image))
        .route("/assets/header-art.webp", get(header_art_image))
        .route("/assets/aether-icon.webp", get(aether_icon_image))
        .route("/assets/enhanced.webp", get(enhanced_image))
        .route("/assets/share-guitar.webp", get(share_guitar_image))
        .route("/assets/hp_pavilion.glb", get(pavilion_model))
        .route("/healthz", get(health))
        .route("/robots.txt", get(robots))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(state.clone(), waf_middleware))
        .with_state(state);
    let app = ServiceBuilder::new().layer(VercelLayer::new()).service(router);
    vercel_runtime::run(app).await
}
