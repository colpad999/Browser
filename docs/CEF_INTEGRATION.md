# CEF integration status

## Implemented in this milestone

- Rust-side request policy adapter in src/cef/mod.rs.
- Mapping of CEF-style resource categories to adblock-rust request types.
- Deterministic Cancel or Continue decisions.
- Tests for resource mapping and filter decisions.

The adapter is independent of CEF FFI so filtering policy can be tested without
downloading or loading Chromium.

## Still missing

This repository does not yet ship a CEF browser window, a CEF subprocess, or a
registered CEF resource request handler. The adapter is not yet called by
Chromium and therefore does not block live page traffic. There is also no
graphical browser UI yet.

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
vendored into this repository. The next milestone must pin a cef-rs release,
package its runtime and helper process, register the request handler, and
create the native window.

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

Run after setting `CEF_PATH` and `LD_LIBRARY_PATH` to the extracted CEF
distribution:

    cargo run --features cef-runtime --bin rust-browser-cef -- --url=https://example.com

This is an experimental runtime/window milestone, not a finished browser:
there is no address bar, tab strip, navigation toolbar, or registered
`ResourceRequestHandler` yet. The current development bootstrap sets
`no_sandbox = 1`; production packaging must enable and correctly install the
CEF sandbox helper before being considered safe for general use. The CEF
distribution is large and the first feature build can take substantial time
and disk space.
