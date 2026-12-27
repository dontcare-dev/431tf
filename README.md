# Aether

A minimal Rust + Axum website for 431tf with Last.fm and project images.

## Environment variables

- `LASTFM_API_KEY`
- `AETHER_WAF_SECRET` — random secret of at least 32 characters
- `UPSTASH_REDIS_REST_URL` and `UPSTASH_REDIS_REST_TOKEN` — recommended for cross-instance limits and replay prevention

Do not commit secrets. The site fails closed if `AETHER_WAF_SECRET` is missing or too short. If both Redis credentials are present, Redis is required for distributed rate limiting and replay protection; a Redis outage produces a temporary security-backend error instead of silently switching to weaker local controls. If neither is configured, the app uses per-instance memory fallbacks, which are not global across Vercel instances. Supplying only one Redis variable is treated as a configuration error.

## WAF controls

- HMAC-SHA256 signed, IP and User-Agent-bound browser challenges with five-minute expiry and unique nonces.
- Fixed 20-bit proof of work remains unchanged for normal visitors. Strictness is applied through rate controls and request rejection rather than making every phone do more work.
- One-time challenge consumption: Redis `SET NX EX` when configured; bounded local replay cache otherwise.
- Two-window rate limiting: a 10-second burst window plus a 60-second sustained window, split into page, API, asset and verification groups. Redis checks both counters atomically with one Lua script.
- Current limits per client IP: verification 2 per 10 seconds / 5 per minute; API 3 / 12; assets 24 / 180; page requests 6 / 30.
- Path inspection decodes up to three rounds of percent encoding, normalizes backslashes, and rejects traversal, control characters and common scanner targets.
- Verification validates same-origin and Fetch Metadata, token length, User-Agent length and proof before issuing a five-minute HttpOnly, Secure-on-HTTPS, SameSite=Strict cookie.
- Security rejections emit structured server logs with a truncated hash of the client IP rather than the raw address.
- Method restrictions, body-size limits, no-store behavior and defensive browser security headers remain enabled.

These counters are keyed by client IP. Shared networks can therefore share a quota; the asset budget is deliberately higher to reduce false positives from normal page loads.

## Vercel edge protection

`vercel.json` now includes two edge WAF rules before the Rust rewrite:

- Deny direct probes for common private/configuration paths such as `.git`, `.env`, `.aws`, WordPress admin, phpMyAdmin and actuator endpoints.
- Challenge obvious command-line/scraper User-Agent strings (`curl`, `wget`, `python-requests`, `scrapy`, `httpx`, `aiohttp`) rather than rejecting them outright. Normal browser traffic does not match this rule.

Vercel's `vercel.json` WAF route configuration supports `challenge` and `deny`; dashboard-only actions such as `log`, `bypass` and `redirect` are not supported in that file. Review the deployment's Firewall traffic after publishing and tune any false positives. See [Vercel WAF custom rules](https://vercel.com/docs/security/vercel-waf/custom-rules).

Still configure Vercel Firewall in the project dashboard for managed rules, platform DDoS controls, bot visibility and route-specific edge rate limits. Start custom dashboard rules in **Log** mode, observe traffic, then move suitable rules to **Challenge** or **Deny**. Keep asset budgets more generous than API and verification limits.

Connect Upstash Redis to the Vercel project and add both Redis REST variables to the Production environment (and Preview/Development if used). Redeploy after configuring them. Until then, distributed counters and globally shared replay prevention are not active.

The browser challenge adds friction to basic automation; it is not a guarantee against real-browser automation or copying publicly served content.

## Build and test

```sh
cargo check --bin main
cargo check --bin aether-site
cargo test --bin aether-site
```

Spotube scrobbles appear after its scrobble threshold; the currently-playing marker appears only when Last.fm receives now-playing data.
