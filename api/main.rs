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
use std::time::Duration;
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
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()).unwrap_or("");
    let origin_host = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://"))
        .and_then(|v| v.split('/').next()).unwrap_or("");
    let fetch_site = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok()).unwrap_or("");
    if host.is_empty() || !host.eq_ignore_ascii_case(origin_host) || fetch_site != "same-origin" {
        return (StatusCode::FORBIDDEN, "Invalid verification origin").into_response();
    }
    let ip = client_ip_from_headers(&headers, local_remote_ip(), true);
    let user_agent = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    let secret = std::env::var("AETHER_WAF_SECRET").unwrap_or_default();

    if !verify_challenge(&secret, &payload.token, payload.counter, ip, user_agent) {
        return (StatusCode::FORBIDDEN, "Challenge failed").into_response();
    }

    let secure = headers.get("x-forwarded-proto").and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("https")).unwrap_or(true);
    let mut response = StatusCode::NO_CONTENT.into_response();
    if let Some(cookie) = gate_cookie(&payload.token, payload.counter, secure) {
        response.headers_mut().insert(header::SET_COOKIE, cookie);
    } else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Could not set session").into_response();
    }
    response.headers_mut().insert(header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store, max-age=0"));
    response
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
async fn aether_icon_svg() -> Response {
    let mut response = Response::new(Body::from(include_str!("../static/aether-icon.svg")));
    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("image/svg+xml"));
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400, immutable"));
    response
}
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

const AETHER_MARK_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" role="img" aria-label="Aether">
<defs>
 <radialGradient id="bg" cx="50%" cy="42%" r="72%"><stop offset="0" stop-color="#20232b"/><stop offset=".58" stop-color="#0a0c11"/><stop offset="1" stop-color="#030407"/></radialGradient>
 <linearGradient id="silver" x1="12%" y1="5%" x2="88%" y2="95%"><stop offset="0" stop-color="#fff"/><stop offset=".23" stop-color="#aeb9ce"/><stop offset=".47" stop-color="#fff"/><stop offset=".68" stop-color="#8793a9"/><stop offset=".88" stop-color="#f8fbff"/><stop offset="1" stop-color="#68758b"/></linearGradient>
 <linearGradient id="orbit" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#fff" stop-opacity=".15"/><stop offset=".35" stop-color="#e7f0ff"/><stop offset=".7" stop-color="#8c9bb6"/><stop offset="1" stop-color="#fff" stop-opacity=".72"/></linearGradient>
 <radialGradient id="core"><stop stop-color="#fff"/><stop offset=".35" stop-color="#dce8ff"/><stop offset="1" stop-color="#8e9bb2" stop-opacity="0"/></radialGradient>
 <filter id="glow" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="13" result="b"/><feColorMatrix in="b" type="matrix" values="0.75 0 0 0 0.25 0 0.82 0 0 0.32 0 0 1 0 0.55 0 0 0 1 0"/><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter>
</defs>
<rect width="512" height="512" rx="112" fill="url(#bg)"/>
<circle cx="256" cy="256" r="155" fill="url(#core)" opacity=".38"/>
<path d="M92 346C143 405 237 394 313 343c71-47 145-125 117-184-25-53-106-36-158 9-67 58-111 139-180 178Z" fill="none" stroke="#e8efff" stroke-opacity=".12" stroke-width="36" filter="url(#glow)"/>
<path d="M92 346C143 405 237 394 313 343c71-47 145-125 117-184-25-53-106-36-158 9-67 58-111 139-180 178Z" fill="none" stroke="url(#orbit)" stroke-width="17" stroke-linecap="round"/>
<path d="M256 69C278 184 300 226 443 256 300 286 278 328 256 443 234 328 212 286 69 256 212 226 234 184 256 69Z" fill="url(#silver)" filter="url(#glow)"/>
<path d="M256 151c12 65 24 93 105 105-81 12-93 40-105 105-12-65-24-93-105-105 81-12 93-40 105-105Z" fill="#10141d" opacity=".3"/>
<circle cx="256" cy="256" r="17" fill="#fff" opacity=".85" filter="url(#glow)"/>
</svg>"##;

fn challenge_page(token: &str) -> Response {
    let safe_token = serde_json::to_string(token).unwrap_or_else(|_| String::new());
    let page = r##"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="robots" content="noindex,nofollow"><meta name="theme-color" content="#050507">
<title>Aether · Browser verification</title>
<style>
*{box-sizing:border-box}
html,body{width:100%;min-height:100%;margin:0}
body{min-height:100vh;min-height:100dvh;display:grid;place-items:center;overflow:hidden;background:#050507;color:#f4f5f7;font-family:Arial,Helvetica,sans-serif}
body:before{content:"";position:fixed;inset:0;pointer-events:none;background:radial-gradient(ellipse at 50% 42%,rgba(105,126,170,.13),transparent 37%),radial-gradient(ellipse at 50% 100%,rgba(54,68,94,.08),transparent 46%)}
main{position:relative;width:min(360px,calc(100% - 42px));display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:30px 12px}
.brand-mark{width:clamp(104px,30vw,142px);height:clamp(104px,30vw,142px);filter:drop-shadow(0 0 15px rgba(181,206,255,.38)) drop-shadow(0 0 34px rgba(132,162,229,.2));animation:mark-in .8s cubic-bezier(.2,.8,.2,1) both}
.brand-mark svg{display:block;width:100%;height:100%}
.status-mark{display:block;width:min(260px,84vw);height:68px;margin-top:23px;overflow:visible}
.status-mark text{font:800 43px Arial,Helvetica,sans-serif;letter-spacing:3px;text-anchor:middle;fill:#f1f4fb;filter:url(#glow-white)}
.status-mark #status-icon{fill:none;stroke:#f1f4fb;stroke-width:4;stroke-linecap:round;stroke-linejoin:round;filter:url(#glow-white)}
.status-mark[data-state=checking] #status-icon{stroke-dasharray:25 14;animation:spin 1.2s linear infinite;transform-origin:32px 34px}
.status-mark[data-state=verified] text{fill:#a5ffc8;filter:url(#glow-green)}
.status-mark[data-state=verified] #status-icon{stroke:#a5ffc8;filter:url(#glow-green)}
.status-mark[data-state=denied] text{fill:#ff9da5;filter:url(#glow-red)}
.status-mark[data-state=denied] #status-icon{stroke:#ff9da5;filter:url(#glow-red)}
#state{min-height:18px;margin:0;color:rgba(226,231,241,.52);font-size:12px;line-height:1.6;letter-spacing:.04em}
@keyframes spin{to{transform:rotate(360deg)}}
@keyframes mark-in{from{opacity:0;transform:translateY(9px) scale(.95)}to{opacity:1;transform:translateY(0) scale(1)}}
@media(prefers-reduced-motion:reduce){.brand-mark{animation:none}.status-mark[data-state=checking] #status-icon{animation:none}}
</style></head>
<body>
<main id="card">
<div class="brand-mark" aria-label="Aether">__AETHER_MARK__</div>
<svg class="status-mark" id="status-mark" data-state="checking" viewBox="0 0 320 76" role="img" aria-label="Checking">
<defs>
 <filter id="glow-white" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="4" result="blur"/><feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
 <filter id="glow-green" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="6" result="blur"/><feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
 <filter id="glow-red" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="6" result="blur"/><feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
</defs>
<path id="status-icon" d="M32 13a21 21 0 1 0 0 42a21 21 0 1 0 0-42Z"/>
<text id="status-word" x="185" y="48">CHECKING</text>
</svg>
<p id="state" aria-live="polite">Verifying this browser connection</p>
</main>
<script>
const token=__TOKEN__;
const statusMark=document.getElementById("status-mark");
const statusWord=document.getElementById("status-word");
const statusIcon=document.getElementById("status-icon");
const state=document.getElementById("state");
function showDenied(message){
 statusMark.dataset.state="denied";
 statusMark.setAttribute("aria-label","Denied");
 statusWord.textContent="DENIED";
 statusIcon.setAttribute("d","M18 18L46 46M46 18L18 46");
 state.textContent=message||"This browser check could not be completed.";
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
  statusMark.dataset.state="verified";
  statusMark.setAttribute("aria-label","Verified");
  statusWord.textContent="VERIFIED";
  statusIcon.setAttribute("d","M17 33l10 10 20-23");
  state.textContent="Connection verified · entering Aether";
  setTimeout(()=>location.replace("/?verified=1"),850);
 }catch(error){showDenied(error.message)}
}
run();
</script></body></html>"##;
    let page = page.replace("__AETHER_MARK__", AETHER_MARK_SVG).replace("__TOKEN__", &safe_token);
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
    } else if !state.waf.allow_request(ip, path) {
        Some((StatusCode::TOO_MANY_REQUESTS, "Too many requests", None))
    } else { None };

    if let Some((status, message, allow)) = rejection {
        let mut response = (status, message).into_response();
        if let Some(methods) = allow {
            response.headers_mut().insert(header::ALLOW, HeaderValue::from_static(methods));
        }
        if status == StatusCode::TOO_MANY_REQUESTS {
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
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
        .route("/assets/aether-icon.svg", get(aether_icon_svg))
        .route("/assets/enhanced.webp", get(enhanced_image))
        .route("/healthz", get(health))
        .route("/robots.txt", get(robots))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(state.clone(), waf_middleware))
        .with_state(state);
    let app = ServiceBuilder::new().layer(VercelLayer::new()).service(router);
    vercel_runtime::run(app).await
}
