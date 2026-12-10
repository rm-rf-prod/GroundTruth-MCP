use super::*;
use crate::testkit::{self, capture};

fn files() -> tempfile::TempDir {
    testkit::tree(&[
        ("docs/private/registry.ts", "private registry"),
        ("src/sources/registry.ts", "public registry"),
        ("src/tools/search.ts", "public search"),
    ])
}

#[test]
fn swap_backs_up_and_skips_what_is_missing() {
    let dir = files();
    let env = testkit::env(dir.path(), None);
    let (code, out, _) = capture(|io| crate::env::finish(io, |io| swap(&env, io)));
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "swap: src/sources/registry.ts <- docs/private/registry.ts\nswap: docs/private/search.ts not found \u{2014} skipping (public registry will be used)\n"
    );
    assert_eq!(
        testkit::read(dir.path(), "src/sources/registry.ts"),
        "private registry"
    );
    assert_eq!(
        testkit::read(dir.path(), "src/sources/registry.ts.pub"),
        "public registry"
    );
    assert!(!dir.path().join("src/tools/search.ts.pub").exists());
}

#[test]
fn revert_restores_and_removes_the_backup() {
    let dir = files();
    let env = testkit::env(dir.path(), None);
    capture(|io| crate::env::finish(io, |io| swap(&env, io)));
    let (code, out, _) = capture(|io| crate::env::finish(io, |io| revert(&env, io)));
    assert_eq!(
        (code, out.as_str()),
        (0, "revert: src/sources/registry.ts restored\n")
    );
    assert_eq!(
        testkit::read(dir.path(), "src/sources/registry.ts"),
        "public registry"
    );
    assert!(!dir.path().join("src/sources/registry.ts.pub").exists());
    let (_, again, _) = capture(|io| crate::env::finish(io, |io| revert(&env, io)));
    assert_eq!(again, "");
}

#[test]
fn a_missing_public_file_is_an_error() {
    let dir = testkit::tree(&[("docs/private/registry.ts", "p")]);
    let env = testkit::env(dir.path(), None);
    let (code, _, err) = capture(|io| crate::env::finish(io, |io| swap(&env, io)));
    assert_eq!(code, 1);
    assert!(
        err.starts_with("Error: ENOENT: no such file or directory, copyfile"),
        "{err}"
    );
}
