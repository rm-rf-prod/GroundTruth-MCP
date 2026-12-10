//! scripts/swap-private.mjs and scripts/revert-private.mjs.

use crate::harness::Pair;

const FULL: [(&str, &str); 4] = [
    ("docs/private/registry.ts", "PRIVATE REGISTRY"),
    ("docs/private/search.ts", "PRIVATE SEARCH"),
    ("src/sources/registry.ts", "PUBLIC REGISTRY"),
    ("src/tools/search.ts", "PUBLIC SEARCH"),
];

#[test]
fn swap_then_revert_restores_the_public_files() {
    let pair = Pair::new(&FULL);
    let (swap, _) = pair.run("swap-private", &[], &[]);
    assert!(
        swap.stdout
            .contains("swap: src/sources/registry.ts <- docs/private/registry.ts\n"),
        "{}",
        swap.stdout
    );
    assert_eq!(pair.port.read("src/tools/search.ts"), "PRIVATE SEARCH");
    let (revert, _) = pair.run("revert-private", &[], &[]);
    assert!(
        revert
            .stdout
            .contains("revert: src/sources/registry.ts restored\n"),
        "{}",
        revert.stdout
    );
    assert_eq!(pair.port.read("src/sources/registry.ts"), "PUBLIC REGISTRY");
    pair.run("revert-private", &[], &[]);
}

#[test]
fn a_missing_private_file_is_skipped() {
    Pair::once(
        &FULL[..1]
            .iter()
            .chain(&FULL[2..])
            .copied()
            .collect::<Vec<_>>(),
        "swap-private",
        &[],
        &[],
    );
    Pair::once(&FULL[2..], "swap-private", &[], &[]);
    Pair::once(&[], "swap-private", &[], &[]);
    Pair::once(&[], "revert-private", &[], &[]);
}

#[test]
fn a_second_swap_overwrites_the_stale_backup() {
    let pair = Pair::new(&FULL);
    pair.run("swap-private", &[], &[]);
    pair.run("swap-private", &[], &[]);
    pair.run("revert-private", &[], &[]);
    assert_eq!(
        pair.port.read("src/sources/registry.ts"),
        "PRIVATE REGISTRY"
    );
}

#[test]
fn a_missing_public_file_is_uncaught() {
    Pair::once(&FULL[..2], "swap-private", &[], &[]);
    let half = [
        ("docs/private/registry.ts", "P"),
        ("src/sources/registry.ts", "Q"),
    ];
    let pair = Pair::new(&half);
    pair.run("swap-private", &[], &[]);
}

#[test]
fn a_backup_alone_reverts_into_a_new_target() {
    Pair::once(
        &[("src/tools/search.ts.pub", "B")],
        "revert-private",
        &[],
        &[],
    );
    Pair::once(
        &[
            ("src/sources/registry.ts.pub", "B"),
            ("src/sources/registry.ts", "X"),
        ],
        "revert-private",
        &[],
        &[],
    );
}
