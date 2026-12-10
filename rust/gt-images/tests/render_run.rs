//! The render entry point run end to end against a fake browser.

mod common;

use common::fake::{script, serial};
use common::run::{fake, go, ok_files};
use common::{fixture, repo_root};
use gt_images::rasterize::{Kind, Renderer};
use gt_images::{architecture, cli, coverage, hero, stats};

#[test]
fn a_full_run_writes_svg_and_png_for_every_image() {
    let _g = serial();
    let bench = repo_root().join("scripts/images/bench.sample.json");
    let r = go("full", &ok_files(), Some(bench), fake);
    assert_eq!(r.result, Ok(()));
    let dir = r.dir.join("root");
    let st = stats::load_stats(&dir).unwrap_or_default();
    let want = [
        ("hero", hero::hero_svg(&st), (1280, 640)),
        (
            "architecture",
            architecture::architecture_svg(&st),
            (1600, 900),
        ),
        ("coverage", coverage::coverage_svg(&st), (1600, 900)),
        ("cli", cli::cli_svg(&st, "2023-11-14"), (1600, 700)),
    ];
    let mut lines = String::new();
    for (name, svg, (w, h)) in want {
        assert_eq!(
            std::fs::read_to_string(r.out.join(format!("{name}.svg"))).ok(),
            svg.ok(),
            "{name}.svg"
        );
        assert_eq!(
            std::fs::read(r.out.join(format!("{name}.png"))).unwrap_or_default(),
            b"PNGDATA",
            "{name}.png"
        );
        lines.push_str(&format!(
            "wrote assets/{name}.svg  assets/{name}.png  ({w}x{h}, chrome)\n"
        ));
    }
    assert_eq!(
        std::fs::read_to_string(r.out.join("performance.svg")).unwrap_or_default(),
        fixture("performance.svg")
    );
    lines.push_str("wrote assets/performance.svg  assets/performance.png  (1600x900, chrome)\n");
    assert_eq!(r.log, lines);
}

#[test]
fn without_a_bench_the_performance_chart_is_skipped() {
    let _g = serial();
    let r = go("nobench", &ok_files(), None, fake);
    assert_eq!(r.result, Ok(()));
    assert!(
        r.log.starts_with(
            "skip  performance (pass --bench <file> to draw it)\nwrote assets/hero.svg"
        ),
        "{}",
        r.log
    );
    assert!(!r.out.join("performance.svg").exists() && !r.out.join("performance.png").exists());
    assert!(r.out.join("cli.png").exists());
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
