#!/usr/bin/env bash
# Installs required Rust toolchains, targets, and wasm-bindgen-cli on CI
# (such as Cloudflare Pages Git-connected builds), then runs scripts/build.sh.
#
# Cloudflare Pages settings:
#   Build command:          ./scripts/cf-build.sh
#   Build output directory: dist
#
# Usage examples:
#   ./scripts/cf-build.sh

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WASM_BINDGEN_VERSION="0.2.129"

if [ -d "$HOME/.cargo/bin" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

if ! command -v rustup >/dev/null 2>&1; then
  echo "Installing rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  export PATH="$HOME/.cargo/bin:$PATH"
fi

echo "Ensuring Rust stable target wasm32-unknown-unknown..."
rustup target add wasm32-unknown-unknown --toolchain stable

echo "Ensuring Rust nightly toolchain with rust-src and wasm32-unknown-unknown..."
rustup toolchain install nightly --profile minimal --component rust-src --target wasm32-unknown-unknown

CURRENT_WB_VERSION=""
if command -v wasm-bindgen >/dev/null 2>&1; then
  CURRENT_WB_VERSION="$(wasm-bindgen --version | awk '{print $2}')"
fi

if [ "$CURRENT_WB_VERSION" != "$WASM_BINDGEN_VERSION" ]; then
  echo "Installing wasm-bindgen-cli ${WASM_BINDGEN_VERSION} (found: ${CURRENT_WB_VERSION:-none})..."
  cargo install wasm-bindgen-cli --version "$WASM_BINDGEN_VERSION" --locked --force
fi

exec "$SCRIPT_DIR/build.sh"
