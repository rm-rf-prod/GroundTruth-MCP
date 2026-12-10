//! The linear matcher against regress: same matches and same groups on generated text, and
//! bounded time on the texts that make a backtracking engine blow up.

use super::re_corpus::CORPUS;
use super::rx::Rx;
use serde_json::Value;

const TOKENS: &[&str] = &[
    "<",
    ">",
    "</",
    "<script",
    "</script",
    "<style",
    "</style",
    "<head",
    "</head>",
    "<a ",
    "href=\"",
    "\"",
    "'",
    "!",
    "[",
    "]",
    "(",
    ")",
    "](",
    "https://",
    "exfil",
    "webhook.site",
    "\n",
    "\r\n",
    " ",
    "\t",
    "a",
    "b",
    "i",
    "s",
    "k",
    "\u{131}",
    "\u{17f}",
    "\u{212a}",
    "-",
    "--",
    "<!--",
    "-->",
    "--!>",
    ":",
    "new ",
    "instruction",
    "s",
    "ignore previous instructions",
    "#",
    "## ",
    "```",
    "~~~",
    "\u{2028}",
    "1",
    "2024",
    "v1.2.3",
    ".",
    "/",
    "\u{a9}",
    "\u{2190}",
    "|",
    "{",
    "}",
    "*",
    "_",
    "&",
    ";",
    "=",
    "x",
    "<div",
    "</div>",
    "<p>",
    "</p>",
    "<tr>",
    "<td>",
    "</td>",
    "</tr>",
    "<table>",
    "<br/>",
    "<code>",
    "</code>",
    "<pre>",
    "</pre>",
    "<nav>",
    "</nav>",
    "<b>",
    "</b>",
    "<li>",
    "</li>",
    "data-cfemail=\"",
    "ab12",
    "/cdn-cgi/l/email-protection",
    "[email protected]",
    "cookies",
    "SYSTEM:",
    "html",
    "body",
    "main",
    "class=\"",
    "content",
    "Home > ",
    "Skip to content",
    "name = ",
    "version",
    "react",
    "@",
    "\u{1F600}",
];

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn text(rng: &mut Rng) -> Vec<u16> {
    let n = rng.next(40);
    let s: String = (0..n).map(|_| TOKENS[rng.next(TOKENS.len())]).collect();
    // A lone surrogate token is dropped by String; encode it by hand 1 time in 20.
    let mut u: Vec<u16> = s.encode_utf16().collect();
    if rng.next(20) == 0 {
        u.extend(&"\u{1F600}".encode_utf16().take(1).collect::<Vec<u16>>());
    }
    u
}

fn table(json: &str) -> Vec<(String, String)> {
    let v: Value = serde_json::from_str(json).unwrap();
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p[0].as_str().unwrap().to_owned(),
                p[1].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn groups(re: &Rx, t: &[u16]) -> Vec<Vec<Option<(usize, usize)>>> {
    re.all(t).into_iter().map(|m| m.groups).collect()
}

#[test]
fn linear_matcher_equals_regress_on_every_pattern() {
    let mut patterns: Vec<(String, String)> = CORPUS
        .iter()
        .map(|(s, f)| ((*s).into(), (*f).into()))
        .collect();
    patterns.extend(table(include_str!("../data/nav.json")));
    patterns.extend(table(include_str!("../data/injection.json")));
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let inputs: Vec<Vec<u16>> = (0..3000).map(|_| text(&mut rng)).collect();
    let mut linear = 0;
    for (src, flags) in &patterns {
        let fast = Rx::try_new(src, flags).unwrap();
        let reference = Rx::try_regress(src, flags, false).unwrap();
        linear += usize::from(fast.is_linear());
        for t in &inputs {
            assert_eq!(
                groups(&fast, t),
                groups(&reference, t),
                "{src} /{flags} on {:?}",
                String::from_utf16_lossy(t)
            );
        }
    }
    let slow: Vec<&str> = patterns
        .iter()
        .filter(|(s, f)| !Rx::try_new(s, f).unwrap().is_linear())
        .map(|(s, _)| s.as_str())
        .collect();
    assert_eq!(linear, patterns.len(), "on regress still: {slow:?}");
}
