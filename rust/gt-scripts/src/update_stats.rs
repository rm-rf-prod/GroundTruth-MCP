//! scripts/update-stats.mjs: compute live project stats from source and update README badges and
//! prose, llms.txt, the server.json and package.json descriptions, and constants.ts. Also sweeps
//! the repo for stale version strings when called via `npm version`.

use crate::env::{Env, Io, Res};
use crate::stat_source::StatSource;
use crate::{project_stats, readme_stats, surface_stats, version_sweep};
use gt_core::s16;

pub fn run(env: &Env, io: &mut Io) -> Res<()> {
    let (old, new) = (env.old_version.as_deref(), env.new_version.as_deref());
    let swept = version_sweep::sweep_versions(&env.root, old, new)?;
    if swept > 0 {
        io.log(&format!(
            "version sweep: {} \u{2192} {} ({swept} file{})",
            old.unwrap_or_default(),
            new.unwrap_or_default(),
            if swept == 1 { "" } else { "s" }
        ));
    }
    let stats = project_stats::compute_stats(env, io)?;
    readme_stats::update_readme(&env.root, &stats)?;
    surface_stats::update_public_surfaces(&env.root, &stats)?;
    readme_stats::update_constants(&env.root, &stats)?;
    let tests = s16::string(&stats.text("testCount")?);
    io.log(&format!(
        "stats: {}+ libraries | {} patterns | {} categories | {} tools | {tests} tests ({} files)",
        stats.library_badge_size,
        stats.pattern_count,
        stats.category_count,
        stats.tool_count,
        stats.test_file_count
    ));
    Ok(())
}

#[cfg(test)]
#[path = "update_stats_tests.rs"]
mod tests;
