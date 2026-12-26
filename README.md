# Aether

A minimal Rust + Axum website for 431tf with Last.fm and project images.

## Vercel setup

Set LASTFM_API_KEY, AETHER_WAF_SECRET, and DISCORD_USER_ID in Vercel Project Settings → Environment Variables. DISCORD_USER_ID is your numeric Discord account ID used by the Lanyard presence API; LANYARD_USER_ID or LANYARD_ID are also accepted.
AETHER_WAF_SECRET must be a random secret of at least 32 characters. Never commit it to GitHub. Redeploy after adding it.
The site fails closed on protected routes if AETHER_WAF_SECRET is missing or too short.

## WAF layers

- Signed HMAC-SHA256 browser proof-of-work challenge for the HTML, Last.fm API, and project artwork.
- 30-minute HttpOnly, SameSite cookie bound to the visitor IP and User-Agent.
- Separate per-IP rate limits for pages, images, API, and challenge verification.
- Vercel client-IP headers; does not trust cf-connecting-ip supplied by visitors.
- No-store cache headers on protected responses.
- Method limits, request-size checks, suspicious-path blocking, and security headers.

The browser check adds friction to basic scripts, not a guarantee against a scraper running a real browser or copying publicly visible content. The in-memory rate limiter is per function instance, not a distributed global counter.

## Enable Vercel edge bot protection

In Vercel, open project 431tf → Firewall → Rules. Under Bot Management, set Bot Protection to Challenge (or Log first, then switch to Challenge), then Review Changes and Publish.
Add a custom rate-limit rule for the home page and /assets/*; use a tighter limit for /api/lastfm.
Vercel documents this managed Bot Protection as available on all plans. It works best when requests reach Vercel directly, not through a reverse proxy.

## Build

cargo check --bin main
cargo check --bin aether-site
cargo test --bin aether-site

Spotube scrobbles appear after its scrobble threshold; the currently-playing marker appears only when Last.fm receives now-playing data.