use axum::{
    body::Body,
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

const PAGE: &str = include_str!("../static/index.html");

#[derive(Clone)]
struct AppState { waf: WafState }

#[derive(Deserialize)]
struct VerifyPayload { token: String, counter: u64 }

async fn index() -> Response { Html(PAGE).into_response() }

async fn challenge_verify(headers: HeaderMap, Json(payload): Json<VerifyPayload>) -> Response {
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

async fn discord_presence() -> Response {
    let user_id = ["DISCORD_USER_ID", "LANYARD_USER_ID", "LANYARD_ID"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.trim().is_empty()))
        .unwrap_or_default();

    if user_id.len() < 16 || user_id.len() > 22 || !user_id.bytes().all(|byte| byte.is_ascii_digit()) {
        return (StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"error":"Discord user ID is not configured"}))).into_response();
    }

    let client = match reqwest::Client::builder()
        .user_agent("Aether/1.0 (personal portfolio)")
        .timeout(Duration::from_secs(6))
        .build() {
        Ok(client) => client,
        Err(_) => return (StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error":"Could not create Discord presence client"}))).into_response(),
    };

    let upstream = match client.get(format!("https://api.lanyard.rest/v1/users/{}", user_id)).send().await {
        Ok(response) if response.status().is_success() => response,
        _ => return (StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error":"Discord presence is unavailable"}))).into_response(),
    };

    let payload = match upstream.json::<serde_json::Value>().await {
        Ok(value) => value,
        Err(_) => return (StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error":"Could not read Discord presence"}))).into_response(),
    };
    let data = match payload.get("data") {
        Some(value) => value,
        None => return (StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error":"Discord presence response was incomplete"}))).into_response(),
    };
    let user = data.get("discord_user").unwrap_or(&serde_json::Value::Null);
    let id = user.get("id").and_then(|value| value.as_str()).unwrap_or(&user_id);
    let avatar = user.get("avatar").and_then(|value| value.as_str());
    let avatar_url = avatar.map(|hash| {
        let extension = if hash.starts_with("a_") { "gif" } else { "webp" };
        format!("https://cdn.discordapp.com/avatars/{}/{}/{}.{}?size=256", id, hash, "", extension)
            .replace("//.{}", "/")
            .replace(&format!("/{}/{}.{}?size=256", hash, extension), &format!("/{}.{}?size=256", hash, extension))
    }).unwrap_or_default();
    let username = user.get("username").and_then(|value| value.as_str()).unwrap_or("nyx");
    let display_name = user.get("global_name").and_then(|value| value.as_str()).unwrap_or(username);
    let status = data.get("discord_status").and_then(|value| value.as_str()).unwrap_or("offline");

    Json(serde_json::json!({
        "username": username,
        "display_name": display_name,
        "avatar_url": avatar_url,
        "status": status
    })).into_response()
}

async fn study_image() -> Response { image_response(include_bytes!("../static/study.webp")) }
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
<meta name="robots" content="noindex,nofollow"><meta name="theme-color" content="#0b170e">
<title>Checking browser · Aether</title>
<style>
*{box-sizing:border-box}body{margin:0;min-height:100vh;display:grid;place-items:center;background:radial-gradient(ellipse at 50% 45%,rgba(40,112,57,.24),transparent 58%),#080e0a;color:#edf6ef;font:16px system-ui,sans-serif}
main{width:min(370px,calc(100% - 40px));text-align:center;padding:34px 24px;border:1px solid rgba(178,226,187,.12);border-radius:24px;background:rgba(15,27,18,.62);backdrop-filter:blur(18px);box-shadow:0 24px 90px rgba(0,0,0,.25)}
.mark{font-size:13px;font-weight:700;letter-spacing:.24em;text-transform:uppercase;color:#a7e2b1;margin-bottom:28px}
.spinner{width:27px;height:27px;border:2px solid rgba(231,248,234,.14);border-top-color:#a7e2b1;border-radius:50%;margin:27px auto;animation:spin .8s linear infinite;box-shadow:0 0 22px rgba(122,212,143,.12)}
h1{font-size:18px;font-weight:600;letter-spacing:-.025em;margin:0}
p{color:#899d8e;font-size:13px;line-height:1.7;margin:10px 0 0}
@keyframes spin{to{transform:rotate(360deg)}}
.done .spinner{border:1px solid rgba(167,226,177,.5);background:rgba(73,144,88,.18);animation:none}
.done .mark{color:#c5f3cc}.done h1{color:#b8edc0}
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
  while(counter<5000000){
   const bytes=await crypto.subtle.digest("SHA-256",encoder.encode(token+":"+counter));
   const hash=new Uint8Array(bytes);
   if(hash[0]===0&&(hash[1]&128)===0){found=true;break;}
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
  setTimeout(()=>location.replace("/"),900);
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
        if !has_valid_gate_cookie(req.headers(), &secret, ip, user_agent) {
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
        .route("/_gate/verify", post(challenge_verify))
        .route("/api/lastfm", get(lastfm))
        .route("/api/discord", get(discord_presence))
        .route("/assets/study.webp", get(study_image))
        .route("/assets/enhanced.webp", get(enhanced_image))
        .route("/healthz", get(health))
        .route("/robots.txt", get(robots))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(state.clone(), waf_middleware))
        .with_state(state);
    let app = ServiceBuilder::new().layer(VercelLayer::new()).service(router);
    vercel_runtime::run(app).await
}
