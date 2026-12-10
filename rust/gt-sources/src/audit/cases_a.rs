//! Tests of audit patterns 0-26 (src/sources/audit-patterns.ts), each carrying the title that
//! ties it to its row in data/audit_patterns.json. Every regex goes through the re macro, written exactly
//! as in the original's regex literal; a test compares the sequence with tools/gen-sources.mjs's list.

use super::TestFn;
use super::helpers::{dsin, dynamic_code};
use super::re::re;
use super::util::*;

pub(super) const CASES: &[(&str, TestFn)] = &[
    ("Image missing width/height — causes CLS", |c| {
        re!(r##"<img\b"##).test(c.line)
            && !re!(r##"width="##).test(c.line)
            && !re!(r##"height="##).test(c.line)
    }),
    ("Raw <img> tag — use next/image instead", |c| {
        re!(r##"<img\b"##).test(c.line) && !starts_trimmed(c.line, "//")
    }),
    ("100vh — use 100dvh for mobile viewport", |c| {
        re!(r##"\b100vh\b"##).test(c.line)
    }),
    ("Missing font-display — causes FOIT", |c| {
        re!(r##"@font-face"##).test(c.line) && !c.content_has("font-display")
    }),
    (
        "Inline @media breakpoint — use Tailwind responsive prefix",
        |c| re!(r##"@media\s*\(\s*max-width\s*:\s*\d+px"##).test(c.line),
    ),
    ("CSS @import — blocks parallel stylesheet loading", |c| {
        re!(r##"^\s*@import\s+(?!['"]tailwindcss)"##).test(c.line)
    }),
    ("Render-blocking <script> without async or defer", |c| {
        re!(r##"<script\s(?:(?!<script\s)[^>])*src="##).test(c.line)
            && !re!(r##"\basync\b"##).test(c.line)
            && !re!(r##"\bdefer\b"##).test(c.line)
            && !re!(r##"type=["']module["']"##).test(c.line)
    }),
    ("Missing loading='lazy' on image", |c| {
        re!(r##"<img\b"##).test(c.line) && !c.has("loading=") && !c.has("priority")
    }),
    (
        "useEffect data fetching — use Server Components or SWR",
        |c| {
            if re!(r##"useEffect\s*\("##).test(c.line) {
                let block = slice(c.content, c.char_offset, c.char_offset + 400);
                if re!(r##"\bfetch\s*\(|axios\."##).test(block) {
                    return true;
                }
            }
            false
        },
    ),
    ("Barrel index file — prevents tree-shaking", |c| {
        re!(r##"^export\s+\{"##).test(c.line) || re!(r##"^export\s+\*\s+from"##).test(c.line)
    }),
    ("No Suspense around async data component", |c| {
        re!(r##"async\s+function\s+[A-Z]"##).test(c.line) && !c.content_has("Suspense")
    }),
    (
        "document.querySelector in React component — use useRef",
        |c| re!(r##"document\.querySelector\s*\("##).test(c.line),
    ),
    (
        "Object/array created inline in JSX — causes unnecessary re-renders",
        |c| {
            re!(r##"style=\{\{"##).test(c.line)
                || re!(r##"(?:className|style|options|config)=\{\["##).test(c.line)
        },
    ),
    ("Missing fetchpriority on LCP image", |c| {
        re!(r##"<img\b"##).test(c.line)
            && !c.has("fetchpriority")
            && !c.has("priority")
            && !c.has("loading=")
    }),
    ("Image missing alt — WCAG 1.1.1 failure", |c| {
        if c.has("alt=") {
            return false;
        }
        if re!(r##"<img\b"##).test(c.line) {
            return true;
        }
        let Some(at) = search(re!(r##"\bImage\b"##), c.line) else {
            return false;
        };
        has_from(c.line, "src=", at + 6)
    }),
    ("onClick on non-interactive element — WCAG 2.1.1", |c| {
        re!(r##"<(?:div|span|p|section|li)\s(?:(?!<(?:div|span|p|section|li)\s)[^>])*onClick"##)
            .test(c.line)
    }),
    ("Icon-only button missing aria-label", |c| {
        re!(r##"<button(?:(?!<button)[^>])*>\s*<(?:svg|Icon)"##).test(c.line)
            && !c.has("aria-label")
            && !c.has("aria-labelledby")
    }),
    ("Input without label — WCAG 1.3.1", |c| {
        re!(r##"<input\b"##).test(c.line) && !c.has("aria-label") && !c.has("id=")
    }),
    ("outline: none — removes visible focus indicator", |c| {
        re!(r##"outline\s*:\s*(?:none|0)\b"##).test(c.line)
    }),
    ("Positive tabIndex — breaks natural tab order", |c| {
        re!(r##"tabIndex\s*=\s*['"]\s*[1-9]"##).test(c.line)
    }),
    (
        "role='button' on non-button element — use <button>",
        |c| re!(r##"role=["']button["']"##).test(c.line) && !re!(r##"<button\b"##).test(c.line),
    ),
    (
        "href='#' or href='javascript:' — inaccessible link",
        |c| re!(r##"href=["'](?:#|javascript:)["']"##).test(c.line),
    ),
    ("Missing lang attribute on <html>", |c| {
        re!(r##"<html\b"##).test(c.line) && !c.has("lang=")
    }),
    ("prefers-reduced-motion not respected", |c| {
        re!(r##"(?:animation|transition)\s*:"##).test(c.line)
            && !c.content_has("prefers-reduced-motion")
    }),
    (
        "Unsafe HTML injection without sanitization — XSS risk",
        |c| dsin().test(c.line) && !c.has("DOMPurify") && !c.has("sanitize"),
    ),
    ("Dynamic code execution — RCE risk", |c| {
        dynamic_code().test(c.line)
    }),
    ("Potential hardcoded secret in source", |c| {
        re!(
            r##"(?:api_?key|secret|token|password)\s*[:=]\s*['"][a-zA-Z0-9+/]{20,}['"]"##,
            "i"
        )
        .test(c.line)
    }),
];
