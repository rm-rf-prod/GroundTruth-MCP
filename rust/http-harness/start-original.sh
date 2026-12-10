#!/usr/bin/env bash
# Starts the original in HTTP mode on the port rust-anything hands over.
# /usr/bin/node, not the pnpm shim on PATH: the shim breaks when HOME points at the fixtures.
set -euo pipefail
: "${1:?port required}"
exec env GT_HTTP_PORT="$1" GT_HTTP_HOST=127.0.0.1 /usr/bin/node "$(dirname "$0")/../original/index.js"
