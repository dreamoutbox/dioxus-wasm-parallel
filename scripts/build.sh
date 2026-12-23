#!/usr/bin/env bash
# Builds all three WASM bundles (gloo-worker-bin, app, rayon-worker), runs
# wasm-bindgen with --target web, and copies static web assets into dist/.
#
# Usage examples:
#   ./scripts/build.sh           # release build (default)
#   ./scripts/build.sh --debug   # debug build

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

PROFILE_FLAG="--release"
PROFILE_DIR="release"

if [ "$#" -gt 1 ]; then
  echo "Usage: $0 [--debug]" >&2
  exit 1
fi

if [ "$#" -eq 1 ]; then
  case "$1" in
    --debug)
      PROFILE_FLAG=""
      PROFILE_DIR="debug"
      ;;
    --release)
      PROFILE_FLAG="--release"
      PROFILE_DIR="release"
      ;;
    *)
      echo "Unknown option: $1" >&2
      echo "Usage: $0 [--debug]" >&2
      exit 1
      ;;
  esac
fi

cd "$PROJECT_ROOT"

echo "Building WASM bundles ($PROFILE_DIR profile)..."

rm -rf dist/pkg dist/web
mkdir -p dist/pkg/gloo_worker dist/pkg/app dist/pkg/rayon_worker dist/web

# 1. gloo-worker-bin
echo "[1/3] Building gloo-worker-bin..."
# shellcheck disable=SC2086
cargo build -p gloo-worker-bin --bin gloo-worker-bin --target wasm32-unknown-unknown $PROFILE_FLAG

GLOO_WASM_DIR="target/wasm32-unknown-unknown/$PROFILE_DIR"
if [ -f "$GLOO_WASM_DIR/gloo-worker-bin.wasm" ]; then
  GLOO_WASM="$GLOO_WASM_DIR/gloo-worker-bin.wasm"
elif [ -f "$GLOO_WASM_DIR/gloo_worker_bin.wasm" ]; then
  GLOO_WASM="$GLOO_WASM_DIR/gloo_worker_bin.wasm"
else
  echo "Error: gloo-worker-bin wasm artifact not found in $GLOO_WASM_DIR" >&2
  exit 1
fi

wasm-bindgen --target web --out-name gloo_worker_bin --out-dir dist/pkg/gloo_worker "$GLOO_WASM"

# 2. app
echo "[2/3] Building app..."
# shellcheck disable=SC2086
cargo build -p app --target wasm32-unknown-unknown $PROFILE_FLAG
wasm-bindgen --target web --out-dir dist/pkg/app "target/wasm32-unknown-unknown/$PROFILE_DIR/app.wasm"

# 3. rayon-worker
echo "[3/3] Building rayon-worker (nightly + atomics + build-std)..."
# shellcheck disable=SC2086
RUSTFLAGS="-C target-feature=+atomics,+bulk-memory,+mutable-globals -C link-args=--shared-memory -C link-args=--import-memory -C link-args=--max-memory=1073741824 -C link-args=--export=__wasm_init_tls -C link-args=--export=__tls_size -C link-args=--export=__tls_align -C link-args=--export=__tls_base" \
  rustup run nightly cargo build \
  --manifest-path crates/rayon-worker/Cargo.toml \
  --target wasm32-unknown-unknown \
  --target-dir target/rayon \
  $PROFILE_FLAG \
  -Z build-std=panic_abort,std

wasm-bindgen --target web --out-dir dist/pkg/rayon_worker "target/rayon/wasm32-unknown-unknown/$PROFILE_DIR/rayon_worker.wasm"

# 4. Copy static web assets
echo "Copying static web assets..."
cp web/index.html dist/index.html
cp web/_headers dist/_headers
cp web/*.css dist/web/
cp web/*.js dist/web/

echo ""
echo "Build complete. Artifacts in dist/:"
ls -lh dist/index.html dist/_headers dist/web/ \
  dist/pkg/app/app_bg.wasm \
  dist/pkg/gloo_worker/gloo_worker_bin_bg.wasm \
  dist/pkg/rayon_worker/rayon_worker_bg.wasm
