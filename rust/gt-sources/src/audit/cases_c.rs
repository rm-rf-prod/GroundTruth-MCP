//! Tests of audit patterns 54-80 (src/sources/audit-patterns.ts), each carrying the title that
//! ties it to its row in data/audit_patterns.json. Every regex goes through the re macro, written exactly
//! as in the original's regex literal; a test compares the sequence with tools/gen-sources.mjs's list.

use super::TestFn;
use super::re::re;
use super::util::*;
use gt_core::s16;

pub(super) const CASES: &[(&str, TestFn)] = &[
    ("require() in TypeScript — use import", |c| {
        re!(r##"\brequire\s*\(['"]"##).test(c.line)
            && !re!(r##"^\/\/"##).test(trim(c.line))
            && !re!(r##"\.d\.ts"##).test(c.line)
    }),
    ("Double type assertion (as unknown as T)", |c| {
        re!(r##"\bas\s+unknown\s+as\b"##).test(c.line) && !starts_trimmed(c.line, "//")
    }),
    ("console.log in production code", |c| {
        re!(r##"\bconsole\.log\s*\("##).test(c.line) && !starts_trimmed(c.line, "//")
    }),
    (
        "Synchronous file system operation — blocks event loop",
        |c| {
            re!(r##"\b(?:readFileSync|writeFileSync|appendFileSync|existsSync|mkdirSync|rmdirSync|readdirSync)\s*\("##).test(c.line)
        },
    ),
    ("Unhandled callback error — swallowed failure", |c| {
        re!(r##"function\s*\(\s*(?:err|error)\s*,\s*\w+\s*\)"##).test(c.line)
            && !re!(r##"if\s*\(\s*(?:err|error)\b"##).test(c.line)
    }),
    ("process.exit() — abrupt shutdown without cleanup", |c| {
        re!(r##"\bprocess\.exit\s*\("##).test(c.line) && !starts_trimmed(c.line, "//")
    }),
    ("HTTP fetch in production — use HTTPS", |c| {
        re!(r##"fetch\s*\(\s*['"]http:\/\/"##).test(c.line)
            || re!(r##"axios\.(?:get|post|put|delete)\s*\(\s*['"]http:\/\/"##).test(c.line)
    }),
    ("SQL injection via f-string or % formatting", |c| {
        let Some(at) = search(re!(r##"\.execute\s*\("##), c.line) else {
            return false;
        };
        let rest = &c.line[at..];
        let f = search(re!(r##"f['"]"##), rest);
        f.is_some_and(|f| has_from(rest, "{", f))
            || re!(r##"['"]\s*%\s*(?:\(|[a-zA-Z_])"##).test(rest)
            || re!(r##"\.format\s*\("##).test(rest)
    }),
    ("eval() or exec() with dynamic input", |c| {
        re!(r##"\beval\s*\("##).test(c.line) || re!(r##"\bexec\s*\("##).test(c.line)
    }),
    ("subprocess with shell=True", |c| {
        let Some(at) = search(re!(r##"subprocess\.\w+\s*\("##), c.line) else {
            return false;
        };
        re!(r##"shell\s*=\s*True"##).test(&c.line[at..])
    }),
    ("os.system() call — command injection risk", |c| {
        re!(r##"\bos\.system\s*\("##).test(c.line)
    }),
    ("Bare except clause swallows all errors", |c| {
        re!(r##"^\s*except\s*:"##).test(c.line)
    }),
    ("pickle.loads() from untrusted source", |c| {
        re!(r##"\bpickle\.loads?\s*\("##).test(c.line)
    }),
    ("MD5 or SHA1 used for password hashing", |c| {
        re!(r##"hashlib\.(md5|sha1)\s*\("##).test(c.line)
            || re!(r##"new\s*\(\s*['"](?:md5|sha1)['"]\s*\)"##).test(c.line)
    }),
    (
        "requests with verify=False — TLS validation disabled",
        |c| {
            let Some(at) = search(re!(r##"requests\.\w+\s*\("##), c.line) else {
                return false;
            };
            re!(r##"verify\s*=\s*False"##).test(&c.line[at..])
        },
    ),
    ("Mutable default argument", |c| {
        re!(r##"def\s+\w+\s*\([^()]*=\s*(?:\[\]|\{\}|set\s*\(\))"##).test(c.line)
    }),
    ("print() in production code", |c| {
        if c.file_path.is_some_and(|p| s16::ends_with(p, ".ipynb")) {
            return false;
        }
        re!(r##"\bprint\s*\("##).test(c.line)
    }),
    (
        "open() with user-controlled path — path traversal risk",
        |c| {
            if !re!(r##"\bopen\s*\("##).test(c.line) {
                return false;
            }
            let nearby = join_lines(
                c.lines,
                c.line_index.saturating_sub(5),
                c.line_index + 1,
                " ",
            );
            re!(r##"request\.|args\[|kwargs\[|input\(|sys\.argv"##).test(&nearby)
        },
    ),
    ("v-for without :key", |c| {
        c.has("v-for") && !c.has(":key") && !c.has("v-bind:key")
    }),
    ("Mutating props directly", |c| {
        re!(r##"props\.\w+\s*="##).test(c.line)
    }),
    ("Options API data() in Composition API project", |c| {
        re!(r##"^\s*data\s*\(\s*\)\s*\{"##).test(c.line)
    }),
    ("Svelte 4 reactive declaration in Svelte 5 project", |c| {
        re!(r##"^\s*\$:\s+"##).test(c.line)
    }),
    ("Svelte 4 event directive in Svelte 5 project", |c| {
        re!(r##"\bon:[a-z]+="##, "i").test(c.line)
    }),
    ("Svelte 4 createEventDispatcher in Svelte 5 project", |c| {
        re!(r##"createEventDispatcher"##).test(c.line)
    }),
    ("Manual subscription without cleanup in ngOnInit", |c| {
        if !c.has(".subscribe(") || !c.content_has("ngOnInit") {
            return false;
        }
        !(c.content_has("takeUntilDestroyed") || c.content_has("ngOnDestroy"))
    }),
    ("Mutable @Input() property", |c| {
        re!(r##"@Input\(\)(?!\s*readonly)"##).test(c.line)
    }),
    ("Legacy *ngIf / *ngFor structural directive", |c| {
        re!(r##"\*ngIf=|\*ngFor=|\*ngSwitch(?:Case|Default)?\b"##).test(c.line)
    }),
];
