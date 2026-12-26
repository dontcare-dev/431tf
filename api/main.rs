use axum::{
    body::{Body, to_bytes},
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
    let page = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="robots" content="noindex,nofollow"><meta name="theme-color" content="#000000">
<title>Checking browser · Aether</title>
<style>
*{box-sizing:border-box}
html,body{width:100%;min-height:100%;margin:0}
body{min-height:100vh;display:grid;place-items:center;background:#000;color:#eee;font:16px Arial,Helvetica,sans-serif}
main{width:min(370px,calc(100% - 40px));text-align:center;padding:34px 24px}
.mark{display:none}
.spinner{width:25px;height:25px;border:2px solid #292929;border-top-color:#eee;border-radius:50%;margin:0 auto 25px;animation:spin .85s linear infinite}
h1{font-size:16px;font-weight:500;letter-spacing:.01em;margin:0}
p{color:#777;font-size:12px;line-height:1.6;margin:9px 0 0}
@keyframes spin{to{transform:rotate(360deg)}}
.done .spinner{border:1px solid #777;background:#222;animation:none}
.done .mark{display:none}
.done h1{color:#eee}
@media(prefers-reduced-motion:reduce){.spinner{animation:none}}
</style></head>
<body><main id="card"><div class="mark">A E T H E R</div><h1 id="headline">Checking your browser</h1><div class="spinner" aria-hidden="true"></div><p id="state" aria-live="polite">Verifying this connection. This should only take a moment.</p></main>
<script>
const token=__TOKEN__;
const card=document.getElementById("card");
const headline=document.getElementById("headline");
const state=document.getElementById("state");
async function run(){
 try{
  let counter=0,found=false;
  const encoder=new TextEncoder();
  while(counter<15000000){
   const bytes=await crypto.subtle.digest("SHA-256",encoder.encode(token+":"+counter));
   const hash=new Uint8Array(bytes);
   if(hash[0]===0&&hash[1]===0&&(hash[2]&15)===0){found=true;break;}
   counter++;
   if(counter%512===0)await new Promise(resolve=>setTimeout(resolve,0));
  }
  if(!found)throw new Error("Could not verify this browser. Refresh to try again.");
  const response=await fetch("/_gate/verify",{method:"POST",credentials:"same-origin",headers:{"Content-Type":"application/json"},body:JSON.stringify({token,counter})});
  if(!response.ok)throw new Error("Browser check failed. Refresh the page.");
  card.classList.add("done");
  headline.textContent="Verified";
  state.textContent="Connection verified successfully. Opening your site…";
  document.querySelector(".mark").textContent="✓ VERIFIED";
  setTimeout(()=>location.replace("/?verified=1"),900);
 }catch(error){headline.textContent="Check could not finish";state.textContent=error.message||"Browser check failed. Refresh the page.";}
}
run();
</script></body></html>"##.replace("__TOKEN__", &safe_token);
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
        .route("/assets/enhanced.webp", get(enhanced_image))
        .route("/healthz", get(health))
        .route("/robots.txt", get(robots))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(state.clone(), waf_middleware))
        .with_state(state);
    let app = ServiceBuilder::new().layer(VercelLayer::new()).service(router);
    vercel_runtime::run(app).await
}
