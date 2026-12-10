//! Fake git, gh and npx for the trees: each answers from FAKE_* variables and logs to FAKE_LOG.

use gt_scripts::testkit::fake_bin;
use std::path::Path;

pub fn install_bins(dir: &Path) {
    fake_bin(
        dir,
        "git",
        r#"case "$1" in
  describe) echo "git-describe-noise" >&2; if [ -n "$FAKE_TAG" ]; then echo "$FAKE_TAG"; else exit 128; fi;;
  log) echo "git-log-noise" >&2; if [ -n "$FAKE_GIT_EXIT" ]; then exit "$FAKE_GIT_EXIT"; fi; printf '%s' "$FAKE_COMMITS";;
esac"#,
    );
    fake_bin(
        dir,
        "gh",
        r#"echo "gh-out"; echo "gh-err" >&2
echo "$1 $2 $3 $4 $5 $6" >> "$FAKE_LOG"
cp "$7" "$FAKE_LOG.notes"
if [ -n "$FAKE_GH_EXIT" ]; then exit "$FAKE_GH_EXIT"; fi
exit 0"#,
    );
    fake_bin(
        dir,
        "npx",
        r#"echo "npx-out"; echo "npx-err" >&2
echo "$@" >> "$FAKE_LOG"
f=$(printf '%s\n' "$@" | sed -n 's/^--outputFile=//p')
if [ -n "$FAKE_NPX_EXIT" ]; then exit "$FAKE_NPX_EXIT"; fi
if [ -n "$FAKE_REPORT" ]; then printf '%s' "$FAKE_REPORT" > "$f"; fi
exit 0"#,
    );
}
