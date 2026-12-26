# Aether

A minimal dark personal website for Nyx, served by Rust + Axum.

## Stack

- Rust + Axum
- Native Vercel Rust Function adapter using VercelLayer
- Custom request filter and per-instance IP rate limiter
- Live Discord presence and Spotify activity through Lanyard in the visitor's browser
- Chewy is the only website typeface
- Aether mark embedded as Base64 WebP for the header and favicon

## Deploy to Vercel

Import the dontcare-dev/431tf repository as a new Vercel project and keep the project root set to the repository root. The native Rust runtime is currently Beta.

The repository includes api/axum.rs, a Cargo binary target, and vercel.json. Vercel rewrites site paths to the single Axum function. No environment variables are required for the current site.

After importing, deploy from the Vercel dashboard or run:

    npx vercel@latest
    npx vercel@latest --prod

Use the Vercel deployment URL to check /, /healthz, and /robots.txt.

## Run locally

Requirements: stable Rust and Cargo.

    cargo run

Open http://localhost:3000.

For Vercel-compatible local testing, install the Vercel CLI and run:

    npx vercel@latest dev

## Docker / self-hosting

The original Axum server remains available for a normal long-running host:

    docker build -t aether-site .
    docker run --rm -p 3000:3000 aether-site

The local server reads PORT (default 3000). TRUST_PROXY_HEADERS is disabled by default. Enable it only behind a trusted reverse proxy that overwrites forwarding headers and blocks direct origin access.

## Lanyard

The page subscribes to Discord user ID 1516912322512158875 through the public Lanyard WebSocket, using the documented subscribe_to_ids payload and handling the keyed INIT_STATE response. The Discord account must join the Lanyard Discord server for presence data to be available. The browser connects directly to Lanyard; no Discord bot token or API key is stored here.

## Custom Rust WAF

The middleware:
- Allows only GET and HEAD requests.
- Rejects common scanner, traversal, and secret-file paths.
- Rejects declared request bodies larger than 16 KiB.
- Limits each client IP to 120 requests per 60-second window per function instance.
- Adds a Content Security Policy and security-related response headers.
- Uses Vercel's forwarded client IP headers in the Vercel Function entrypoint.

The limiter is in-memory and per function instance. It resets when an instance is recycled and does not coordinate across concurrent instances. Use Vercel Firewall or another managed edge control for distributed rate limiting and DDoS protection. The WAF is an additional application-layer filter, not a replacement for those controls.

## Important source-code limitation

A website must send HTML, CSS, and browser JavaScript to visitors. Those client-side files can be inspected or copied by anyone who can load the page. The WAF can reduce automated scraping and block common probes, but it cannot make public browser code secret. Keep secrets and private logic on the Rust server and never commit tokens or credentials.
