//! The gt-scripts command line: one subcommand per script of the original.

use crate::env::{Env, Io, finish};
use std::path::PathBuf;

const USAGE: &str = "usage: gt-scripts [--root DIR] <command> [args]

commands (the script of the original, in brackets):
  update-changelog   [scripts/update-changelog.mjs]
  enrich-registry    [scripts/enrich-registry.mjs]
  swap-private       [scripts/swap-private.mjs]
  revert-private     [scripts/revert-private.mjs]
  update-version     [scripts/update-version.mjs]
  update-stats       [scripts/update-stats.mjs]
  create-release     [scripts/create-release.mjs]
  check-urls         [scripts/check-urls.mjs]
  apply-enrichment <data.json>   [scripts/apply-enrichment.mjs]
  postinstall        [postinstall.mjs]

--root DIR is the repository root (default: the current directory).";

#[cfg(feature = "check-urls")]
fn check_urls(env: &Env, io: &mut Io) -> i32 {
    finish(io, |io| crate::check_urls::run(env, io))
}

#[cfg(not(feature = "check-urls"))]
fn check_urls(_env: &Env, io: &mut Io) -> i32 {
    io.error("gt-scripts: check-urls is not part of this build (feature check-urls)");
    2
}

#[cfg(feature = "postinstall")]
fn postinstall(io: &mut Io) -> i32 {
    finish(io, crate::postinstall::run)
}

#[cfg(not(feature = "postinstall"))]
fn postinstall(io: &mut Io) -> i32 {
    io.error("gt-scripts: postinstall is not part of this build (feature postinstall)");
    2
}

/// Runs one command; returns the process exit code.
pub fn run(args: &[String], out: &mut dyn std::io::Write, err: &mut dyn std::io::Write) -> i32 {
    let mut io = Io { out, err };
    let (root, rest) = match args {
        [flag, dir, rest @ ..] if flag == "--root" => (Some(PathBuf::from(dir)), rest),
        _ => (None, args),
    };
    let Some((command, tail)) = rest.split_first() else {
        io.error(USAGE);
        return 2;
    };
    let root = root
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    let env = Env::from_process(root);
    match command.as_str() {
        "update-changelog" => finish(&mut io, |io| crate::update_changelog::run(&env, io)),
        "enrich-registry" => finish(&mut io, |io| crate::enrich_registry::run(&env, io)),
        "swap-private" => finish(&mut io, |io| crate::swap_private::swap(&env, io)),
        "revert-private" => finish(&mut io, |io| crate::swap_private::revert(&env, io)),
        "update-version" => finish(&mut io, |io| crate::update_version::run(&env, io)),
        "update-stats" => finish(&mut io, |io| crate::update_stats::run(&env, io)),
        "create-release" => finish(&mut io, |io| crate::create_release::run(&env, io)),
        "check-urls" => check_urls(&env, &mut io),
        "apply-enrichment" => finish(&mut io, |io| {
            crate::apply_enrichment::run(&env, io, tail.first().map(String::as_str))
        }),
        "postinstall" => postinstall(&mut io),
        other => {
            io.error(&format!("gt-scripts: unknown command '{other}'\n{USAGE}"));
            2
        }
    }
}
