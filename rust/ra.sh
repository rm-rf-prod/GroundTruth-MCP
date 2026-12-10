#!/usr/bin/env bash
# Runs rust-anything with the hermetic environment every app case expects.
# Cases inherit this environment (README examples have no env of their own),
# so record, replay and the front door must all go through this script.
# Every `app` call runs without network, as the recording did: `record` through
# its own --sandbox, the rest inside bwrap. Run `cargo fetch` in rust/app first.
set -euo pipefail
# The fixture paths below are relative on purpose: each case runs in a fresh copy.
[[ -f rust/ra.sh ]] || { echo "ra.sh: run it from the repository root" >&2; exit 2; }
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
# rust-anything builds in $HOME/.cache/rust-anything/target unless told: keep that out of the fixture HOME below.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/rust-anything/target}"
export HOME=rust/fixtures/home
export GT_CACHE_DIR=rust/fixtures/gt-cache
export GT_NO_UPDATE_CHECK=1
export GT_NO_WATERMARK=1
export GT_LOG_LEVEL=error
export GT_CACHE_TTL_MS=999999999999
export GT_SWR_STALE_TTL_MS=999999999999
if [[ "${1:-}" == app ]]; then
  if [[ " $* " == *" record "* ]]; then
    [[ " $* " == *" --sandbox "* ]] || { echo "ra.sh: app record needs --sandbox" >&2; exit 2; }
    exec rust-anything "$@"
  fi
  export CARGO_NET_OFFLINE=true
  exec bwrap --dev-bind / / --unshare-net rust-anything "$@"
fi
exec rust-anything "$@"
