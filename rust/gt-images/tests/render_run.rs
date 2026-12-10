//! The render entry point run end to end against a fake browser.

mod common;

use common::fake::{script, serial};
use common::run::{fake, go, ok_files};
use common::{fixture, repo_root};
use gt_images::rasterize::{Kind, Renderer};
use gt_images::{architecture, cli, coverage, hero, stats};

/// The width and height an SVG declares on its root element.
fn declared(svg: &str) -> (String, String) {
    let value = |key: &str| {
        let rest = svg.split_once(key).map_or("", |(_, r)| r);
        rest.split('"').next().unwrap_or_default().to_owned()
    };
    (value(" width=\""), value(" height=\""))
}

#[test]
fn a_full_run_writes_svg_and_png_for_every_image() {
    let _g = serial();
    let bench = repo_root().join("scripts/images/bench.json");
    let r = go("full", &ok_files(), Some(bench), fake);
    assert_eq!(r.result, Ok(()));
    let dir = r.dir.join("root");
    let st = stats::load_stats(&dir).unwrap_or_default();
    let want = [
        ("hero", hero::hero_svg(&st)),
        ("architecture", architecture::architecture_svg(&st)),
        ("coverage", coverage::coverage_svg(&st)),
        ("cli", cli::cli_svg()),
    ];
    let mut lines = String::new();
    for (name, svg) in want {
        let svg = svg.unwrap_or_default();
        assert_eq!(
            std::fs::read_to_string(r.out.join(format!("{name}.svg"))).ok(),
            Some(svg.clone()),
            "{name}.svg"
        );
        assert_eq!(
            std::fs::read(r.out.join(format!("{name}.png"))).unwrap_or_default(),
            b"PNGDATA",
            "{name}.png"
        );
        let (w, h) = declared(&svg);
        lines.push_str(&format!(
            "wrote assets/{name}.svg  assets/{name}.png  ({w}x{h} at 2x, chrome)\n"
        ));
    }
    let perf = fixture("performance.svg");
    assert_eq!(
        std::fs::read_to_string(r.out.join("performance.svg")).unwrap_or_default(),
        perf
    );
    let (w, h) = declared(&perf);
    lines.push_str(&format!(
        "wrote assets/performance.svg  assets/performance.png  ({w}x{h} at 2x, chrome)\n"
    ));
    assert_eq!(r.log, lines);
    assert_eq!(
        declared(&fixture("hero.svg")),
        ("1280".to_owned(), "640".to_owned())
    );
}

#[test]
fn without_a_bench_option_the_committed_bench_file_is_read() {
    let _g = serial();
    let r = go("defaultbench", &ok_files(), None, fake);
    assert_eq!(r.result, Ok(()));
    assert_eq!(
        std::fs::read_to_string(r.out.join("performance.svg")).unwrap_or_default(),
        fixture("performance.svg")
    );
    assert!(
        r.log
            .starts_with("wrote assets/hero.svg  assets/hero.png  (1280x640 at 2x, chrome)\n"),
        "{}",
        r.log
    );
    assert!(r.out.join("performance.png").exists());
}

#[test]
fn a_tree_without_the_default_bench_file_fails_before_anything_is_written() {
    let mut files = ok_files();
    files.remove("scripts/images/bench.json");
    let r = go("nodefault", &files, None, |_| Err("unreachable".into()));
    let err = r.result.unwrap_err();
    assert!(
        err.starts_with("--bench ")
            && err.contains("scripts/images/bench.json: cannot read JSON (ENOENT"),
        "{err}"
    );
    assert!(!r.out.exists());
}

#[test]
fn a_missing_renderer_still_leaves_the_svg_files() {
    let r = go("norender", &ok_files(), None, |_| {
        Err("No PNG renderer found.".into())
    });
    assert_eq!(r.result, Err("No PNG renderer found.".into()));
    assert!(r.out.join("hero.svg").exists() && r.out.join("cli.svg").exists());
    assert!(!r.out.join("hero.png").exists());
}

#[test]
fn a_failing_renderer_stops_the_run_with_its_error() {
    let _g = serial();
    let r = go("badrender", &ok_files(), None, |d| {
        Ok(Renderer {
            kind: Kind::Chrome,
            bin: script(d, "bad", "echo nope >&2\nexit 2", 0o755)
                .to_string_lossy()
                .into_owned(),
        })
    });
    let err = r.result.unwrap_err();
    assert!(
        err.starts_with("Command failed: ") && err.ends_with("\nnope\n"),
        "{err}"
    );
    assert!(!r.log.contains("wrote "), "{}", r.log);
}
