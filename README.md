# Aether

A minimal Rust + Axum website for 431tf.

## Configuration

The Rust WAF requires **no API keys, Redis, Upstash account, or manual secret setup**. A cryptographically random 256-bit signing secret is generated during the build and embedded into that deployment's server binary. It is not committed to the repository. Existing non-WAF site integrations are unchanged.

## Built-in Rust WAF

- Build-generated 256-bit secret for HMAC-SHA256 challenge signing.
- Browser verification challenge with IP and User-Agent binding, five-minute expiry, nonce, and proof-of-work.
- HttpOnly, SameSite=Strict session cookie; Secure on HTTPS.
- One-time challenge replay cache with bounded memory and expiry.
- Per-client, per-route-group burst and sustained rate limits, with bounded state and stale-entry cleanup.
- Request method allowlist and strict body-size limit on the verification endpoint.
- Path canonicalization through repeated percent-decoding, backslash normalization, traversal and control-character rejection.
- Scanner and secret-file probe detection for common repository, cloud credential, admin, debug, backup, and framework paths.
- Query-string inspection for common SQL injection, XSS, traversal, command-injection, and local-file inclusion signatures.
- Host, User-Agent, Origin, and Fetch Metadata validation for challenge submission.
- Defensive response headers: CSP, HSTS, frame denial, MIME sniffing prevention, referrer and permissions policies.
- Structured security events with a truncated SHA-256 client tag instead of raw IP addresses.
- Generic rejection responses to avoid disclosing detection details.

## Deployment notes

No environment variables are required by the WAF. Each deployment gets its own build-generated signing key. Rate limits and replay prevention are in-memory and therefore scoped to each warm server instance; they are not globally synchronized across separate Vercel instances. This is the trade-off for removing external storage and credentials. Vercel's built-in network-level DDoS protection remains outside the Rust application and cannot be replaced by application code.

The browser challenge discourages basic scripts and commodity scanners. It is not a guarantee against sophisticated automation, distributed attacks, compromised browsers, or volumetric traffic that saturates the platform before requests reach Rust.

## Build and test

```sh
cargo check --bin main
cargo check --bin aether-site
cargo test --bin aether-site
```
