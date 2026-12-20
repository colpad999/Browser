# Rust Browser

Privacy-focused Linux browser foundation using Rust and Chromium/CEF.

## Requirements

- Rust stable (`rustup`)
- Cargo
- Linux build tools (`build-essential`, `pkg-config`)
- CEF runtime (not bundled yet; required for the future graphical browser milestone)

## Run the core

```bash
cargo test
cargo run -- status
cargo run -- check https://ads.example/banner.js https://news.example/
```

The `check` command uses a small local test filter file at `filters/default.txt`. It is not a full EasyList/EasyPrivacy subscription and does not intercept traffic from other applications.

## Roadmap

- [x] Rust workspace and module boundaries
- [x] Adblock engine wrapper using Brave's `adblock-rust`
- [x] Basic allow/block tests
- [ ] CEF runtime initialization and Linux window
- [ ] CEF network request interception
- [ ] Cosmetic filtering and scriptlet/resource support
- [ ] Filter-list downloader, validation and atomic updates
- [ ] Cookie controls, history, bookmarks and settings UI

A testable CEF request-policy adapter now lives in `src/cef/mod.rs`. It is not yet registered with Chromium, so it does not intercept live browser traffic. See [`docs/CEF_INTEGRATION.md`](docs/CEF_INTEGRATION.md) and [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
