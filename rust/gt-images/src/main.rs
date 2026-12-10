//! gt-images: renders the README images (hero, architecture, coverage, cli, performance) as SVG and PNG.

#![forbid(unsafe_code)]

use gt_images::rasterize::find_renderer_env;
use gt_images::render::{Options, Parsed, USAGE, parse_args, render, resolve};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

fn run() -> Result<(), String> {
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let args = match parse_args(&argv)? {
        Parsed::Help => {
            println!("{USAGE}");
            return Ok(());
        }
        Parsed::Run(a) => a,
    };
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let root = args
        .root
        .as_deref()
        .map_or_else(|| cwd.clone(), |r| resolve(&cwd, r));
    let (out, out_label) = match args.out.as_deref() {
        Some(o) => (resolve(&cwd, o), o.trim_end_matches('/').to_owned()),
        None => (root.join("assets"), "assets".to_owned()),
    };
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64);
    let bench: Option<PathBuf> = args
        .bench
        .filter(|b| !b.is_empty())
        .map(|b| resolve(&cwd, &b));
    render(
        &Options {
            root,
            out,
            out_label,
            bench,
            now_ms,
        },
        find_renderer_env,
        &mut std::io::stdout(),
    )
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("render: {e}");
            ExitCode::FAILURE
        }
    }
}
