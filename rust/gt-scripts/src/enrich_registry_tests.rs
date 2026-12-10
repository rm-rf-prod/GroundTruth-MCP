use super::*;
use crate::testkit::{self, capture};

const REGISTRY: &str = "export const REGISTRY = [
  {
    id: \"nextjs\",
    name: \"Next.js\",
    docsUrl: \"https://nextjs.org/docs\",
  },
  {
    id: \"mdn/web\",
    docsUrl: \"https://nextjs.org/docs\",
  },
  {
    id: \"react\",
    docsUrl: \"https://react.dev/\",
    bestPracticesPaths: [\"/x\"],
  },
  {
    id: \"unknown\",
    docsUrl: \"https://nowhere.example/docs\",
  },
  {
    id: \"broken\",
    docsUrl: \"not a url\",
  },
];
";

#[test]
fn entries_gain_the_missing_tables_for_known_hosts() {
    let dir = testkit::tree(&[("docs/private/registry.ts", REGISTRY)]);
    let env = testkit::env(dir.path(), None);
    let (code, out, _) = capture(|io| crate::env::finish(io, |io| run(&env, io)));
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "Added bestPracticesPaths to 1 entries\nAdded urlPatterns to 2 entries\n"
    );
    let got = testkit::read(dir.path(), "docs/private/registry.ts");
    assert!(got.contains(
        "    docsUrl: \"https://nextjs.org/docs\",    bestPracticesPaths: [\"/docs/app/building-your-application/rendering\",\"/docs/app/building-your-application/caching\",\"/docs/app/building-your-application/optimizing\"],\n    urlPatterns: [\"/docs/app/{slug}\",\"/docs/app/building-your-application/{slug}\"],\n\n  },"
    ), "{got}");
    assert!(got.contains("bestPracticesPaths: [\"/x\"],    urlPatterns: [\"/reference/react/{slug}\",\"/learn/{slug}\"],\n\n  },"), "{got}");
    assert_eq!(got.matches("urlPatterns").count(), 2);
    assert!(got.contains("id: \"mdn/web\",\n    docsUrl: \"https://nextjs.org/docs\",\n  },"));
}

#[test]
fn a_second_run_adds_nothing() {
    let dir = testkit::tree(&[("docs/private/registry.ts", REGISTRY)]);
    let env = testkit::env(dir.path(), None);
    capture(|io| crate::env::finish(io, |io| run(&env, io)));
    let once = testkit::read(dir.path(), "docs/private/registry.ts");
    let (_, out, _) = capture(|io| crate::env::finish(io, |io| run(&env, io)));
    assert_eq!(
        out,
        "Added bestPracticesPaths to 0 entries\nAdded urlPatterns to 0 entries\n"
    );
    assert_eq!(testkit::read(dir.path(), "docs/private/registry.ts"), once);
}

#[test]
fn dollar_patterns_in_an_entry_body_expand_as_in_the_original() {
    let reg = "[\n  {\n    id: \"a\",\n    note: \"cost $$5\",\n    docsUrl: \"https://gorm.io/docs\",\n  },\n";
    let dir = testkit::tree(&[("docs/private/registry.ts", reg)]);
    let env = testkit::env(dir.path(), None);
    capture(|io| crate::env::finish(io, |io| run(&env, io)));
    assert!(testkit::read(dir.path(), "docs/private/registry.ts").contains("note: \"cost $5\""));
}

#[test]
fn a_missing_registry_is_uncaught() {
    let dir = testkit::tree(&[]);
    let env = testkit::env(dir.path(), None);
    let (code, _, err) = capture(|io| crate::env::finish(io, |io| run(&env, io)));
    assert_eq!(code, 1);
    assert!(
        err.starts_with("Error: ENOENT: no such file or directory, open"),
        "{err}"
    );
}
