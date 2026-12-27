use base64::Engine as _;
use axum::{
    body::Body,
    extract::DefaultBodyLimit,
    extract::State,
    http::{header, HeaderMap, HeaderValue, Request, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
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
    add_security_headers, client_ip, client_ip_from_headers, create_challenge_token,
    gate_cookie, has_valid_gate_cookie, is_protected_path, is_suspicious_path,
    local_remote_ip, verify_challenge, WafState,
};

#[path = "../src/site.rs"]
mod site;
const PAGE: &str = site::PAGE;

#[derive(Clone)]
struct AppState { waf: WafState }

#[derive(Deserialize)]
struct VerifyPayload { token: String, counter: u64 }

async fn index() -> Response { Html(PAGE).into_response() }

async fn challenge_verify(headers: HeaderMap, Json(payload): Json<VerifyPayload>) -> Response {
    let ip = client_ip_from_headers(&headers, local_remote_ip(), true);
    let path = "/_gate/verify";
    let user_agent = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()).unwrap_or("");
    let origin_host = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://"))
        .and_then(|value| value.split('/').next()).unwrap_or("");
    let fetch_site = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok()).unwrap_or("");
    if host.is_empty() || !host.eq_ignore_ascii_case(origin_host) || fetch_site != "same-origin" {
        waf_log("invalid_origin", ip, path, StatusCode::FORBIDDEN.as_u16());
        return (StatusCode::FORBIDDEN, "Invalid verification origin").into_response();
    }
    if payload.token.is_empty() || payload.token.len() > 512 || user_agent.is_empty() || user_agent.len() > 512 {
        waf_log("invalid_challenge_shape", ip, path, StatusCode::BAD_REQUEST.as_u16());
        return (StatusCode::BAD_REQUEST, "Invalid verification request").into_response();
    }
    let secret = std::env::var("AETHER_WAF_SECRET").unwrap_or_default();
    if !verify_challenge(&secret, &payload.token, payload.counter, ip, user_agent) {
        waf_log("invalid_proof", ip, path, StatusCode::FORBIDDEN.as_u16());
        return (StatusCode::FORBIDDEN, "Challenge failed").into_response();
    }
    match consume_challenge_once(&payload.token).await {
        Ok(true) => {}
        Ok(false) => {
            waf_log("challenge_replay", ip, path, StatusCode::FORBIDDEN.as_u16());
            return (StatusCode::FORBIDDEN, "Challenge expired or already used").into_response();
        }
        Err(()) => {
            waf_log("replay_store_unavailable", ip, path, StatusCode::SERVICE_UNAVAILABLE.as_u16());
            let mut response = (StatusCode::SERVICE_UNAVAILABLE, "Security service temporarily unavailable").into_response();
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("10"));
            return response;
        }
    }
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

fn redis_settings() -> Result<Option<(String, String)>, ()> {
    let url = std::env::var("UPSTASH_REDIS_REST_URL").ok().filter(|value| !value.trim().is_empty());
    let token = std::env::var("UPSTASH_REDIS_REST_TOKEN").ok().filter(|value| !value.trim().is_empty());
    match (url, token) {
        (Some(url), Some(token)) => Ok(Some((url, token))),
        (None, None) => Ok(None),
        _ => Err(()),
    }
}

static REDIS_HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

async fn redis_command(command: serde_json::Value, url: &str, token: &str) -> Result<serde_json::Value, ()> {
    let client = REDIS_HTTP_CLIENT.get_or_init(|| reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(1)).timeout(Duration::from_secs(2))
        .pool_max_idle_per_host(16).build().expect("valid Redis HTTP client"));
    let response = client.post(url.trim_end_matches('/')).bearer_auth(token)
        .json(&command).send().await.map_err(|_| ())?;
    if !response.status().is_success() { return Err(()); }
    response.json::<serde_json::Value>().await.map_err(|_| ())
}

static LOCAL_REPLAY_CACHE: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();

async fn consume_challenge_once(token: &str) -> Result<bool, ()> {
    let digest = Sha256::digest(token.as_bytes());
    let key = format!("{:x}", digest);
    match redis_settings() {
        Ok(Some((url, secret))) => {
            let redis_key = format!("aether:waf:replay:{}", key);
            let value = redis_command(serde_json::json!(["SET", redis_key, "1", "NX", "EX", 300]), &url, &secret).await?;
            Ok(value.get("result").and_then(|v| v.as_str()) == Some("OK"))
        }
        Err(()) => Err(()),
        Ok(None) => {
            let cache = LOCAL_REPLAY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
            let Ok(mut entries) = cache.lock() else { return Err(()); };
            entries.retain(|_, expires| *expires > Instant::now());
            if entries.len() >= 4096 || entries.contains_key(&key) { return Ok(false); }
            entries.insert(key, Instant::now() + Duration::from_secs(300));
            Ok(true)
        }
    }
}

async fn distributed_rate_limit(ip: std::net::IpAddr, path: &str, url: &str, token: &str) -> Result<bool, ()> {
    let (group, burst_limit, minute_limit) = if path == "/_gate/verify" { ("verify", 2u32, 5u32) }
        else if path.starts_with("/api/") { ("api", 3, 12) }
        else if path.starts_with("/assets/") { ("assets", 24, 180) }
        else { ("page", 6, 30) };
    let ip_digest = Sha256::digest(ip.to_string().as_bytes());
    let short_key = format!("aether:waf:burst:{:x}:{}", ip_digest, group);
    let minute_key = format!("aether:waf:rate:{:x}:{}", ip_digest, group);
    let script = "local b=redis.call('INCR',KEYS[1]); if b==1 then redis.call('EXPIRE',KEYS[1],ARGV[1]) end; local m=redis.call('INCR',KEYS[2]); if m==1 then redis.call('EXPIRE',KEYS[2],ARGV[3]) end; if b>tonumber(ARGV[2]) or m>tonumber(ARGV[4]) then return 0 end; return 1";
    let command = serde_json::json!(["EVAL", script, "2", short_key, minute_key, "10", burst_limit.to_string(), "60", minute_limit.to_string()]);
    let result = redis_command(command, url, token).await?;
    Ok(result.get("result").and_then(|value| value.as_u64()) == Some(1))
}

fn waf_log(event: &str, ip: std::net::IpAddr, path: &str, status: u16) {
    let digest = Sha256::digest(ip.to_string().as_bytes());
    let ip_tag = digest[..8].iter().map(|byte| format!("{:02x}", byte)).collect::<String>();
    let safe_path = path.chars().take(160).collect::<String>();
    eprintln!("{}", serde_json::json!({"component":"aether_waf","event":event,"client":ip_tag,"path":safe_path,"status":status}));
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

fn image_response(bytes: &'static [u8]) -> Response {
    let mut response = Response::new(Body::from(bytes.to_vec()));
    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("image/webp"));
    response.headers_mut().insert(header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store, max-age=0"));
    response
}

async fn health() -> &'static str { "ok" }
async fn robots() -> &'static str { "User-agent: *\\nDisallow: /\\n" }
async fn not_found() -> impl IntoResponse { (StatusCode::NOT_FOUND, "Not found") }

fn challenge_page(token: &str) -> Response {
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
<script>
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
  if(!window.crypto||!crypto.subtle)throw new Error("Secure browser verification is unavailable.");
  let counter=0,found=false;
  const encoder=new TextEncoder();
  while(counter<15000000){
   const bytes=await crypto.subtle.digest("SHA-256",encoder.encode(token+":"+counter));
   const hash=new Uint8Array(bytes);
   if(hash[0]===0&&hash[1]===0&&(hash[2]&15)===0){found=true;break;}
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
    let page = page.replace("__AETHER_ICON__", &icon_data).replace("__TOKEN__", &safe_token);
    let mut response = (StatusCode::FORBIDDEN, Html(page)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store, max-age=0"));
    response
}

async fn waf_middleware(State(state): State<AppState>, req: Request<Body>, next: Next) -> Response {
    let ip = client_ip(&req, local_remote_ip(), state.waf.trust_proxy_headers);
    let path = req.uri().path();
    let user_agent = req.headers().get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");

    let method_allowed = match (req.method().as_str(), path) {
        ("GET" | "HEAD", _) => true,
        ("POST", "/_gate/verify") => true,
        _ => false,
    };

    let rejection = if is_suspicious_path(path) {
        Some((StatusCode::NOT_FOUND, "Not found", None))
    } else if !method_allowed {
        Some((StatusCode::METHOD_NOT_ALLOWED, "Method not allowed", Some("GET, HEAD, POST")))
    } else if req.headers().get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok()).is_some_and(|length| length > 2048) {
        Some((StatusCode::PAYLOAD_TOO_LARGE, "Request too large", None))
    } else {
        let rate_allowed = match redis_settings() {
            Ok(Some((url, token))) => distributed_rate_limit(ip, path, &url, &token).await,
            Ok(None) => Ok(state.waf.allow_request(ip, path)),
            Err(()) => Err(()),
        };
        match rate_allowed {
            Ok(true) => None,
            Ok(false) => Some((StatusCode::TOO_MANY_REQUESTS, "Too many requests", None)),
            Err(()) => Some((StatusCode::SERVICE_UNAVAILABLE, "Security service temporarily unavailable", None)),
        }
    };

    if let Some((status, message, allow)) = rejection {
        waf_log(
            if status == StatusCode::TOO_MANY_REQUESTS { "rate_limited" }
            else if status == StatusCode::SERVICE_UNAVAILABLE { "security_backend_unavailable" }
            else if status == StatusCode::NOT_FOUND { "suspicious_path" }
            else { "request_rejected" },
            ip, path, status.as_u16(),
        );
        let mut response = (status, message).into_response();
        if let Some(methods) = allow {
            response.headers_mut().insert(header::ALLOW, HeaderValue::from_static(methods));
        }
        if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
            let retry_after = if status == StatusCode::SERVICE_UNAVAILABLE { "10" } else { "60" };
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static(retry_after));
        }
        add_security_headers(&mut response);
        return response;
    }

    if path == "/_gate/verify" {
        let mut response = next.run(req).await;
        add_security_headers(&mut response);
        return response;
    }

    if is_protected_path(path) {
        let secret = std::env::var("AETHER_WAF_SECRET").unwrap_or_default();
        if secret.len() < 32 {
            let mut response = (StatusCode::SERVICE_UNAVAILABLE,
                "AETHER_WAF_SECRET is missing. Set a random secret of at least 32 characters in Vercel Environment Variables.").into_response();
            add_security_headers(&mut response);
            return response;
        }
        let valid_cookie = has_valid_gate_cookie(req.headers(), &secret, ip, user_agent);
        let fresh_homepage_check = path == "/" && req.uri().query() != Some("verified=1");
        if !valid_cookie || fresh_homepage_check {
            let token = match create_challenge_token(&secret, ip, user_agent) {
                Some(token) => token,
                None => {
                    let mut response = StatusCode::SERVICE_UNAVAILABLE.into_response();
                    add_security_headers(&mut response);
                    return response;
                }
            };
            let mut response = challenge_page(&token);
            add_security_headers(&mut response);
            return response;
        }
    }

    let mut response = next.run(req).await;
    add_security_headers(&mut response);
    response
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let state = AppState { waf: WafState::new(true) };
    let router = Router::new()
        .route("/", get(index))
        .route("/_gate/verify", post(challenge_verify).layer(DefaultBodyLimit::max(1024)))
        .route("/api/lastfm", get(lastfm))
        .route("/assets/study.webp", get(study_image))
        .route("/assets/header-art.webp", get(header_art_image))
        .route("/assets/aether-icon.webp", get(aether_icon_image))
        .route("/assets/enhanced.webp", get(enhanced_image))
        .route("/healthz", get(health))
        .route("/robots.txt", get(robots))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(state.clone(), waf_middleware))
        .with_state(state);
    let app = ServiceBuilder::new().layer(VercelLayer::new()).service(router);
    vercel_runtime::run(app).await
}
