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

## Experimental CEF window (Linux)

The CEF executable is feature-gated because the first build downloads a large Chromium Embedded Framework distribution. Install Linux dependencies first, then build:

```bash
bash scripts/install-linux-deps.sh
cargo build --features cef-runtime --bin rust-browser-cef
```

First export the matching CEF runtime with the official cef-rs utility (the runtime archive is large):

```bash
git clone --depth 1 --branch cef-v158.1.1+158.0.7 https://github.com/tauri-apps/cef-rs.git /tmp/cef-rs
cd /tmp/cef-rs
cargo run -p export-cef-dir -- --force "$HOME/.local/share/cef"

cd ~/Browser
export CEF_PATH="$HOME/.local/share/cef"
export LD_LIBRARY_PATH="$CEF_PATH:$LD_LIBRARY_PATH"
cargo run --features cef-runtime --bin rust-browser-cef -- --url=https://example.com
```

The current CEF window displays Chromium content only. It does not yet have an address bar, tabs, or a live adblock callback. The development executable currently disables the CEF sandbox; do not treat it as a production-ready browser. See `docs/CEF_INTEGRATION.md`.

## Roadmap

- [x] Rust workspace and module boundaries
- [x] Adblock engine wrapper using Brave's `adblock-rust`
- [x] Basic allow/block tests
- [x] Experimental CEF runtime initialization and Chromium content window (feature-gated; not yet validated on the maintainer's machine)
- [ ] CEF network request interception (policy adapter exists, callback registration pending)
- [ ] Browser toolbar/address bar and navigation controls
- [ ] Cosmetic filtering and scriptlet/resource support
- [ ] Filter-list downloader, validation and atomic updates
- [ ] Cookie controls, history, bookmarks and settings UI

A testable CEF request-policy adapter now lives in `src/cef/mod.rs`. It is not yet registered with Chromium, so it does not intercept live browser traffic. See [`docs/CEF_INTEGRATION.md`](docs/CEF_INTEGRATION.md) and [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
