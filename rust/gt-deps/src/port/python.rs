//! Python manifests: requirements.txt and pyproject.toml.

use super::text::{before, cap, cap_truthy, dedupe, lines, starts};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use std::sync::LazyLock;

static QUOTES: LazyLock<Rx> = LazyLock::new(|| fixed(r#"^["']|["'],?$"#, ""));
static TOML_KEY: LazyLock<Rx> = LazyLock::new(|| fixed(r"^([a-zA-Z0-9_-]+)\s*=", ""));
static POETRY: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\[tool\.poetry\.dependencies\]([\s\S]*?)(?:\[|$)", ""));
static PROJECT: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\[project\]([\s\S]*?)(?:\n\[(?!project\.)|$)", ""));
static DEPS_ARRAY: LazyLock<Rx> = LazyLock::new(|| fixed(r"dependencies\s*=\s*\[([\s\S]*?)\]", ""));
static OPTIONAL: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"\[project\.optional-dependencies\.[^\]]+\]([\s\S]*?)(?:\[|$)",
        "",
    )
});
static POETRY_DEV: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\[tool\.poetry\.dev-dependencies\]([\s\S]*?)(?:\[|$)", ""));
static GROUPS: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\[dependency-groups\]([\s\S]*?)(?:\n\[|$)", ""));
static GROUP_ARRAY: LazyLock<Rx> = LazyLock::new(|| fixed(r"=\s*\[([\s\S]*?)\]", ""));

pub fn requirements_txt(c: &[u16]) -> Vec<U> {
    lines(c)
        .into_iter()
        .map(s16::trim)
        .filter(|l| !l.is_empty() && !starts(l, "#") && !starts(l, "-"))
        .map(|l| s16::trim(before(l, |c| matches!(c, 61 | 62 | 60 | 33 | 126 | 91))).to_vec())
        .filter(|n| !n.is_empty())
        .collect()
}

/// A requirement string without quotes, extras, specifiers or markers.
fn requirement_name(raw: &[u16]) -> U {
    let unquoted = QUOTES.replace_all_lit(s16::trim(raw), &[]);
    let stop = |c: u16| matches!(c, 62 | 61 | 60 | 33 | 126 | 91) || s16::is_ws(c);
    s16::trim(before(&unquoted, stop)).to_vec()
}

fn table_keys(block: &[u16]) -> Vec<U> {
    let keys = lines(block).into_iter().filter_map(|l| cap(&TOML_KEY, l));
    keys.filter(|k| *k != u("python")).collect()
}

fn array_names(block: &[u16]) -> Vec<U> {
    let names = lines(block).into_iter().map(requirement_name);
    names
        .filter(|n| !n.is_empty() && !starts(n, "#") && !starts(n, "{"))
        .collect()
}

pub fn pyproject(c: &[u16]) -> Vec<U> {
    let mut deps = Vec::new();
    if let Some(block) = cap_truthy(&POETRY, c) {
        deps.extend(table_keys(&block));
    }
    if let Some(block) = cap_truthy(&PROJECT, c)
        && let Some(array) = cap_truthy(&DEPS_ARRAY, &block)
    {
        deps.extend(array_names(&array));
    }
    for m in OPTIONAL.all(c) {
        if let Some(block) = m.get(c, 1).filter(|b| !b.is_empty()) {
            deps.extend(array_names(block));
        }
    }
    if let Some(block) = cap_truthy(&POETRY_DEV, c) {
        deps.extend(table_keys(&block));
    }
    if let Some(block) = cap_truthy(&GROUPS, c) {
        for m in GROUP_ARRAY.all(&block) {
            if let Some(array) = m.get(&block, 1).filter(|a| !a.is_empty()) {
                deps.extend(array_names(array));
            }
        }
    }
    dedupe(deps)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: Vec<U>) -> Vec<String> {
        v.iter().map(|x| s16::string(x)).collect()
    }

    #[test]
    fn requirements_skip_comments_and_options() {
        let t = "# c\nfastapi==0.1\r\n-r x\nnumpy[e]>1\n\nflask\n";
        assert_eq!(s(requirements_txt(&u(t))), ["fastapi", "numpy", "flask"]);
    }

    #[test]
    fn pyproject_sections() {
        let t = "[tool.poetry.dependencies]\npython = \"1\"\ndjango = \"5\"\n\n[project]\ndependencies = [\n \"httpx>=1\",\n # n\n { include-group = \"x\" },\n]\n[dependency-groups]\ntest = [\"cov>=7\", { include-group = \"l\" }]\n";
        assert_eq!(s(pyproject(&u(t))), ["django", "httpx", "cov"]);
    }
}
