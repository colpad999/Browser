# Rust Browser architecture

## Goal
Linux desktop browser with Chromium rendering and Rust-owned browser services.

## Components

- `browser/`: tab and navigation domain models.
- `blocker/`: wrapper around Brave `adblock-rust`. A CEF request handler will call this before a network resource is allowed to load.
- `privacy/`: cookie, tracker and permission policy interfaces.
- `platform/`: boundary for CEF lifecycle and callbacks.
- `filters/`: local filter lists. The included file is only a tiny test fixture.

## Chromium integration plan

1. Obtain a matching CEF binary distribution and its Resources files.
2. Add Rust CEF bindings and build configuration matching that CEF branch.
3. Initialize CEF on its required threads and processes.
4. Implement CEF client/request-handler callbacks. For each resource request, pass the URL, initiator URL, resource type and method to the adblock engine, then cancel blocked requests.
5. Add cookie and permission handlers, navigation callbacks, downloads and a desktop window/UI shell.
6. Package `libcef.so`, `Resources/`, locale data and sandbox support correctly.

CEF is multi-process and thread-sensitive. Do not call CEF APIs from arbitrary Rust threads. `adblock::Engine` is `!Send` and `!Sync`; keep it on a designated owner thread or use a deliberate message-passing design.

## Current status

This is a Rust core scaffold and adblock CLI test harness, not yet a graphical browser. CEF binaries, callbacks, window management, filter-list updater, cosmetic injection and persistent browser data remain future milestones.


## Request policy adapter

`src/cef/mod.rs` provides resource-type mapping and a testable `RequestGate` that returns Cancel or Continue using the adblock engine. This is the policy layer only; a real CEF `ResourceRequestHandler`, CEF runtime bootstrap, subprocess, and desktop window are not yet wired. See `docs/CEF_INTEGRATION.md`.
