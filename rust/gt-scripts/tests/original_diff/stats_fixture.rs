//! The repository stand-in the update-stats tests run on: sources, docs and files to sweep.

pub const README: &str = r#"# GroundTruth

[![libraries](https://img.shields.io/badge/libraries-700%2B-teal)](x) [![patterns](https://img.shields.io/badge/audit_patterns-90%2B-red)](x)
[![tests](https://img.shields.io/badge/tests-1000-brightgreen)](x) [![tools](https://img.shields.io/badge/tools-9-blue)](x)
<img alt="700+ libraries"> <img alt="90+ audit patterns"> <img alt="1000 tests"> <img alt="9 tools">

Nine tools. Docs for 700+ libraries, 90+ patterns and all 90+ patterns.
Coverage is 700+ libraries, 700+ curated, all 9 categories, 9 categories, file:line.
| 9 specialized tools |
1000 tests across 100 files. v1.0.0 and "1.0.0" and `1.0.0` and gt@1.0.0 and x=1.0.0 and 11.0.0 and v1.0.01.
"#;
pub const AUDIT: &str = "export const A = [\n  {\n    category: \"security\",\n  },\n  {\n    category: \"security\",\n  },\n  {\n    category: \"perf\",\n  },\n    category:    \"a11y\",\n];\nconst x = { category: \"inline\" };\n";
pub const REGISTRY: &str = "export const R = [\n  {\n    id: \"a\",\n  },\n  {\n    id: \"b\",\n    nested: { id: \"c\" },\n  },\n    id:  \"d\",\n];\n";
pub const TOOLS: &str = "registerSearchTool(s);\nregisterDocsTool (s);\nregister_x_tool(s);\n// registerNotATool\nregisterAuditTool(s);\n";
pub const CONSTANTS: &str = "export const SERVER_VERSION = \"1.0.0\";\nexport const REGISTRY_BADGE_SIZE = 700;\nexport const TOOL_COUNT = 9;\n";
pub const LLMS: &str = "# GroundTruth\nCovers 700+ curated libraries and 12+ libraries.\n## Tools (9)\n90 code audit patterns across 9 categories\n1000 tests across 100 files\nThe release expands the registry to 500 libraries. v1.0.0\n";
pub const SERVER: &str = "{\"name\":\"x\",\"description\":\"700+ curated libraries, live\",\"version\":\"1.0.0\",\"packages\":[]}";
pub const PKG: &str = "{\n  \"name\": \"gt\",\n  \"version\": \"1.0.0\",\n  \"description\": \"MCP, 700+ libraries\",\n  \"x\": \"700+ libraries\"\n}\n";

pub fn base() -> Vec<(&'static str, &'static str)> {
    vec![
        ("README.md", README),
        ("llms.txt", LLMS),
        ("server.json", SERVER),
        ("package.json", PKG),
        ("src/constants.ts", CONSTANTS),
        ("src/sources/audit-patterns.ts", AUDIT),
        ("src/sources/registry.ts", REGISTRY),
        ("src/server/register-tools.ts", TOOLS),
        ("src/a.test.ts", ""),
        ("src/deep/b.test.ts", ""),
        ("src/node_modules/c.test.ts", ""),
        ("src/deep/skip.test.ts.bak", ""),
    ]
}

pub fn sweepable() -> Vec<(&'static str, &'static str)> {
    let mut f = base();
    f.extend([
        ("docs/guide.md", "Install gt@1.0.0 or v1.0.0 and \"1.0.0\" and =1.0.0 and 1.0.0 and v1.0.01 and v1x0x0\n"),
        ("docs/sub/.env.json", "{\"v\": \"1.0.0\"}"), (".hidden/v.md", "v1.0.0"), ("docs/x.png", "v1.0.0"), ("docs/a.TXT", "v1.0.0"),
        ("docs/noext", "v1.0.0"), ("node_modules/m.js", "v1.0.0"), ("dist/x.js", "v1.0.0"), ("coverage/x.json", "v1.0.0"),
        (".github/w.yml", "uses: a@1.0.0"), ("CHANGELOG.md", "v1.0.0"), ("docs/CHANGELOG.md", "v1.0.0"), ("package-lock.json", "\"1.0.0\""),
        ("pnpm-lock.yaml", "v1.0.0"), ("docs/pnpm-workspace.yaml", "v1.0.0"), ("a/yarn.lock", "v1.0.0"), ("docs/sub/dir.d/f.yml", "x=1.0.0"),
        ("one.mts", "@1.0.0"), ("two.js", "v1.0.0 v1.0.0"), ("three.yaml", "\x601.0.0\x60"),
    ]);
    f
}
