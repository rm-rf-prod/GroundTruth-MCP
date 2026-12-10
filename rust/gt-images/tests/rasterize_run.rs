//! Finding a renderer and driving it: tested with fake browsers, never a real one.

mod common;

use common::fake::{chrome, recorded, script, serial};
use common::temp;
use gt_images::rasterize::{Kind, Renderer, file_url, rasterize, rasterize_within};
use std::path::Path;
use std::time::Duration;

fn chrome_at(path: &Path) -> Renderer {
    Renderer {
        kind: Kind::Chrome,
        bin: path.to_string_lossy().into_owned(),
    }
}

#[test]
fn rasterize_runs_chrome_with_the_documented_flags_and_page() {
    let _g = serial();
    let dir = temp("chrome");
    let fake = chrome(&dir, "fake-chrome");
    let png = dir.join("out.png");
    assert_eq!(
        rasterize(
            &chrome_at(&fake),
            "<svg id=\"x\"/>",
            1600,
            900,
            &png.to_string_lossy()
        ),
        Ok(())
    );
    assert_eq!(std::fs::read(&png).unwrap_or_default(), b"PNGDATA");
    let args = recorded(&dir, "fake-chrome", "args");
    let lines: Vec<&str> = args.lines().collect();
    assert_eq!(
        &lines[..7],
        [
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            "--default-background-color=0a0d0cff",
            "--font-render-hinting=none"
        ]
    );
    assert!(
        lines[7].starts_with("--user-data-dir=") && lines[7].ends_with("/profile"),
        "{}",
        lines[7]
    );
    assert_eq!(lines[8], "--window-size=1600,900");
    assert_eq!(lines[9], format!("--screenshot={}", png.display()));
    assert!(
        lines[10].starts_with("file:///") && lines[10].ends_with("/page.html"),
        "{}",
        lines[10]
    );
    assert_eq!(lines.len(), 11);
    assert_eq!(
        recorded(&dir, "fake-chrome", "page"),
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>html,body{margin:0;padding:0;overflow:hidden;background:#0a0d0c}svg{display:block}</style></head><body><svg id=\"x\"/></body></html>"
    );
    let page = lines[10].trim_start_matches("file://");
    assert!(!Path::new(page).exists(), "the page folder is removed");
}

#[test]
fn rasterize_runs_playwright_with_a_viewport() {
    let _g = serial();
    let dir = temp("pw");
    let body = format!(
        "printf '%s\\n' \"$@\" > '{}'\nprintf X > \"$4\"",
        dir.join("args").display()
    );
    let fake = script(&dir, "pw", &body, 0o755);
    let r = Renderer {
        kind: Kind::Playwright,
        bin: fake.to_string_lossy().into_owned(),
    };
    let png = dir.join("pw.png");
    assert_eq!(
        rasterize(&r, "<svg/>", 1280, 640, &png.to_string_lossy()),
        Ok(())
    );
    let args = std::fs::read_to_string(dir.join("args")).unwrap_or_default();
    let lines: Vec<&str> = args.lines().collect();
    assert_eq!(
        (lines[0], lines[1]),
        ("screenshot", "--viewport-size=1280,640")
    );
    assert!(lines[2].starts_with("file:///") && lines[2].ends_with("/page.html"));
    assert_eq!(lines[3], png.to_string_lossy());
}

#[test]
fn a_failing_browser_reports_its_command_and_stderr() {
    let _g = serial();
    let dir = temp("fail");
    let fake = script(&dir, "bad", "echo boom >&2\nexit 3", 0o755);
    let r = Renderer {
        kind: Kind::Playwright,
        bin: fake.to_string_lossy().into_owned(),
    };
    let err = rasterize(&r, "<svg/>", 10, 20, "/nowhere/x.png").unwrap_err();
    assert!(
        err.starts_with(&format!(
            "Command failed: {} screenshot --viewport-size=10,20 file:///",
            fake.display()
        )),
        "{err}"
    );
    assert!(err.ends_with("/page.html /nowhere/x.png\nboom\n"), "{err}");
    let silent = script(&dir, "silent", "exit 1", 0o755);
    let r = Renderer {
        kind: Kind::Playwright,
        bin: silent.to_string_lossy().into_owned(),
    };
    let err = rasterize(&r, "<svg/>", 1, 2, "o.png").unwrap_err();
    assert!(
        err.starts_with("Command failed: ") && err.ends_with(" o.png"),
        "{err}"
    );
}

#[test]
fn a_browser_that_leaves_no_png_is_an_error() {
    let _g = serial();
    let dir = temp("nopng");
    let fake = script(&dir, "lazy", "exit 0", 0o755);
    let png = dir.join("none.png").to_string_lossy().into_owned();
    assert_eq!(
        rasterize(&chrome_at(&fake), "<svg/>", 1, 1, &png),
        Err(format!("{} produced no PNG for {png}", fake.display()))
    );
    let empty = dir.join("empty.png");
    std::fs::write(&empty, "").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        rasterize(&chrome_at(&fake), "<svg/>", 1, 1, &empty.to_string_lossy()),
        Err(format!(
            "{} produced no PNG for {}",
            fake.display(),
            empty.display()
        ))
    );
}

#[test]
fn a_hung_browser_is_stopped_at_the_timeout() {
    let _g = serial();
    let dir = temp("hang");
    let fake = script(&dir, "hang", "sleep 6 &\nwait", 0o755);
    let started = std::time::Instant::now();
    let err = rasterize_within(
        &chrome_at(&fake),
        "<svg/>",
        1,
        1,
        "x.png",
        Duration::from_millis(300),
    )
    .unwrap_err();
    assert_eq!(err, format!("spawnSync {} ETIMEDOUT", fake.display()));
    assert!(
        started.elapsed() < Duration::from_secs(4),
        "a helper process holding stderr must not delay the timeout"
    );
}

#[test]
fn a_browser_that_cannot_start_is_named() {
    let _g = serial();
    let dir = temp("nostart");
    let missing = dir.join("absent");
    assert_eq!(
        rasterize(&chrome_at(&missing), "<svg/>", 1, 1, "x.png"),
        Err(format!("spawnSync {} ENOENT", missing.display()))
    );
    let locked = script(&dir, "locked", "", 0o644);
    assert_eq!(
        rasterize(&chrome_at(&locked), "<svg/>", 1, 1, "x.png"),
        Err(format!("spawnSync {} EACCES", locked.display()))
    );
}

#[test]
fn file_urls_encode_what_node_encodes() {
    assert_eq!(
        file_url(Path::new("/tmp/gt-img-ab12cd/page.html")),
        "file:///tmp/gt-img-ab12cd/page.html"
    );
    assert_eq!(
        file_url(Path::new("/tmp/a b/c#d?e%f\"g<h>i{j}k`l\\m")),
        "file:///tmp/a%20b/c%23d%3Fe%25f%22g%3Ch%3Ei%7Bj%7Dk%60l%5Cm"
    );
    assert_eq!(file_url(Path::new("/tmp/\u{fc}")), "file:///tmp/%C3%BC");
}
