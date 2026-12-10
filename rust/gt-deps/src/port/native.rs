//! Compiled-language and mobile manifests: Cargo.toml, go.mod, pom.xml, Gradle, pubspec.yaml.

use super::text::{cap, cap_truthy, dedupe, last_segment, lines};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use std::sync::LazyLock;

static CARGO_SECTION: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\[dependencies\]([\s\S]*?)(?:\n\[|$)", ""));
static CARGO_KEY: LazyLock<Rx> = LazyLock::new(|| fixed(r"^([a-zA-Z0-9_-]+)\s*=", ""));
static GO_BLOCK: LazyLock<Rx> = LazyLock::new(|| fixed(r"require\s*\(([\s\S]*?)\)", ""));
static GO_FIRST: LazyLock<Rx> = LazyLock::new(|| fixed(r"^([^\s]+)", ""));
static GO_SINGLE: LazyLock<Rx> = LazyLock::new(|| fixed(r"^require\s+([^\s(]\S*)\s+\S+", "m"));
static POM_BLOCK: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"<dependency>([\s\S]*?)</dependency>", ""));
static POM_ARTIFACT: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"<artifactId>\s*([^<\s]+)\s*</artifactId>", ""));
static GRADLE: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r#"(?:implementation|api|compileOnly|runtimeOnly|testImplementation)\s*[\("']+([^:'"]+):([^:'"]+):"#,
        "",
    )
});
static PUB_SECTION: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"^dependencies:\s*\n((?:[ \t]+.+\n)*)", "m"));
static PUB_KEY: LazyLock<Rx> = LazyLock::new(|| fixed(r"^([a-zA-Z0-9_]+):", ""));

pub fn cargo_toml(c: &[u16]) -> Vec<U> {
    let Some(section) = cap_truthy(&CARGO_SECTION, c) else {
        return vec![];
    };
    lines(&section)
        .into_iter()
        .filter_map(|l| cap(&CARGO_KEY, l))
        .collect()
}

pub fn go_mod(c: &[u16]) -> Vec<U> {
    let mut deps = Vec::new();
    if let Some(block) = cap_truthy(&GO_BLOCK, c) {
        for line in lines(&block) {
            if let Some(first) = cap_truthy(&GO_FIRST, s16::trim(line))
                && first != u("//")
            {
                deps.push(last_segment(&first));
            }
        }
    }
    for m in GO_SINGLE.all(c) {
        if let Some(path) = m.get(c, 1).filter(|p| !p.is_empty()) {
            deps.push(last_segment(path));
        }
    }
    dedupe(deps)
}

pub fn pom_xml(c: &[u16]) -> Vec<U> {
    let blocks = POM_BLOCK.all(c);
    let inner = blocks.iter().filter_map(|m| m.get(c, 1));
    inner.filter_map(|b| cap_truthy(&POM_ARTIFACT, b)).collect()
}

pub fn gradle(c: &[u16]) -> Vec<U> {
    let found = GRADLE.all(c);
    found
        .iter()
        .filter_map(|m| m.get(c, 2).filter(|a| !a.is_empty()))
        .map(<[u16]>::to_vec)
        .collect()
}

pub fn pubspec(c: &[u16]) -> Vec<U> {
    let Some(section) = cap_truthy(&PUB_SECTION, c) else {
        return vec![];
    };
    lines(&section)
        .into_iter()
        .filter_map(|l| cap_truthy(&PUB_KEY, s16::trim(l)))
        .filter(|k| *k != u("flutter") && *k != u("sdk"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: Vec<U>) -> Vec<String> {
        v.iter().map(|x| s16::string(x)).collect()
    }

    #[test]
    fn cargo_go_and_pom() {
        assert_eq!(
            s(cargo_toml(&u(
                "[dependencies]\nserde = 1\ntokio={}\n[dev-dependencies]\nx=1"
            ))),
            ["serde", "tokio"]
        );
        let go = "require (\n\tgithub.com/a/b v1\n\t// c\n)\nrequire github.com/x/y v2\nrequire github.com/a/b v3";
        assert_eq!(s(go_mod(&u(go))), ["b", "y"]);
        assert_eq!(
            s(pom_xml(&u(
                "<dependency><artifactId> a </artifactId></dependency><dependency></dependency>"
            ))),
            ["a"]
        );
    }

    #[test]
    fn gradle_and_pubspec() {
        assert_eq!(
            s(gradle(&u("implementation(\"g:art:1\")\napi 'a:b:c'"))),
            ["art", "b"]
        );
        let p = "name: x\ndependencies:\n  flutter:\n    sdk: flutter\n  http: ^1\ndev_dependencies:\n  t: 1\n";
        assert_eq!(s(pubspec(&u(p))), ["http"]);
    }
}
