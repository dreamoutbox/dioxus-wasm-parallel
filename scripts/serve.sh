#!/usr/bin/env bash
# Starts the local COOP/COEP static server for dist/ via scripts/serve.py.
#
# Usage examples:
#   ./scripts/serve.sh              # listens on port 8080
#   PORT=9090 ./scripts/serve.sh    # listens on port 9090

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

exec python3 "$SCRIPT_DIR/serve.py" "${PORT:-8080}"
