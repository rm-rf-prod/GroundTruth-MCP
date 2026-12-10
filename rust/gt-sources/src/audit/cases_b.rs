//! Tests of audit patterns 27-53 (src/sources/audit-patterns.ts), each carrying the title that
//! ties it to its row in data/audit_patterns.json. Every regex goes through the re macro, written exactly
//! as in the original's regex literal; a test compares the sequence with tools/gen-sources.mjs's list.

use super::TestFn;
use super::helpers::{cmd_inject, fs_user_input};
use super::re::re;
use super::util::*;

pub(super) const CASES: &[(&str, TestFn)] = &[
    ("Server Action without input validation", |c| {
        if re!(r##"['"]use server['"]"##).test(c.line) {
            let block = slice(c.content, c.char_offset, c.char_offset + 600);
            if !has(block, "zod") && !has(block, ".parse(") && !has(block, ".safeParse(") {
                return true;
            }
        }
        false
    }),
    ("CORS wildcard — potential authentication bypass", |c| {
        re!(r##"['"][*]['"]"##).test(c.line) && re!(r##"cors|origin"##, "i").test(c.line)
    }),
    (
        "SQL built via template literal — SQL injection risk",
        |c| {
            re!(
                r##"`\s*(?:SELECT|INSERT|UPDATE|DELETE|DROP|ALTER|CREATE)\b[^`]*\$\{"##,
                "i"
            )
            .test(c.line)
        },
    ),
    ("Command injection — shell exec with dynamic input", |c| {
        cmd_inject().test(c.line)
    }),
    ("SSRF — outbound fetch with request-derived URL", |c| {
        re!(r##"(?:fetch|axios\.(?:get|post|put|delete|patch|request))\s*\(\s*(?:req\.|body\.|params\.|query\.|request\.)"##).test(c.line)
    }),
    (
        "Path traversal — file system access with user input",
        |c| fs_user_input().test(c.line),
    ),
    ("NEXT_PUBLIC_ secret — exposed in client bundle", |c| {
        re!(
            r##"NEXT_PUBLIC_(?:SECRET|TOKEN|KEY|API_KEY|AUTH|PRIVATE|PASS)"##,
            "i"
        )
        .test(c.line)
    }),
    (
        "Implied eval — setTimeout/setInterval with string argument",
        |c| re!(r##"(?:setTimeout|setInterval)\s*\(\s*['"`]"##).test(c.line),
    ),
    (
        "forwardRef — unnecessary in React 19 (ref is a prop)",
        |c| re!(r##"forwardRef\s*[(<]"##).test(c.line),
    ),
    (
        "useFormState — renamed to useActionState in React 19",
        |c| re!(r##"useFormState\s*[\(<]"##).test(c.line),
    ),
    ("Array index as key — breaks list reconciliation", |c| {
        re!(r##"key=\{(?:index|i|idx|_i)\}"##).test(c.line)
    }),
    ("Event listener in useEffect without cleanup", |c| {
        if re!(r##"addEventListener\s*\(|setInterval\s*\(|\.subscribe\s*\("##).test(c.line) {
            let start = last_index_of(c.content, "useEffect", c.char_offset).unwrap_or(0);
            let nearby = slice(c.content, start, c.char_offset + 300);
            if re!(r##"useEffect"##).test(nearby) && !re!(r##"return\s*\(\s*\)\s*=>"##).test(nearby)
            {
                return true;
            }
        }
        false
    }),
    (
        "Hook called conditionally — violates Rules of Hooks",
        |c| {
            if re!(r##"^\s*use[A-Z]"##).test(c.line) && re!(r##"\("##).test(c.line) {
                let prev = join_lines(c.lines, c.line_index.saturating_sub(3), c.line_index, " ");
                if re!(r##"\bif\s*\(|\}\s*else|\bfor\s*\(|\bwhile\s*\("##).test(&prev) {
                    return true;
                }
            }
            false
        },
    ),
    (
        "Component called as function — must be used as JSX",
        |c| re!(r##"\{[A-Z][A-Za-z]+\(\)"##).test(c.line) && !re!(r##"new\s"##).test(c.line),
    ),
    (
        "Side effect at module/render scope — use useEffect",
        |c| {
            re!(r##"^\s*(?:fetch|axios|localStorage\.|sessionStorage\.|document\.|window\.location)"##).test(c.line) && !re!(r##"(?:const|let|var|return|export|import)\s"##).test(c.line)
        },
    ),
    (
        "Sync cookies()/headers() — must await in Next.js 16",
        |c| {
            re!(r##"(?:cookies|headers|draftMode)\s*\(\s*\)"##).test(c.line)
                && !re!(r##"await"##).test(c.line)
                && !re!(r##"^import"##).test(trim(c.line))
        },
    ),
    ("Sync params access — must await in Next.js 16", |c| {
        re!(r##"\bparams\.(?!then|catch|finally|constructor)"##).test(c.line)
            && !re!(r##"await"##).test(c.line)
            && !re!(r##"const params"##).test(c.line)
    }),
    (
        "'use client' on layout — forces entire subtree to client bundle",
        |c| {
            re!(r##"['"]use client['"]"##).test(c.line)
                && re!(r##"layout"##).test(slice(c.content, 0, 80))
        },
    ),
    ("@tailwind directive — Tailwind v4 uses @import", |c| {
        re!(r##"@tailwind\s+(?:base|components|utilities)"##).test(c.line)
    }),
    ("Route Handler without error handling", |c| {
        re!(r##"export\s+async\s+function\s+(?:GET|POST|PUT|DELETE|PATCH)\s*\("##).test(c.line)
            && !c.content_has("try {")
            && !c.content_has("catch (")
            && !c.content_has("catch(")
    }),
    (
        "middleware.ts is deprecated in Next.js 16 (renamed to proxy.ts)",
        |c| {
            re!(r##"export\s+(?:default\s+)?function\s+middleware\b"##).test(c.line)
                || re!(r##"export\s+\{\s*middleware\s+as\s+default\s*\}"##).test(c.line)
        },
    ),
    ("Page without metadata export — missing SEO", |c| {
        re!(r##"^export\s+default\s+(?:async\s+)?function\s+[A-Z]"##).test(c.line)
            && !c.content_has("metadata")
            && !c.content_has("generateMetadata")
    }),
    ("any type — disables type checking", |c| {
        re!(r##":\s*any\b"##).test(c.line)
            && !starts_trimmed(c.line, "//")
            && !c.has("eslint-disable")
    }),
    (
        "Non-null assertion (!) — potential runtime TypeError",
        |c| re!(r##"[a-zA-Z0-9_\])]!\.[a-zA-Z]"##).test(c.line) && !starts_trimmed(c.line, "//"),
    ),
    ("Exported function missing return type", |c| {
        re!(r##"^export\s+(?:async\s+)?function\s+[a-z]"##).test(c.line)
            && re!(r##"\)\s*\{"##).test(c.line)
            && !re!(r##"\)\s*:\s*"##).test(c.line)
    }),
    ("@ts-ignore suppresses type errors", |c| {
        re!(r##"@ts-ignore\b"##).test(c.line)
    }),
    ("Unhandled Promise — missing await or .catch()", |c| {
        re!(r##"^\s*(?!(?:return|const|let|var|await|throw|export|void)\s)(?:[a-zA-Z_$][a-zA-Z0-9_$.]*\s*\()"##).test(c.line) && re!(r##"\basync\b|\bPromise\b"##).test(c.line)
    }),
];
