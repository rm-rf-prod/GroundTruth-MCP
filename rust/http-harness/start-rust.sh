#!/usr/bin/env bash
# Starts the Rust build in HTTP mode on the port rust-anything hands over.
set -euo pipefail
: "${1:?port required}"
exec env GT_HTTP_PORT="$1" GT_HTTP_HOST=127.0.0.1 "${GT_MCP_BIN:-$(dirname "$0")/../app/target/release/gt-mcp}"
