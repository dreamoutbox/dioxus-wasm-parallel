#!/usr/bin/env python3
"""Serve the built dist/ directory with COOP/COEP/CORP headers enabled.

Usage examples:
  ./scripts/serve.py        # serves on http://127.0.0.1:8080
  ./scripts/serve.py 9090   # serves on http://127.0.0.1:9090
"""

from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import functools
import mimetypes
import sys

DEFAULT_HOST = "127.0.0.1"
DEFAULT_PORT = 8080

EXTRA_MIME_TYPES = {
    ".wasm": "application/wasm",
    ".js": "application/javascript",
    ".mjs": "application/javascript",
    ".css": "text/css",
    ".html": "text/html",
    ".json": "application/json",
}


def register_mime_types() -> None:
    for ext, mime in EXTRA_MIME_TYPES.items():
        mimetypes.add_type(mime, ext)


class CrossOriginIsolatedHandler(SimpleHTTPRequestHandler):
    """HTTP handler attaching COOP/COEP/CORP and no-store headers to every response."""

    extensions_map = {
        **SimpleHTTPRequestHandler.extensions_map,
        **EXTRA_MIME_TYPES,
    }

    def end_headers(self) -> None:
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cross-Origin-Resource-Policy", "same-origin")
        self.send_header("Cache-Control", "no-store")
        super().end_headers()


def main() -> int:
    register_mime_types()

    port = DEFAULT_PORT
    if len(sys.argv) > 2:
        print(f"Usage: {sys.argv[0]} [port]", file=sys.stderr)
        return 1
    if len(sys.argv) == 2:
        try:
            port = int(sys.argv[1])
        except ValueError:
            print(f"Invalid port: {sys.argv[1]}", file=sys.stderr)
            return 1

    dist_dir = Path(__file__).resolve().parent.parent / "dist"
    if not dist_dir.is_dir():
        print(
            f"Error: {dist_dir} does not exist. Run ./scripts/build.sh first.",
            file=sys.stderr,
        )
        return 1

    handler = functools.partial(CrossOriginIsolatedHandler, directory=str(dist_dir))
    server = ThreadingHTTPServer((DEFAULT_HOST, port), handler)
    print(f"Serving {dist_dir} at http://{DEFAULT_HOST}:{port} (COOP/COEP enabled)")

    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nShutting down server.")
    finally:
        server.server_close()

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
