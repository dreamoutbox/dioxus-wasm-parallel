#!/usr/bin/env bash
# Builds dist/ (unless --skip-build is passed) and deploys it to Cloudflare Pages
# using Wrangler (prefers a local wrangler binary, falls back to pnpm dlx wrangler).
#
# Usage examples:
#   ./scripts/cf-deploy.sh
#   ./scripts/cf-deploy.sh --skip-build
#   CF_PAGES_PROJECT=my-project ./scripts/cf-deploy.sh
#   ./scripts/cf-deploy.sh --branch=preview

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
PROJECT_NAME="${CF_PAGES_PROJECT:-dioxus-wasm-parallel}"

SKIP_BUILD=0
EXTRA_ARGS=()

for arg in "$@"; do
  if [ "$arg" = "--skip-build" ]; then
    SKIP_BUILD=1
  else
    EXTRA_ARGS+=("$arg")
  fi
done

cd "$PROJECT_ROOT"

if [ "$SKIP_BUILD" -eq 0 ]; then
  "$SCRIPT_DIR/build.sh"
fi

if command -v wrangler >/dev/null 2>&1; then
  exec wrangler pages deploy dist --project-name "$PROJECT_NAME" "${EXTRA_ARGS[@]}"
fi

exec pnpm dlx wrangler pages deploy dist --project-name "$PROJECT_NAME" "${EXTRA_ARGS[@]}"
