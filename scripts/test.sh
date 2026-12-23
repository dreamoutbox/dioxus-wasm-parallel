#!/usr/bin/env bash
# Runs unit tests for the shared crate and clippy across the workspace.
#
# Usage examples:
#   ./scripts/test.sh

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

cd "$PROJECT_ROOT"

cargo nextest run --test-threads 1 --fail-fast -p shared
cargo clippy --workspace --all-targets
