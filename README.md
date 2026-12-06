# Irshad Lab (`irshadlab.org`)

Official website for **Irshad Lab** — an independent Research & Development laboratory focused on zero-infrastructure communications, cryptographic sovereignty, and delay-tolerant autonomous routing (home of **SIAR**).

Built with **Rust** (**Axum** + **Askama** + **HTMX**) compiled to WebAssembly (`wasm32-unknown-unknown`) and hosted at **$0/month** on **Cloudflare Workers** (Free Plan).

## Stack

- **Axum** (`0.8`, `default-features = false`) — edge HTTP routing inside Cloudflare Workers (`worker` crate `http` integration)
- **Askama** (`0.13`) — compile-time checked HTML templates (`templates/`)
- **HTMX** (`2.0.4`) — server-rendered HTML fragment swaps (e.g., `/layers/{id}` in the 5-Layer Architecture Explorer)
- **Cloudflare Workers + Static Assets** — serves `public/` (`styles.css`, `mesh.js`, `robots.txt`, `sitemap.xml`) from the edge and routes dynamic requests to the Rust WASM worker

## Local Development

Prerequisites:
- Rust toolchain with `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- `worker-build` (`cargo install worker-build`)
- `wrangler` CLI (Cloudflare Workers CLI)

Run locally with Wrangler:

```bash
wrangler dev
```

Check / build the WASM target:

```bash
cargo check --target wasm32-unknown-unknown
worker-build --release
```

## Free Hosting on Cloudflare Workers ($0/month)

1. Push this repository to GitHub.
2. In **Cloudflare Dashboard → Workers & Pages → Create → Workers → Connect to Git**, select the repository, or deploy via the included `.github/workflows/deploy.yml` by adding `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` to your GitHub repository secrets.
3. Under **Worker Settings → Domains & Routes**, add custom domain `irshadlab.org` — Cloudflare configures DNS and SSL automatically.
