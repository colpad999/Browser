# CEF integration status

## Implemented in this milestone

- Rust-side request policy adapter in src/cef/mod.rs.
- Mapping of CEF-style resource categories to adblock-rust request types.
- Deterministic Cancel or Continue decisions.
- Tests for resource mapping and filter decisions.

The adapter is independent of CEF FFI so filtering policy can be tested without
downloading or loading Chromium.

## Still missing

The repository now contains an experimental CEF bootstrap and a basic Chromium
content window. It does not yet contain an address bar, tab strip, navigation
toolbar, or a registered CEF resource request handler. The request-policy
adapter is not yet called by Chromium and therefore does not block live page
traffic.

## Integration constraints

The intended Rust binding is tauri-apps/cef-rs:
https://github.com/tauri-apps/cef-rs

CEF callbacks run on CEF-managed threads. The adblock-rust Engine is !Send and
!Sync, so it must not be moved into an arbitrary callback thread. The CEF
integration must use a thread-owned filter service and a carefully designed
message-passing boundary, or initialize and access the filter engine on its
designated owner thread.

## Linux prerequisites

Run:

    bash scripts/install-linux-deps.sh

CEF binaries are large and version-coupled to the Rust bindings. They are not
vendored into this repository. The project pins the optional Rust binding to
cef 158.1.1. Use the matching cef-rs release tooling to export a shared runtime
directory, then set CEF_PATH and LD_LIBRARY_PATH. The official cef-rs README
documents this workflow:
https://github.com/tauri-apps/cef-rs

The next milestone is to add browser chrome (address bar and navigation),
register the resource request handler, and package the CEF helper and sandbox
correctly.

## Validation

    cargo test
    cargo run -- status

These commands validate the Rust core only, not a CEF runtime.

## Experimental CEF window milestone

An optional `cef-runtime` Cargo feature and `rust-browser-cef` binary now
bootstrap the CEF browser process, route CEF subprocess invocations through
`execute_process`, initialize CEF, create a Views-based browser window, and
shut CEF down after the message loop exits. The binary accepts a `--url=`
switch and defaults to `https://example.com/`.

Build:

    cargo build --features cef-runtime --bin rust-browser-cef

First export the matching CEF runtime using the official cef-rs workspace
tooling (the archive is large and may require around a gigabyte of temporary
disk space):

    git clone --depth 1 --branch cef-v158.1.1+158.0.7 https://github.com/tauri-apps/cef-rs.git /tmp/cef-rs
    cd /tmp/cef-rs
    cargo run -p export-cef-dir -- --force "$HOME/.local/share/cef"

Then run the browser from this repository:

    cd ~/Browser
    export CEF_PATH="$HOME/.local/share/cef"
    export LD_LIBRARY_PATH="$CEF_PATH:$LD_LIBRARY_PATH"
    cargo run --features cef-runtime --bin rust-browser-cef -- --url=https://example.com

This is an experimental runtime/window milestone, not a finished browser:
there is no address bar, tab strip, navigation toolbar, or registered
`ResourceRequestHandler` yet. The current development bootstrap sets
`no_sandbox = 1`; production packaging must enable and correctly install the
CEF sandbox helper before being considered safe for general use. The CEF
distribution is large and the first feature build can take substantial time
and disk space.
