//! JSON.parse of the port against Node: the same value (as JSON.stringify writes it) or the same
//! V8 error text, for 70000 seeded random near-JSON strings and edited real documents. Fails, never skips, without node.

use gt_scripts::{jsjson, json_parse};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const TOKENS: [&str; 56] = [
    "{",
    "}",
    "[",
    "]",
    ",",
    ":",
    " ",
    "\n",
    "\t",
    "\r",
    "\"a\"",
    "\"b c\"",
    "\"\\u00e9\"",
    "\"\\ud83d\\ude00\"",
    "\"\\n\"",
    "\"\\/\"",
    "\"\\x\"",
    "\"\\u12\"",
    "\"",
    "\\",
    "'",
    "1",
    "-1",
    "0",
    "01",
    "-",
    "-0",
    "1.5",
    "1.",
    ".5",
    "1e5",
    "1e+",
    "1E-2",
    "0.0e0",
    "123456789012345678901234567890",
    "1e400",
    "true",
    "tru",
    "false",
    "fals",
    "null",
    "nul",
    "nulll",
    "undefined",
    "NaN",
    "\u{e9}",
    "\u{20ac}",
    "\u{2028}",
    "\u{feff}",
    "\u{0}",
    "\u{1}",
    "\u{7f}",
    "//",
    "/*",
    "x",
    "\"k\":",
];

fn input(rng: &mut Rng) -> String {
    let n = 1 + rng.below(14);
    let mut s = String::new();
    for _ in 0..n {
        s.push_str(TOKENS[rng.below(TOKENS.len())]);
    }
    if rng.below(8) == 0 {
        s = s.repeat(1 + rng.below(6));
    }
    s
}

/// A valid document with one random edit: a char dropped, inserted, replaced or the tail cut.
fn mutated(rng: &mut Rng, docs: &[String]) -> String {
    let mut chars: Vec<char> = docs[rng.below(docs.len())].chars().collect();
    for _ in 0..1 + rng.below(2) {
        let at = rng.below(chars.len());
        let pick = TOKENS[rng.below(TOKENS.len())]
            .chars()
            .next()
            .unwrap_or(' ');
        match rng.below(4) {
            0 => {
                chars.remove(at);
            }
            1 => chars.insert(at, pick),
            2 => chars[at] = pick,
            _ => chars.truncate(at),
        }
        if chars.is_empty() {
            break;
        }
    }
    chars.into_iter().collect()
}

fn js_string(s: &str) -> String {
    jsjson::quote(s)
}

#[test]
fn json_parse_agrees_with_node_on_random_near_json() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let real = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../package.json"))
        .expect("real package.json");
    let docs = vec![real, "{\"a\": [1, 2.5e3, {\"b\": null, \"c\": \"x\\ny\"}], \"long\": \"0123456789012345678901234567890123456789\"}".to_owned(), "[true, false, null, \"\\u00e9\", -0.5]".to_owned()];
    let mut inputs: Vec<String> = [
        "",
        " ",
        "{\"a\":1}",
        "[1,2",
        "{\"a\":1,}",
        "[,]",
        "{,}",
        "\"abc",
        "tru",
        "{\"a\" 1}",
        "[1 2]",
        "01",
        "-",
        "1e",
        "\"\\u00\"",
        "\u{0}",
        "[1]x",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    inputs.extend((0..30_000).map(|_| input(&mut rng)));
    inputs.extend((0..40_000).map(|_| mutated(&mut rng, &docs)));
    let list = format!(
        "[{}]",
        inputs
            .iter()
            .map(|s| js_string(s))
            .collect::<Vec<_>>()
            .join(",")
    );
    let dir = tempfile::tempdir().expect("dir");
    let file = dir.path().join("inputs.json");
    std::fs::write(&file, list).expect("write inputs");
    let script = "const fs = require('fs'); const inputs = JSON.parse(fs.readFileSync(process.argv[1], 'utf8')); \
        const out = inputs.map((s) => { try { return { ok: JSON.stringify(JSON.parse(s)) }; } catch (e) { return { err: e.name + ': ' + e.message }; } }); \
        process.stdout.write(JSON.stringify(out));";
    let run = std::process::Command::new("/usr/bin/node")
        .args(["-e", script, &file.to_string_lossy()])
        .output()
        .expect("node");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let expected: Vec<serde_json::Value> =
        serde_json::from_slice(&run.stdout).expect("node output");
    assert_eq!(expected.len(), inputs.len());
    let mut wrong = Vec::new();
    for (s, want) in inputs.iter().zip(&expected) {
        let got = match json_parse::parse_str(s) {
            Ok(v) => serde_json::json!({"ok": jsjson::stringify(&v, None)}),
            Err(e) => serde_json::json!({"err": format!("{}: {}", e.class, e.message)}),
        };
        if &got != want {
            wrong.push(format!("{s:?}\n  node: {want}\n  port: {got}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} differ, first ones:\n{}",
        wrong.len(),
        inputs.len(),
        wrong
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
