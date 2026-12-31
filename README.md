# Aether

A minimal Rust + Axum website for 431tf.

## Configuration

The Rust WAF requires **no API keys, Redis, Upstash account, or manual secret setup**. A cryptographically random 256-bit signing secret is generated during the build and embedded into that deployment's server binary. It is not committed to the repository. Existing non-WAF site integrations are unchanged.

## Built-in Rust WAF

- Build-generated 256-bit secret for HMAC-SHA256 challenge signing.
- Browser verification challenge with IP and User-Agent binding, five-minute expiry, nonce, and a stronger proof-of-work target (one valid result per 8,192 attempts on average).
- Explicit rejection of common command-line HTTP clients, headless browsers, automation frameworks, scraping libraries, and automation-marked request headers.
- Tighter page/API request budgets and expanded secret, framework, diagnostics, and repository probe detection.
- Social preview bots receive only a small Open Graph metadata document and the chosen preview image, not the full website source.
- HttpOnly, SameSite=Strict session cookie; Secure on HTTPS.
- One-time challenge replay cache with bounded memory and expiry.
- Sharded, per-client token-bucket limits with separate budgets for page views, assets, API routes, lyrics lookups, Last.fm requests, and challenge verification.
- Six failed challenge submissions within five minutes trigger a ten-minute per-client verification block.
- Request method allowlist, strict verification body-size limit, header-size budget, cookie-size cap, and content-length validation.
- Path canonicalization through repeated percent-decoding, malformed-escape rejection, backslash normalization, traversal and control-character rejection.
- Scanner and secret-file probe detection for common repository, cloud credential, admin, debug, backup, and framework paths.
- Query-string inspection for common SQL injection, XSS, traversal, command-injection, and local-file inclusion signatures.
- Strict Host authority, User-Agent, Origin, and Fetch Metadata validation for challenge submission.
- Per-response HMAC-derived CSP nonces; inline scripts no longer rely on `unsafe-inline` in the Vercel handler.
- Defensive response headers: CSP, HSTS, frame denial, MIME sniffing prevention, referrer and permissions policies.
- Additional edge-level deny rules in `vercel.json` for common secret-file, repository, backup, and administration probes.
- Structured security events with a truncated SHA-256 client tag instead of raw IP addresses.
- Generic rejection responses to avoid disclosing detection details.

## Deployment notes

No environment variables are required by the WAF. Each deployment gets its own build-generated signing key. The Rust token buckets and replay prevention are process-local and therefore scoped to each warm server instance; they are not globally synchronized across separate Vercel instances. For shared edge enforcement, configure Vercel Firewall rate-limit rules in the project dashboard as well. Vercel's rate-limit counters are region-scoped, and its platform-level DDoS mitigation remains outside the Rust application.

The browser challenge discourages basic scripts and commodity scanners. It is not a guarantee against sophisticated automation, distributed attacks, compromised browsers, or volumetric traffic that saturates the platform before requests reach Rust.

## Build and test

```sh
cargo check --bin main
cargo check --bin aether-site
cargo test --bin aether-site
```
