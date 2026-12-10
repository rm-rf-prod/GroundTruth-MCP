//! Tests of audit patterns 81-106 (src/sources/audit-patterns.ts), each carrying the title that
//! ties it to its row in data/audit_patterns.json. Every regex goes through the re macro, written exactly
//! as in the original's regex literal; a test compares the sequence with tools/gen-sources.mjs's list.

use super::TestFn;
use super::re::re;
use super::util::*;
use gt_core::s16;

pub(super) const CASES: &[(&str, TestFn)] = &[
    ("test.only / it.only committed", |c| {
        re!(r##"(?:test|it|describe)\.only\s*\("##).test(c.line)
    }),
    ("waitForTimeout / sleep in test", |c| {
        re!(r##"waitForTimeout\s*\(\s*\d+|\.sleep\s*\(\s*\d+"##).test(c.line)
    }),
    ("console.log inside test body", |c| {
        re!(r##"^\s*console\.log\s*\("##).test(c.line)
    }),
    ("FlatList without keyExtractor", |c| {
        if !c.has("<FlatList") && !c.has("FlatList ") {
            return false;
        }
        let nearby = slice(
            c.content,
            c.char_offset.saturating_sub(500),
            c.char_offset + 500,
        );
        !has(nearby, "keyExtractor")
    }),
    ("Missing accessible prop on touchable element", |c| {
        if !re!(r##"<(?:TouchableOpacity|Pressable|TouchableHighlight)"##).test(c.line) {
            return false;
        }
        let nearby = slice(
            c.content,
            c.char_offset.saturating_sub(200),
            c.char_offset + 300,
        );
        !has(nearby, "accessibilityLabel") && !has(nearby, "aria-label")
    }),
    ("Inline style object on View or Text", |c| {
        re!(r##"<(?:View|Text|ScrollView)\s(?:(?!<(?:View|Text|ScrollView)\s)[^>])*style=\{\{"##)
            .test(c.line)
    }),
    ("Route handler exposes error stack trace", |c| {
        re!(r##"(?:err|error)\.stack|\.json\(\{(?:(?!\.json\(\{)[^}])*(?:err|error)\.message"##)
            .test(c.line)
    }),
    ("req.query used without validation", |c| {
        re!(r##"req\.query\."##).test(c.line)
    }),
    ("Route handler without try/catch", |c| {
        if !re!(r##"(app|router)\.\s*(?:get|post|put|patch|delete)\s*\("##).test(c.line) {
            return false;
        }
        let nearby = slice(c.content, c.char_offset, c.char_offset + 500);
        !re!(r##"try\s*\{"##).test(nearby)
    }),
    ("Pixel font sizes instead of rem", |c| {
        re!(r##"font-size:\s*\d+px"##).test(c.line)
    }),
    ("z-index: 9999 magic number", |c| {
        re!(r##"z-index:\s*9{3,}"##).test(c.line)
    }),
    ("Missing prefers-reduced-motion for animation", |c| {
        re!(r##"@keyframes|animation:"##).test(c.line) && !c.content_has("prefers-reduced-motion")
    }),
    ("!important overuse", |c| {
        if !c.has("!important") {
            return false;
        }
        let mut from = 0;
        for _ in 0..4 {
            let Some(at) = s16::index_of(c.content, "!important", from) else {
                return false;
            };
            from = at + 1;
        }
        true
    }),
    ("img element missing alt attribute", |c| {
        re!(r##"<img\s"##).test(c.line) && !c.has("alt=")
    }),
    ("Missing generateMetadata in Next.js page", |c| {
        if !c.has("export default") {
            return false;
        }
        if let Some(path) = c.file_path
            && !re!(r##"(^|\/)page\.(tsx|jsx|ts|js)$"##).test(path)
        {
            return false;
        }
        !c.content_has("generateMetadata") && !c.content_has("metadata =")
    }),
    ("Hardcoded <title> tag in JSX", |c| {
        re!(r##"<title>[^<{]"##).test(c.line)
    }),
    ("Hardcoded currency symbol", |c| {
        re!(r##"['"`]\$[0-9]|'\$'\s*\+|"\$"\s*\+|`\$\s*\$\{"##).test(c.line)
    }),
    ("toLocaleDateString without locale argument", |c| {
        re!(r##"\.toLocaleDateString\(\s*\)"##).test(c.line)
    }),
    ("toLocaleString without locale argument", |c| {
        re!(r##"\.toLocaleString\(\s*\)"##).test(c.line)
    }),
    ("TODO/FIXME left in code", |c| {
        (starts_trimmed(c.line, "//") || starts_trimmed(c.line, "#") || starts_trimmed(c.line, "*"))
            && re!(r##"\b(?:TODO|FIXME|HACK|XXX|WORKAROUND)\b"##, "i").test(c.line)
    }),
    ("StyleSheet.create inside component body", |c| {
        if !re!(r##"StyleSheet\.create"##).test(c.line) {
            return false;
        }
        let before = slice(c.content, c.char_offset.saturating_sub(2000), c.char_offset);
        re!(r##"(?:function\s+\w+|const\s+\w+\s*=\s*(?:[^=()]*\([^)]*\))*[^=()]*=>|class\s+\w+)"##)
            .test(before)
            && re!(r##"\breturn\s*\("##).test(before)
    }),
    (
        "Hardcoded pixel dimensions without responsive scaling",
        |c| re!(r##"(?:width|height):\s*(?:3[2-9]\d|[4-9]\d\d|\d{4,})"##).test(c.line),
    ),
    ("ScrollView wrapping FlatList or SectionList", |c| {
        if !re!(r##"<ScrollView"##).test(c.line) {
            return false;
        }
        let after = slice(c.content, c.char_offset, c.char_offset + 3000);
        re!(r##"(?:<FlatList|<SectionList)"##).test(after)
    }),
    ("Image without explicit dimensions", |c| {
        if !re!(r##"<Image\s"##).test(c.line) {
            return false;
        }
        let nearby = slice(c.content, c.char_offset, c.char_offset + 500);
        !re!(r##"(?:width|height)\s*[:=]"##).test(nearby) && !re!(r##"style="##).test(nearby)
    }),
    ("console.log or console.warn in component", |c| {
        re!(r##"\bconsole\.(?:log|warn|error|debug|info)\s*\("##).test(c.line)
    }),
    ("Missing error boundary in navigation screen", |c| {
        if !re!(r##"Screen\s+name="##).test(c.line) {
            return false;
        }
        let nearby = slice(
            c.content,
            c.char_offset.saturating_sub(500),
            c.char_offset + 500,
        );
        !re!(r##"ErrorBoundary"##).test(nearby)
    }),
];
