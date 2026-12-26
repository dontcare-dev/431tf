# Aether

A minimal Rust + Axum personal site for 431tf, with project imagery, a Last.fm music panel, and an Aether company section.

## Vercel

The Vercel Rust function is `api/main.rs`. The root `vercel.json` rewrites requests to that Axum router.

Set this environment variable in Vercel:

- `LASTFM_API_KEY` — an API key for the Last.fm read API.

The key is read by the server only and is never sent to the browser. The site requests the public recent-tracks feed for the Last.fm user `Nyxieepie`.

## Run locally

Requirements: stable Rust and Cargo.

```sh
LASTFM_API_KEY=your_key cargo run --bin main
```

Open the URL printed by the local Vercel runtime, or use `npx vercel@latest dev` for the same function routing as deployment.

## Music status

The page polls Last.fm every 60 seconds and shows the most recent scrobble, album artwork, and a short recent-plays list. It recognises Last.fm's `nowplaying` flag when the player sends one. Spotube currently submits scrobbles after its listen threshold and does not submit Last.fm now-playing updates, so Spotube tracks appear after they are scrobbled rather than instantly.

## Stack

- Rust + Axum + Vercel Rust runtime
- Last.fm `user.getRecentTracks` endpoint
- Lanyard removed from the page
- Chewy as the site's only typeface
- Aether logo embedded in the document
- Project artwork served from the Rust function

## WAF

The middleware allows GET and HEAD, blocks common scanner paths, limits request volume per function instance, and adds security headers. The limiter is in-memory and per instance, not distributed. Use Vercel Firewall for edge-level protection.
