#!/bin/sh
# Runs `rust-anything COMMAND CRATE ...` inside an overlay of the repo in which every file under src/ is a symlink.
#
# Why: from the repo root `record` and `diff` on a unit whose import closure reaches the whole server (src/cli/,
# src/server/) read src/sources/registry.ts in a loop and do not finish (40+ min, 9 GB resident). Same stall and same
# remedy as rust/gt-docs/tools/ra-overlay.sh, which symlinks only src/services/ file by file; here the symlinks cover
# every file under src/, because a symlinked directory is still scanned. Symlinked files load normally, so the
# recorded values are the real files'. The recording's fingerprint then covers 0 files: later edits to src/ are not
# flagged as stale.
#
# usage: ra-overlay.sh REPO OVERLAY CRATE COMMAND [args after the crate...]   (COMMAND may be "build diff": the overlay is rebuilt per call)
# env:   RA_WRAP (default "bwrap --dev-bind / / --unshare-net"; empty for none)
# Sibling crates of rust/ are symlinked so path dependencies resolve; after `record` the recording files are copied back into REPO/CRATE.
set -eu
repo=$1; overlay=$2; crate=$3; command=$4; shift 4
wrap=${RA_WRAP-bwrap --dev-bind / / --unshare-net}

rm -rf "${overlay:?}"
mkdir -p "$overlay/src" "$overlay/rust"
for entry in node_modules package.json tsconfig.json vitest.config.mts; do
  [ -e "$repo/$entry" ] && ln -s "$repo/$entry" "$overlay/$entry"
done
ln -s "$repo/rust/fixtures" "$overlay/rust/fixtures"
# sibling crates the unit's Cargo.toml reaches by path
for entry in "$repo"/rust/*; do
  name=${entry##*/}
  [ "$name" = fixtures ] || [ "rust/$name" = "$crate" ] || ln -s "$entry" "$overlay/rust/$name"
done
(cd "$repo/src" && find . -type f) | while read -r file; do
  mkdir -p "$overlay/src/$(dirname "$file")"
  ln -s "$repo/src/${file#./}" "$overlay/src/${file#./}"
done
cp -a "$repo/$crate" "$overlay/$crate"
rm -rf "${overlay:?}/$crate/target" "${overlay:?}/$crate/.rust-anything"

status=0
# shellcheck disable=SC2086
for step in $command; do
  (cd "$overlay" && $wrap rust-anything "$step" "$crate" "$@") || { status=$?; break; }
done
if [ "$command" = record ] && [ "$status" -eq 0 ]; then
  cp "$overlay/$crate/cases.jsonl" "$overlay/$crate/recorded-from.json" "$repo/$crate/"
  [ -e "$overlay/$crate/test-inputs.jsonl" ] && cp "$overlay/$crate/test-inputs.jsonl" "$repo/$crate/"
fi
exit "$status"
