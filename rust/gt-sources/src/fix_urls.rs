//! src/sources/audit-fix-urls.ts: curated remediation URLs per audit-finding class. Patterns keep
//! their source and flags and run on the linear matcher (ADR-012).

use crate::data::{list, load, rx, text};
use gt_core::rx::Rx;
use std::sync::LazyLock;

/// FixTargetGroup: `match` is the finding text the group applies to; the first `targets` entry
/// whose pattern matches wins, otherwise `fallback` (a `{q}` placeholder takes the finding).
pub struct FixTargetGroup {
    pub match_re: Rx,
    pub targets: Vec<(Rx, String)>,
    pub fallback: String,
}

/// PYTHON_FIX_URLS.
pub struct PythonFixUrls {
    pub match_re: Rx,
    pub security_match: Rx,
    pub security: String,
    pub style: String,
}

struct Fix {
    groups: Vec<FixTargetGroup>,
    python: PythonFixUrls,
    keyword_to_lib: Vec<(Rx, String)>,
}

static FIX: LazyLock<Fix> = LazyLock::new(|| {
    let n = "audit_fix_urls";
    let v = load(n, include_str!("../data/audit_fix_urls.json"));
    let groups = list(n, &v["groups"])
        .iter()
        .map(|g| FixTargetGroup {
            match_re: rx(n, &g["match"]),
            targets: list(n, &g["targets"])
                .iter()
                .map(|t| (rx(n, &t[0]), text(n, &t[1])))
                .collect(),
            fallback: text(n, &g["fallback"]),
        })
        .collect();
    let p = &v["python"];
    Fix {
        groups,
        python: PythonFixUrls {
            match_re: rx(n, &p["match"]),
            security_match: rx(n, &p["securityMatch"]),
            security: text(n, &p["security"]),
            style: text(n, &p["style"]),
        },
        keyword_to_lib: list(n, &v["keywordToLib"])
            .iter()
            .map(|k| (rx(n, &k[0]), text(n, &k[1])))
            .collect(),
    }
});

/// FIX_TARGET_GROUPS, in order.
pub fn fix_target_groups() -> &'static [FixTargetGroup] {
    &FIX.groups
}

/// PYTHON_FIX_URLS.
pub fn python_fix_urls() -> &'static PythonFixUrls {
    &FIX.python
}

/// KEYWORD_TO_LIB, in order.
pub fn keyword_to_lib() -> &'static [(Rx, String)] {
    &FIX.keyword_to_lib
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::u;

    #[test]
    fn tables_compile_and_count() {
        assert_eq!(fix_target_groups().len(), 6);
        assert_eq!(
            fix_target_groups()
                .iter()
                .map(|g| g.targets.len())
                .sum::<usize>(),
            6 + 7 + 10 + 7
        );
        assert_eq!(keyword_to_lib().len(), 7);
        assert!(python_fix_urls().style.ends_with("pep-0008/"));
    }

    #[test]
    fn groups_pick_the_first_matching_target() {
        let g = &fix_target_groups()[0];
        let finding = u("Floating promises in handler");
        assert!(g.match_re.test(&finding));
        let hit = g.targets.iter().find(|(re, _)| re.test(&finding));
        assert_eq!(
            hit.map(|(_, url)| url.as_str()),
            Some("https://typescript-eslint.io/rules/no-floating-promises/")
        );
        assert!(fix_target_groups()[2].fallback.contains("{q}"));
    }

    #[test]
    fn keyword_table_maps_findings_to_registry_ids() {
        let lib = |t: &str| {
            keyword_to_lib()
                .iter()
                .find(|(re, _)| re.test(&u(t)))
                .map(|(_, id)| id.as_str())
        };
        assert_eq!(lib("Next.js async params"), Some("vercel/next.js"));
        assert_eq!(lib("zod schema"), Some("colinhacks/zod"));
        assert_eq!(lib("nothing here"), None);
        assert!(python_fix_urls().security_match.test(&u("os.system call")));
        assert!(python_fix_urls().match_re.test(&u("pickle loads")));
    }
}
