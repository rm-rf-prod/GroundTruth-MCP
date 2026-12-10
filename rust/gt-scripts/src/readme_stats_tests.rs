use super::*;
use crate::testkit;
use serde_json::json;

fn stats(tools: usize) -> Stats {
    Stats {
        library_badge_size: 795,
        pattern_count: 107,
        category_count: 12,
        tool_count: tools,
        test_file_count: 267,
        test_count: json!(2060),
    }
}

const README: &str = "![libs](https://img.shields.io/badge/libraries-700%2B-teal) ![p](https://img.shields.io/badge/audit_patterns-90%2B-red)
![t](https://img.shields.io/badge/tests-1-brightgreen) alt=\"1+ libraries\" alt=\"2+ audit patterns\" alt=\"3 tests\"
Six tools. | 6 specialized tools | https://img.shields.io/badge/tools-6-blue alt=\"6 tools\"
all 50+ patterns, 60+ patterns and 70+ libraries. Coverage is 80+ libraries. 90+ curated, all 5 categories
and 5 categories, file:line. 10 tests across 3 files
";

#[test]
fn every_count_claim_is_rewritten() {
    let dir = testkit::tree(&[("README.md", README)]);
    update_readme(dir.path(), &stats(14)).expect("updates");
    assert_eq!(
        testkit::read(dir.path(), "README.md"),
        "![libs](https://img.shields.io/badge/libraries-795%2B-teal) ![p](https://img.shields.io/badge/audit_patterns-107%2B-red)
![t](https://img.shields.io/badge/tests-2060-brightgreen) alt=\"795+ libraries\" alt=\"107+ audit patterns\" alt=\"2060 tests\"
14 tools. | 14 specialized tools | https://img.shields.io/badge/tools-14-blue alt=\"14 tools\"
all 107+ patterns, 107+ patterns and 795+ libraries. Coverage is 795+ libraries. 795+ curated, all 12 categories
and 12 categories, file:line. 2060 tests across 267 files
"
    );
}

#[test]
fn small_tool_counts_are_spelled_out() {
    let dir = testkit::tree(&[("README.md", "Nine tools.\n")]);
    update_readme(dir.path(), &stats(6)).expect("updates");
    assert_eq!(testkit::read(dir.path(), "README.md"), "Six tools.\n");
    update_readme(dir.path(), &stats(0)).expect("updates");
    assert_eq!(testkit::read(dir.path(), "README.md"), "Zero tools.\n");
}

#[test]
fn constants_change_only_the_two_derived_values() {
    let src = "export const SERVER_VERSION = \"1\";\nexport const REGISTRY_BADGE_SIZE = 1;\nconst TOOL_COUNT   =   2;\n";
    let dir = testkit::tree(&[("src/constants.ts", src)]);
    update_constants(dir.path(), &stats(14)).expect("updates");
    assert_eq!(
        testkit::read(dir.path(), "src/constants.ts"),
        "export const SERVER_VERSION = \"1\";\nexport const REGISTRY_BADGE_SIZE = 795;\nconst TOOL_COUNT = 14;\n"
    );
}

#[test]
fn a_test_count_that_is_not_a_number_prints_as_js() {
    let mut s = stats(14);
    s.test_count = json!("$&");
    let dir = testkit::tree(&[("README.md", "alt=\"1 tests\"\n")]);
    update_readme(dir.path(), &s).expect("updates");
    assert_eq!(
        testkit::read(dir.path(), "README.md"),
        "alt=\"alt=\"1 tests\" tests\"\n"
    );
}
