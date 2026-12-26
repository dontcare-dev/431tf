# Aether

A minimal dark personal website for Nyx, served by a Rust Axum application.

## Stack

- Rust + Axum server
- Custom in-process request filter and per-IP rate limiter
- Live Discord presence and Spotify activity through Lanyard
- Chewy is the only website typeface
- The Aether mark is embedded as a Base64 WebP data URI for the header and favicon

## Run locally

Requirements: Rust stable and Cargo.

    cargo run

Open http://localhost:3000.

The server reads PORT (default 3000). TRUST_PROXY_HEADERS is disabled by default. Set TRUST_PROXY_HEADERS=1 only when every request reaches the app through a trusted reverse proxy that overwrites forwarding headers and direct origin access is blocked.

## Docker

    docker build -t aether-site .
    docker run --rm -p 3000:3000 aether-site

## Lanyard

The page subscribes to Discord user ID 1516912322512158875 through the public Lanyard WebSocket, using the documented subscribe_to_ids payload and handling the keyed INIT_STATE response. The Discord account must join the [Lanyard Discord server](https://discord.com/servers/819285379982557265) for presence data to be available. The browser connects directly to Lanyard; no Discord bot token or API key is stored in this repository.

## Custom Rust WAF

The middleware currently:

- Allows only GET and HEAD requests.
- Rejects common scanner, traversal, and secret-file paths.
- Rejects declared request bodies larger than 16 KiB.
- Limits each client IP to 120 requests per 60-second window.
- Adds a Content Security Policy and security-related response headers.
- Uses the socket peer address unless trusted-proxy mode is explicitly enabled.

This is a lightweight application-layer filter, not a replacement for a maintained edge WAF, DDoS protection, TLS termination, origin firewall rules, or monitoring. The rate limiter is in-memory and resets on restart; multiple server replicas each have their own counters. For a public deployment, put the app behind a trusted reverse proxy or edge provider, block direct access to the origin, and only then enable TRUST_PROXY_HEADERS.

The robots.txt route disallows crawling as a courtesy to compliant crawlers. It is not an access-control mechanism.

## Important source-code limitation

A website must send its HTML, CSS, and browser JavaScript to visitors. Those client-side files can be inspected or copied by anyone who can load the page. The WAF can reduce automated scraping and block common probes, but it cannot make public browser code secret. Keep secrets and private logic on the Rust server and never commit tokens or credentials.
