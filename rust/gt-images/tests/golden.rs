//! Every SVG is byte for byte what the original draws for the repository's real data.

mod common;

use common::{PINNED_MS, fixture, json, repo_root, text};
use gt_images::{architecture, bench, cli, coverage, hero, performance, stats};

fn frozen() -> serde_json::Value {
    json("stats.json")
}

fn same(name: &str, made: String) {
    let want = fixture(name);
    assert!(
        made == want,
        "{name} differs from the original's output (first difference at byte {})",
        made.bytes()
            .zip(want.bytes())
            .take_while(|(a, b)| a == b)
            .count()
    );
}

#[test]
fn hero_matches_the_original() {
    same("hero.svg", hero::hero_svg(&frozen()).unwrap_or_default());
}

#[test]
fn architecture_matches_the_original() {
    same(
        "architecture.svg",
        architecture::architecture_svg(&frozen()).unwrap_or_default(),
    );
}

#[test]
fn coverage_matches_the_original() {
    same(
        "coverage.svg",
        coverage::coverage_svg(&frozen()).unwrap_or_default(),
    );
}

#[test]
fn cli_matches_the_original_on_the_pinned_date() {
    same(
        "cli.svg",
        cli::cli_svg(&frozen(), &cli::iso_date(PINNED_MS)).unwrap_or_default(),
    );
}

#[test]
fn performance_matches_the_original_for_the_sample_bench() {
    let file = repo_root().join("scripts/images/bench.sample.json");
    let metrics = bench::load_bench(&file.to_string_lossy()).unwrap_or_default();
    same(
        "performance.svg",
        performance::performance_svg(&metrics).unwrap_or_default(),
    );
}

#[test]
fn the_repository_still_yields_the_frozen_stats() {
    let live = stats::load_stats(&repo_root()).unwrap_or_default();
    assert!(
        text(&live) == text(&frozen()),
        "src/ changed since the fixtures were made; run node rust/gt-images/tools/gen-fixtures.mjs"
    );
}
