//! Finding a renderer and driving it: tested with fake browsers, never a real one.

mod common;

use common::fake::{script, serial};
use common::temp;
use gt_images::rasterize::{Kind, Renderer, find_renderer};
use std::path::Path;

fn on(path: &Path) -> Option<String> {
    Some(path.to_string_lossy().into_owned())
}

fn chrome_at(path: &Path) -> Renderer {
    Renderer {
        kind: Kind::Chrome,
        bin: path.to_string_lossy().into_owned(),
    }
}

#[test]
fn a_forced_browser_that_exists_wins_over_everything() {
    let _g = serial();
    let dir = temp("forced");
    let forced = script(&dir, "mine", "", 0o755);
    script(&dir, "chromium", "", 0o755);
    let got = find_renderer(forced.to_str(), on(&dir).as_deref());
    assert_eq!(got, Ok(chrome_at(&forced)));
}

#[test]
fn a_forced_name_is_looked_up_on_path() {
    let _g = serial();
    let dir = temp("forced-path");
    script(&dir, "mybrowser", "", 0o755);
    let got = find_renderer(Some("mybrowser"), on(&dir).as_deref());
    assert_eq!(
        got,
        Ok(Renderer {
            kind: Kind::Chrome,
            bin: "mybrowser".into()
        })
    );
}

#[test]
fn a_forced_browser_that_is_nowhere_is_named_in_the_error() {
    let _g = serial();
    let dir = temp("forced-none");
    assert_eq!(
        find_renderer(Some("nowhere-bin"), on(&dir).as_deref()),
        Err("CHROME_BIN=nowhere-bin does not exist".into())
    );
}

#[test]
fn an_empty_forced_value_counts_as_unset() {
    let _g = serial();
    let dir = temp("forced-empty");
    script(&dir, "chromium", "", 0o755);
    let got = find_renderer(Some(""), on(&dir).as_deref());
    assert_eq!(
        got,
        Ok(Renderer {
            kind: Kind::Chrome,
            bin: "chromium".into()
        })
    );
}

#[test]
fn candidates_are_tried_in_the_documented_order() {
    let _g = serial();
    let dir = temp("order");
    let order = [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
        "chrome",
    ];
    for name in order.iter().rev() {
        script(&dir, name, "", 0o755);
        let got = find_renderer(None, on(&dir).as_deref()).map(|r| r.bin);
        assert_eq!(got.as_deref(), Ok(*name));
    }
}

#[test]
fn chrome_beats_playwright_and_playwright_beats_nothing() {
    let _g = serial();
    let dir = temp("playwright");
    let other = temp("playwright-other");
    script(&other, "playwright", "", 0o755);
    let path = format!("{}:{}", dir.display(), other.display());
    assert_eq!(
        find_renderer(None, Some(&path)),
        Ok(Renderer {
            kind: Kind::Playwright,
            bin: "playwright".into()
        })
    );
    script(&dir, "google-chrome", "", 0o755);
    assert_eq!(
        find_renderer(None, Some(&path)).map(|r| r.kind),
        Ok(Kind::Chrome)
    );
}

#[test]
fn files_without_an_execute_bit_are_skipped() {
    let _g = serial();
    let dir = temp("noexec");
    script(&dir, "chromium", "", 0o644);
    let err = find_renderer(None, on(&dir).as_deref()).unwrap_err();
    assert!(err.starts_with("No PNG renderer found. Install Google Chrome or Chromium (google-chrome / chromium on PATH), set CHROME_BIN=/path/to/chrome, "), "{err}");
    assert!(err.ends_with("or install the Playwright CLI (npm i -g playwright && playwright install chromium). SVG files were still written."), "{err}");
}

#[test]
fn an_unset_path_looks_in_the_working_folder_only() {
    assert!(find_renderer(None, None).is_err());
    assert_eq!(Kind::Chrome.name(), "chrome");
    assert_eq!(Kind::Playwright.name(), "playwright");
}
