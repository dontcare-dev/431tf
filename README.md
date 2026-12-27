# Aether

A minimal Rust + Axum website for 431tf with Last.fm and project images.

## Required Vercel environment variables

- `LASTFM_API_KEY`
- `AETHER_WAF_SECRET` — random secret with at least 32 characters
- `UPSTASH_REDIS_REST_URL` — Upstash Redis REST endpoint
- `UPSTASH_REDIS_REST_TOKEN` — Upstash Redis REST token

Never commit secrets. Redeploy after setting or rotating them. The WAF fails closed on protected routes if the signing secret is missing. When Redis credentials are configured, the WAF also fails closed if the distributed rate-limit or replay-protection store is unavailable.

## WAF layers

1. **Edge:** Vercel Firewall/Bot Protection must be enabled in the Vercel dashboard. This repository cannot publish account-level firewall rules.
2. **Distributed rate limiting:** Upstash Redis atomic counters across serverless instances, separated by page, API, asset and verification traffic. Without Redis credentials, the app falls back to per-instance limits; that is degraded protection.
3. **Challenge integrity:** HMAC-SHA256 signed, IP/User-Agent-bound proof-of-work tokens with a five-minute lifetime.
4. **Replay prevention:** Successful challenge tokens are consumed once in Redis using atomic SET NX with a five-minute expiry. Verification fails closed if Redis is not configured or unavailable.
5. **Session hardening:** HttpOnly, Secure-on-HTTPS, SameSite=Strict cookie; session lifetime matches the five-minute challenge lifetime.
6. **Request hardening:** Method allow-list, body-size limit, suspicious-path rejection, origin and Fetch Metadata checks, trusted Vercel client-IP header only, and security headers.
7. **Detection:** Vercel Firewall logs and Redis counters provide the first telemetry layer. Add alerting/retention in the provider dashboard for operational monitoring.

## Activate edge protection

In Vercel, open project **431tf → Firewall**:

- Enable Bot Protection in **Log** mode first, review false positives, then switch to **Challenge**.
- Add rate-limit rules for `/`, `/api/*`, `/assets/*`, and `/_gate/verify`; use the strictest threshold for verification and API routes.
- Enable managed rules and DDoS protection where available.
- Review and publish the rules.

Connect an Upstash Redis database to the Vercel project and add the two REST environment variables above to Production, Preview and Development. Redeploy after adding them. Until those variables are present, distributed limits and replay prevention are not active.

The browser proof-of-work is friction against basic automation, not a guarantee against a real browser or copying publicly visible content.

## Build

```sh
cargo check --bin main
cargo check --bin aether-site
cargo test --bin aether-site
```

Spotube scrobbles appear after its scrobble threshold; the currently-playing marker appears only when Last.fm receives now-playing data.
