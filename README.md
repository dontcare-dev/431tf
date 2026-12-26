# Aether

A minimal dark personal website for Nyx, served by Rust + Axum.

## Vercel deployment

The Vercel Rust function binary is named main and lives at api/main.rs. Cargo.toml explicitly declares that target because the current Vercel build command for this project invokes cargo build --bin main.

The root vercel.json rewrites incoming page paths to /api/main. The Axum router then handles /, /healthz, and /robots.txt.

Import dontcare-dev/431tf into Vercel with the project root set to the repository root. The native Rust runtime is currently Beta. After pushing changes, create a new deployment and inspect the build logs.

## Run locally

Requirements: stable Rust and Cargo.

    cargo run --bin aether-site

Open http://localhost:3000.

To compile the Vercel function target directly:

    cargo check --bin main

To test with Vercel's local development server:

    npx vercel@latest dev

## Docker / self-hosting

The original Axum server remains available for a normal long-running host:

    docker build -t aether-site .
    docker run --rm -p 3000:3000 aether-site

## Stack

- Rust + Axum
- Native Vercel Rust Function adapter using VercelLayer
- Custom request filter and per-instance IP rate limiter
- Live Discord presence and Spotify activity through Lanyard in the visitor's browser
- Chewy is the only website typeface
- Aether mark embedded as Base64 WebP for the header and favicon

## Lanyard

The page subscribes to Discord user ID 1516912322512158875 through the public Lanyard WebSocket. The Discord account must join the Lanyard Discord server for presence data to be available. The browser connects directly to Lanyard; no Discord bot token or API key is stored here.

## Custom Rust WAF

The middleware:
- Allows only GET and HEAD requests.
- Rejects common scanner, traversal, and secret-file paths.
- Rejects declared request bodies larger than 16 KiB.
- Limits each client IP to 120 requests per 60-second window per function instance.
- Adds a Content Security Policy and security-related response headers.
- Uses Vercel forwarded client IP headers in the Vercel Function entrypoint.

The limiter is in-memory and per function instance. It resets when an instance is recycled and does not coordinate across concurrent instances. Use Vercel Firewall or another managed edge control for distributed rate limiting and DDoS protection.

The WAF is an additional application-layer filter, not a replacement for those controls. Client-side HTML, CSS, and JavaScript remain inspectable by visitors; keep secrets and private logic on the server.
