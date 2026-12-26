use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderValue, Request, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Json, Router,
};
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;
use tower::ServiceBuilder;
use vercel_runtime::{axum::VercelLayer, Error};

#[path = "../src/waf.rs"]
mod waf;

use waf::{add_security_headers, client_ip, is_suspicious_path, WafState};

const PAGE: &str = include_str!("../static/index.html");

#[derive(Clone)]
struct AppState {
    waf: WafState,
}

async fn index() -> Response {
    let mut response = Html(PAGE).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store"),
    );
    response
}

async fn lastfm() -> Response {
    let api_key = match std::env::var("LASTFM_API_KEY") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({"error": "Last.fm API key is not configured"})),
            )
                .into_response();
        }
    };

    let client = match reqwest::Client::builder()
        .user_agent("Aether/1.0 (personal music display)")
        .timeout(Duration::from_secs(8))
        .build()
    {
        Ok(client) => client,
        Err(_) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({"error": "Could not create Last.fm client"})),
            )
                .into_response();
        }
    };

    let result = client
        .get("https://ws.audioscrobbler.com/2.0/")
        .query(&[
            ("method", "user.getRecentTracks"),
            ("user", "Nyxieepie"),
            ("limit", "5"),
            ("api_key", api_key.as_str()),
            ("format", "json"),
        ])
        .send()
        .await;

    match result {
        Ok(upstream) if upstream.status().is_success() => {
            match upstream.json::<serde_json::Value>().await {
                Ok(data) if data.get("recenttracks").is_some() => Json(data).into_response(),
                Ok(_) => (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({"error": "Last.fm returned an unexpected response"})),
                )
                    .into_response(),
                Err(_) => (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({"error": "Could not read Last.fm response"})),
                )
                    .into_response(),
            }
        }
        Ok(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error": "Last.fm request failed"})),
        )
            .into_response(),
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error": "Last.fm is unreachable"})),
        )
            .into_response(),
    }
}

async fn study_image() -> Response {
    image_response(include_bytes!("../static/study.webp"))
}

async fn enhanced_image() -> Response {
    image_response(include_bytes!("../static/enhanced.webp"))
}

fn image_response(bytes: &'static [u8]) -> Response {
    let mut response = Response::new(Body::from(bytes.to_vec()));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("image/webp"),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=86400"),
    );
    response
}

async fn health() -> &'static str {
    "ok"
}

async fn robots() -> &'static str {
    "User-agent: *\\nDisallow: /\\n"
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "Not found")
}

async fn waf_middleware(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let remote_ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let ip = client_ip(&req, remote_ip, true);
    let path = req.uri().path();

    let rejection = if is_suspicious_path(path) {
        Some((StatusCode::NOT_FOUND, "Not found", None))
    } else if !matches!(req.method().as_str(), "GET" | "HEAD") {
        Some((StatusCode::METHOD_NOT_ALLOWED, "Method not allowed", Some("GET, HEAD")))
    } else if req
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .is_some_and(|length| length > 16_384)
    {
        Some((StatusCode::PAYLOAD_TOO_LARGE, "Request too large", None))
    } else if !state.waf.allow_request(ip) {
        Some((StatusCode::TOO_MANY_REQUESTS, "Too many requests", None))
    } else {
        None
    };

    let mut response = match rejection {
        Some((status, message, allow)) => {
            let mut response = (status, message).into_response();
            if let Some(methods) = allow {
                response.headers_mut().insert(
                    header::ALLOW,
                    HeaderValue::from_static(methods),
                );
            }
            if status == StatusCode::TOO_MANY_REQUESTS {
                response.headers_mut().insert(
                    header::RETRY_AFTER,
                    HeaderValue::from_static("60"),
                );
            }
            response
        }
        None => next.run(req).await,
    };

    add_security_headers(&mut response);
    response
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let state = AppState {
        waf: WafState::new(true),
    };

    let router = Router::new()
        .route("/", get(index))
        .route("/api/lastfm", get(lastfm))
        .route("/assets/study.webp", get(study_image))
        .route("/assets/enhanced.webp", get(enhanced_image))
        .route("/healthz", get(health))
        .route("/robots.txt", get(robots))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(state.clone(), waf_middleware))
        .with_state(state);

    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(router);

    vercel_runtime::run(app).await
}
