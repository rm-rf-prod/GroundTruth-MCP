//! Title and description text of the coverage image, counted from the stats (coverage.mjs).

use crate::coverage::length;
use crate::jsv::{R, V, entries, get, iter, join, method, to_s};

/// list.map(f).join(", ")
fn mapped(list: &V, path: &str, f: impl Fn(&V) -> R<String>) -> R<String> {
    method(list, path, "map")?;
    let parts = iter(list)
        .unwrap_or_default()
        .iter()
        .map(f)
        .collect::<R<Vec<String>>>()?;
    Ok(parts.join(", "))
}

fn pair(v: &V, a: &str, b: &str) -> R<String> {
    Ok(format!("{} {}", to_s(&get(v, a)?), to_s(&get(v, b)?)))
}

/// The svg title and the long description of what the image shows.
pub fn describe(stats: &V, audit: &V, surface: &V) -> R<(String, String)> {
    let eco = mapped(&get(stats, "ecosystems")?, "stats.ecosystems", |e| {
        pair(e, "label", "count")
    })?;
    let categories = get(audit, "categories")?;
    let cats = mapped(&categories, "audit.categories", |c| {
        pair(c, "name", "total")
    })?;
    let (libraries, tool_count) = (
        to_s(&get(stats, "libraries")?),
        to_s(&get(stats, "toolCount")?),
    );
    let total = to_s(&get(audit, "total")?);
    let title = format!(
        "GroundTruth coverage: {libraries} libraries, {total} audit rules, {tool_count} tools"
    );
    let eco_len = to_s(&length(stats, "ecosystems")?);
    let severity = entries(&get(audit, "severity")?)?;
    let severity = severity
        .iter()
        .map(|(k, v)| format!("{} {k}", to_s(v)))
        .collect::<Vec<_>>()
        .join(", ");
    let (topics, hosts) = (
        to_s(&get(surface, "topics")?),
        to_s(&get(surface, "topicHosts")?),
    );
    let (prompts, resources) = (get(surface, "prompts")?, get(surface, "resources")?);
    let desc = format!(
        "{libraries} registry libraries across {eco_len} language ecosystems ({eco}); a library for several languages counts in each. \
         {total} audit rules in {} categories ({cats}); severity: {severity}. \
         {topics} curated search topics from {hosts} hosts, {tool_count} tools, {} prompts ({}), {} resources ({}). \
         Dependency manifests: {} and notebooks. Audited file types: {}. Name resolution falls back to {}.",
        to_s(&get(&categories, "length")?),
        to_s(&get(&prompts, "length")?),
        join(&prompts, "surface.prompts", ", ")?,
        to_s(&get(&resources, "length")?),
        join(&resources, "surface.resources", ", ")?,
        join(&get(surface, "manifests")?, "surface.manifests", ", ")?,
        join(&get(audit, "extensions")?, "audit.extensions", ", ")?,
        join(&get(surface, "fallbacks")?, "surface.fallbacks", ", ")?,
    );
    Ok((title, desc))
}
