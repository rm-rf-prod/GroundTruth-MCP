//! SVG to PNG through a local headless Chrome, falling back to the Playwright CLI (rasterize.mjs).

use crate::fsscan::io_text;
use crate::jsv::R;
use crate::spawn::{run, temp_dir};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

pub use crate::spawn::file_url;

const CHROME_CANDIDATES: [&str; 5] = [
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "chrome",
];
pub const TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Chrome,
    Playwright,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Chrome => "chrome",
            Kind::Playwright => "playwright",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renderer {
    pub kind: Kind,
    pub bin: String,
}

/// Node's accessSync(path, X_OK) without the per-user check: any execute bit counts.
fn executable(path: &str) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

fn on_path(bin: &str, path_var: &str) -> bool {
    path_var.split(':').any(|dir| {
        executable(&if dir.is_empty() {
            bin.to_owned()
        } else {
            format!("{dir}/{bin}")
        })
    })
}

/// Picks a renderer once. chrome_bin is CHROME_BIN, path_var is PATH (unset reads as empty).
pub fn find_renderer(chrome_bin: Option<&str>, path_var: Option<&str>) -> R<Renderer> {
    let path_var = path_var.unwrap_or("");
    if let Some(forced) = chrome_bin.filter(|f| !f.is_empty()) {
        if !Path::new(forced).exists() && !on_path(forced, path_var) {
            return Err(format!("CHROME_BIN={forced} does not exist"));
        }
        return Ok(Renderer {
            kind: Kind::Chrome,
            bin: forced.to_owned(),
        });
    }
    if let Some(chrome) = CHROME_CANDIDATES.iter().find(|c| on_path(c, path_var)) {
        return Ok(Renderer {
            kind: Kind::Chrome,
            bin: (*chrome).to_owned(),
        });
    }
    if on_path("playwright", path_var) {
        return Ok(Renderer {
            kind: Kind::Playwright,
            bin: "playwright".to_owned(),
        });
    }
    Err("No PNG renderer found. Install Google Chrome or Chromium (google-chrome / chromium on PATH), \
set CHROME_BIN=/path/to/chrome, or install the Playwright CLI (npm i -g playwright && playwright install chromium). \
SVG files were still written."
        .to_owned())
}

/// find_renderer over this process's environment.
pub fn find_renderer_env() -> R<Renderer> {
    let (chrome, path) = (std::env::var("CHROME_BIN").ok(), std::env::var("PATH").ok());
    find_renderer(chrome.as_deref(), path.as_deref())
}

/// Wraps the SVG in a zero-margin page sized exactly to the image and screenshots it.
pub fn rasterize(renderer: &Renderer, svg: &str, w: u32, h: u32, out_png: &str) -> R<()> {
    rasterize_within(renderer, svg, w, h, out_png, TIMEOUT)
}

pub fn rasterize_within(
    renderer: &Renderer,
    svg: &str,
    w: u32,
    h: u32,
    out_png: &str,
    timeout: Duration,
) -> R<()> {
    let dir = temp_dir()?;
    let made = shoot(&dir, renderer, svg, (w, h), out_png, timeout);
    let _ = std::fs::remove_dir_all(&dir);
    made
}

fn shoot(
    dir: &Path,
    renderer: &Renderer,
    svg: &str,
    (w, h): (u32, u32),
    out_png: &str,
    timeout: Duration,
) -> R<()> {
    let html = dir.join("page.html");
    let page = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>html,body{{margin:0;padding:0;overflow:hidden;background:#0a0d0c}}svg{{display:block}}</style></head><body>{svg}</body></html>"
    );
    std::fs::write(&html, page).map_err(|e| io_text(&e, "open", &html))?;
    let url = file_url(&html);
    let args: Vec<String> = match renderer.kind {
        Kind::Chrome => [
            "--headless=new".to_owned(),
            "--disable-gpu".to_owned(),
            "--no-sandbox".to_owned(),
            "--hide-scrollbars".to_owned(),
            "--force-device-scale-factor=1".to_owned(),
            "--default-background-color=0a0d0cff".to_owned(),
            "--font-render-hinting=none".to_owned(),
            format!("--user-data-dir={}", dir.join("profile").display()),
            format!("--window-size={w},{h}"),
            format!("--screenshot={out_png}"),
            url,
        ]
        .to_vec(),
        Kind::Playwright => vec![
            "screenshot".to_owned(),
            format!("--viewport-size={w},{h}"),
            url,
            out_png.to_owned(),
        ],
    };
    run(&renderer.bin, &args, timeout)?;
    if std::fs::metadata(out_png).map_or(true, |m| m.len() == 0) {
        return Err(format!("{} produced no PNG for {out_png}", renderer.bin));
    }
    Ok(())
}
