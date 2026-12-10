//! Dependencies named by a notebook's install lines and by the imports the registry knows.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_registry::has_alias;
use std::collections::HashSet;
use std::sync::LazyLock;

use super::text::{before, cap_truthy};

static INSTALL: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"^\s*[%!]\s*(?:python3?\s+-m\s+)?(?:pip3?|conda|mamba)\s+install\s+(.+)$",
        "",
    )
});
static VALUE_FLAG: LazyLock<Rx> = LazyLock::new(|| {
    let flags = "requirement|constraint|index-url|extra-index-url|find-links|channel|name|prefix|target|editable";
    fixed(&format!("^(?:-[rcifenpt]|--(?:{flags}))$"), "")
});
static PACKAGE_NAME: LazyLock<Rx> = LazyLock::new(|| fixed(r"^[A-Za-z0-9][A-Za-z0-9._-]*$", ""));
static COMMENT: LazyLock<Rx> = LazyLock::new(|| fixed(r"#.*$", ""));
static QUOTES: LazyLock<Rx> = LazyLock::new(|| fixed(r#"^["']|["']$"#, ""));
static CHANNEL: LazyLock<Rx> = LazyLock::new(|| fixed(r"^.*::", ""));
static FROM: LazyLock<Rx> = LazyLock::new(|| fixed(r"^\s*from\s+([A-Za-z_]\w*)", ""));
static IMPORT: LazyLock<Rx> = LazyLock::new(|| fixed(r"^\s*import\s+(.+)$", ""));
static MODULE: LazyLock<Rx> = LazyLock::new(|| fixed(r"^\s*([A-Za-z_]\w*)", ""));
static NEWLINE: LazyLock<Rx> = LazyLock::new(|| fixed(r"\r?\n", ""));

/// args.replace(/#.*$/, "").split(/\s+/).filter(Boolean).
fn tokens(args: &[u16]) -> Vec<U> {
    let text = COMMENT.replace_first(args, |_| vec![]);
    text.split(|c| s16::is_ws(*c))
        .filter(|t| !t.is_empty())
        .map(<[u16]>::to_vec)
        .collect()
}

/// Package names of one `pip|conda install` line, flags and version specifiers stripped.
fn installed_packages(args: &[u16]) -> Vec<U> {
    let tokens = tokens(args);
    let (mut names, mut i) = (Vec::new(), 0);
    while i < tokens.len() {
        let token = QUOTES.replace_all_lit(&tokens[i], &[]);
        if token.first() == Some(&45) {
            if VALUE_FLAG.test(&token) {
                i += 1;
            }
        } else {
            let unchannelled = CHANNEL.replace_first(&token, |_| vec![]);
            let stop = |c: u16| u("=<>!~[;@").contains(&c);
            let name = before(&unchannelled, stop);
            if PACKAGE_NAME.test(name) {
                names.push(name.to_vec());
            }
        }
        i += 1;
    }
    names
}

/// Top-level module names of `import a, b.c as d` and `from a.b import c` lines.
fn imported_modules(line: &[u16]) -> Vec<U> {
    if let Some(module) = cap_truthy(&FROM, line) {
        return vec![module];
    }
    let Some(list) = cap_truthy(&IMPORT, line) else {
        return vec![];
    };
    list.split(|c| *c == 44)
        .filter_map(|part| cap_truthy(&MODULE, part))
        .collect()
}

pub fn dependencies(cells: &[U]) -> Vec<U> {
    let (mut seen, mut deps) = (HashSet::new(), Vec::new());
    let mut add = |name: U| {
        if seen.insert(name.clone()) {
            deps.push(name);
        }
    };
    for line in cells.iter().flat_map(|cell| NEWLINE.split(cell)) {
        if let Some(args) = cap_truthy(&INSTALL, line) {
            installed_packages(&args).into_iter().for_each(&mut add);
            continue;
        }
        for module in imported_modules(line) {
            if has_alias(&s16::string(&s16::lower(&module))) {
                add(module);
            }
        }
    }
    deps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(cells: &[&str]) -> Vec<String> {
        let cells: Vec<U> = cells.iter().map(|c| u(c)).collect();
        dependencies(&cells)
            .iter()
            .map(|d| s16::string(d))
            .collect()
    }

    #[test]
    fn install_lines_and_known_imports() {
        let got = run(&[
            "%pip install -q pandas==2.1 'numpy>=1' sk[x] -r r.txt",
            "import os, torch\nfrom . import h",
        ]);
        assert_eq!(got, ["pandas", "numpy", "sk", "torch"]);
    }

    #[test]
    fn conda_channels_and_flag_values() {
        let got = run(&["%conda install -c conda-forge -y scipy=1.11 conda-forge::networkx # c"]);
        assert_eq!(got, ["scipy", "networkx"]);
        assert!(run(&["%pip install -r requirements.txt ./local ."]).is_empty());
    }
}
