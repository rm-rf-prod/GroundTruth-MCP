#!/usr/bin/env bash
# rust-anything for the HTTP mode harness: same hermetic env as ../ra.sh, paths relative to this folder.
# Every `app` call, record included, runs inside bwrap without network (--sandbox cannot
# combine with --http; loopback inside the namespace is shared with the server).
set -euo pipefail
[[ -f ra-http.sh ]] || { echo "ra-http.sh: run it from rust/http-harness" >&2; exit 2; }
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export HOME=fixtures/home
export GT_CACHE_DIR=fixtures/gt-cache
export GT_NO_UPDATE_CHECK=1
export GT_NO_WATERMARK=1
export GT_LOG_LEVEL=error
export GT_CACHE_TTL_MS=999999999999
export GT_SWR_STALE_TTL_MS=999999999999
if [[ "${1:-}" == app ]]; then
  export CARGO_NET_OFFLINE=true
  exec bwrap --dev-bind / / --unshare-net rust-anything "$@"
fi
exec rust-anything "$@"
