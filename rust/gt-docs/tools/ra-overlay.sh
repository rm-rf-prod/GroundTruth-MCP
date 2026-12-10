#!/bin/sh
# Runs `rust-anything COMMAND CRATE ...` inside an overlay of the repo whose src/services/ files are symlinks.
#
# Why: from the repo root `record` and `diff` on a unit crate over src/services/ do not finish (40+ min, 7.6 GB
# resident). Proven: the smallest folder that stalls holds github-url.ts plus fetcher.ts, doc-fetch.ts and
# resolve/llms-probe.ts as regular files; leave out any one of the three and the run takes 0.4 s. Likely cause
# (inferred, not read from the tool): those three import each other in a ring and the scan loops on it.
# Symlinked files are skipped by that scan but load normally, so the recorded values are the real files'.
# The recording's fingerprint then covers 0 files, so later edits to src/services/ are not flagged as stale.
#
# usage: ra-overlay.sh REPO OVERLAY CRATE COMMAND [args after the crate...]
# env:   RA_WRAP (default "bwrap --dev-bind / / --unshare-net"; empty for none)
# After `record` the recording files are copied back into REPO/CRATE.
set -eu
repo=$1; overlay=$2; crate=$3; command=$4; shift 4
wrap=${RA_WRAP-bwrap --dev-bind / / --unshare-net}

rm -rf "${overlay:?}"
mkdir -p "$overlay/src/services" "$overlay/rust"
for entry in node_modules package.json tsconfig.json vitest.config.mts; do
  [ -e "$repo/$entry" ] && ln -s "$repo/$entry" "$overlay/$entry"
done
ln -s "$repo/rust/fixtures" "$overlay/rust/fixtures"
for entry in "$repo"/src/*; do
  name=${entry##*/}
  [ "$name" = services ] || ln -s "$entry" "$overlay/src/$name"
done
(cd "$repo/src/services" && find . -type f) | while read -r file; do
  mkdir -p "$overlay/src/services/$(dirname "$file")"
  ln -s "$repo/src/services/${file#./}" "$overlay/src/services/${file#./}"
done
cp -a "$repo/$crate" "$overlay/$crate"
rm -rf "${overlay:?}/$crate/target" "${overlay:?}/$crate/.rust-anything"

status=0
# shellcheck disable=SC2086
(cd "$overlay" && $wrap rust-anything "$command" "$crate" "$@") || status=$?
if [ "$command" = record ] && [ "$status" -eq 0 ]; then
  cp "$overlay/$crate/cases.jsonl" "$overlay/$crate/recorded-from.json" "$repo/$crate/"
  [ -e "$overlay/$crate/test-inputs.jsonl" ] && cp "$overlay/$crate/test-inputs.jsonl" "$repo/$crate/"
fi
exit "$status"
