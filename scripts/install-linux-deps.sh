#!/usr/bin/env bash
set -euo pipefail
if ! command -v apt-get >/dev/null 2>&1; then
  echo "Debian/Ubuntu-based Linux is required for this helper." >&2
  exit 1
fi
sudo apt-get update
sudo apt-get install -y build-essential clang cmake ninja-build pkg-config libssl-dev \
  libgtk-3-dev libx11-dev libxcomposite-dev libxdamage-dev libxext-dev \
  libxfixes-dev libxrandr-dev libgbm-dev libasound2-dev libatk1.0-dev \
  libatk-bridge2.0-dev libcups2-dev libdrm-dev libxkbcommon-dev \
  libpango1.0-dev libcairo2-dev libnss3-dev libxshmfence-dev
if command -v rustc >/dev/null 2>&1; then
  rustc --version
  cargo --version
else
  echo "Rust stable is not installed. Install it from https://rustup.rs, then rerun."
fi
