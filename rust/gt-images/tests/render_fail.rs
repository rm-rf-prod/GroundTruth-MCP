//! The render entry point's failures: the self-check, missing inputs, an output folder that cannot be made.

mod common;

use common::run::{go, ok_files, tree_files};
use common::{temp, write_tree};
use gt_images::render::{Options, render};
use std::path::PathBuf;

#[test]
fn an_emoji_in_a_drawn_label_fails_the_check_after_the_earlier_images_are_written() {
    let r = go("emoji", &tree_files("\u{a9}"), None, |_| {
        Err("unreachable".into())
    });
    let err = r.result.unwrap_err();
    assert!(err.ends_with(": contains an emoji"), "{err}");
    assert!(r.out.join("hero.svg").exists());
    assert!(
        !r.out
            .join(format!("{}.svg", err.split(':').next().unwrap_or_default()))
            .exists()
    );
}

#[test]
fn banned_branding_in_a_drawn_label_fails_the_check() {
    let r = go("brand", &tree_files("claude"), None, |_| {
        Err("unreachable".into())
    });
    assert!(
        r.result
            .unwrap_err()
            .ends_with(": contains banned branding text")
    );
}

#[test]
fn bad_inputs_fail_before_anything_is_written() {
    let mut files = ok_files();
    files.remove("package.json");
    let r = go("nostats", &files, None, |_| Err("unreachable".into()));
    assert!(
        r.result
            .unwrap_err()
            .starts_with("ENOENT: no such file or directory, open '")
    );
    assert!(!r.out.exists());
    let r = go(
        "nobenchfile",
        &ok_files(),
        Some(PathBuf::from("/nowhere/bench.json")),
        |_| Err("unreachable".into()),
    );
    assert!(
        r.result
            .unwrap_err()
            .starts_with("--bench /nowhere/bench.json: cannot read JSON (ENOENT")
    );
    assert!(!r.out.exists());
}

#[test]
fn an_output_folder_that_is_a_file_fails_with_the_mkdir_error() {
    let dir = temp("outfile");
    write_tree(&dir.join("root"), &ok_files());
    std::fs::write(dir.join("blocked"), "x").unwrap_or_else(|e| panic!("{e}"));
    let o = Options {
        root: dir.join("root"),
        out: dir.join("blocked/sub"),
        out_label: "o".into(),
        bench: None,
        now_ms: 0.0,
    };
    let err = render(&o, || Err("unreachable".into()), &mut Vec::new()).unwrap_err();
    assert_eq!(
        err,
        format!(
            "ENOTDIR: not a directory, mkdir '{}'",
            dir.join("blocked/sub").display()
        )
    );
}
