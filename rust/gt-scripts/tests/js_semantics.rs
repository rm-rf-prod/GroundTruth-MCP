//! The JS semantics the scripts lean on, against Node on seeded random input: node:path (join,
//! normalize, resolve, extname), decodeURIComponent and the fixed-point decode, and the
//! String.replace substitution patterns, with a string pattern and with a regex.

use gt_core::s16::{string, u};
use gt_scripts::{jsjson, jspath, jsrepl, safe_path};

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn pick<'a>(&mut self, list: &[&'a str]) -> &'a str {
        list[self.below(list.len())]
    }

    fn build(&mut self, list: &[&str], max: usize) -> String {
        (0..self.below(max + 1)).map(|_| self.pick(list)).collect()
    }
}

const PATH_TOKENS: [&str; 16] = [
    "a", "b", ".", "..", "/", "/", "x.y", ".hidden", "a.b.c", "", "//", "...", "~", " ", "\\",
    "\u{e9}",
];
const PERCENT: [&str; 20] = [
    "%",
    "2",
    "5",
    "e",
    "E",
    "F",
    "C",
    "3",
    "A",
    "0",
    "8",
    "%25",
    "%2e",
    "%2F",
    "%C3%A9",
    "%E2%82%AC",
    "%F0%9F%98%80",
    "%80",
    "a",
    "/",
];
const TEXT: [&str; 10] = ["a", "b", "ab", "aab", "$", "x", " ", "1", "\n", "\u{e9}"];
const REPL: [&str; 18] = [
    "$$", "$&", "$\x60", "$'", "$1", "$01", "$10", "$2", "$<n>", "$<", "$", "$0", "$00", "$x", "-",
    "a", "$11", "$$&",
];
const SOURCES: [&str; 8] = [
    "a",
    "(a)(b)?",
    "(a)|(b)",
    "\\d+",
    "^",
    "$",
    "",
    "(x)(y)?(z)?",
];

fn q(s: &str) -> String {
    jsjson::quote(s)
}

fn list(items: &[String]) -> String {
    format!("[{}]", items.join(","))
}

#[test]
fn path_decode_and_replace_agree_with_node() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let mut cases: Vec<(String, String)> = Vec::new(); // (kind, js array of arguments)
    for _ in 0..4000 {
        let p: Vec<String> = (0..1 + rng.below(3))
            .map(|_| rng.build(&PATH_TOKENS, 6))
            .collect();
        cases.push((
            "join".into(),
            list(&p.iter().map(|s| q(s)).collect::<Vec<_>>()),
        ));
        let s = rng.build(&PATH_TOKENS, 8);
        cases.push(("normalize".into(), list(&[q(&s)])));
        cases.push(("extname".into(), list(&[q(&s)])));
        let rel = rng.build(&PATH_TOKENS, 8);
        cases.push(("resolve".into(), list(&[q("/base/dir"), q(&rel)])));
        let d = rng.build(&PERCENT, 8);
        cases.push(("decode".into(), list(&[q(&d)])));
        cases.push(("fully".into(), list(&[q(&d)])));
        let (text, pat, repl) = (
            rng.build(&TEXT, 6),
            rng.build(&TEXT, 2),
            rng.build(&REPL, 4),
        );
        cases.push(("replace_str".into(), list(&[q(&text), q(&pat), q(&repl)])));
        let (src, flags) = (rng.pick(&SOURCES), if rng.below(2) == 0 { "g" } else { "" });
        cases.push(("rep".into(), list(&[q(&text), q(src), q(flags), q(&repl)])));
    }
    let body = format!(
        "[{}]",
        cases
            .iter()
            .map(|(k, a)| format!("[{},{a}]", q(k)))
            .collect::<Vec<_>>()
            .join(",")
    );
    let dir = tempfile::tempdir().expect("dir");
    let file = dir.path().join("cases.json");
    std::fs::write(&file, body).expect("write");
    let script = "const path = require('path'); const fs = require('fs'); const cases = JSON.parse(fs.readFileSync(process.argv[1], 'utf8')); \
        const fully = (input) => { let r = String(input); for (let i = 0; i < 10; i++) { try { const d = decodeURIComponent(r); if (d === r) break; r = d; } catch { break; } } return r; }; \
        const run = { join: (a) => path.join(...a), normalize: (a) => path.normalize(a[0]), extname: (a) => path.extname(a[0]), resolve: (a) => path.resolve(a[0], a[1]), \
        decode: (a) => { try { return decodeURIComponent(a[0]); } catch { return null; } }, fully: (a) => fully(a[0]), replace_str: (a) => a[0].replace(a[1], a[2]), \
        rep: (a) => a[0].replace(new RegExp(a[1], a[2]), a[3]) }; \
        process.stdout.write(JSON.stringify(cases.map(([k, ...a]) => run[k](a.flat() ))));";
    let out = std::process::Command::new("/usr/bin/node")
        .args(["-e", script, &file.to_string_lossy()])
        .output()
        .expect("node");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let expected: Vec<serde_json::Value> =
        serde_json::from_slice(&out.stdout).expect("node output");
    assert_eq!(expected.len(), cases.len());
    let mut wrong = Vec::new();
    for ((kind, args), want) in cases.iter().zip(&expected) {
        let a: Vec<String> = serde_json::from_str(args).expect("args");
        let got = match kind.as_str() {
            "join" => serde_json::json!(jspath::join(
                &a.iter().map(String::as_str).collect::<Vec<_>>()
            )),
            "normalize" => serde_json::json!(jspath::normalize(&a[0])),
            "extname" => serde_json::json!(jspath::extname(&a[0])),
            "resolve" => serde_json::json!(jspath::resolve(&a[0], &a[1])),
            "decode" => safe_path::decode_uri_component(&a[0])
                .map_or(serde_json::Value::Null, |s| serde_json::json!(s)),
            "fully" => serde_json::json!(safe_path::fully_decode(&a[0])),
            "replace_str" => serde_json::json!(string(&jsrepl::replace_str(
                &u(&a[0]),
                &u(&a[1]),
                &u(&a[2])
            ))),
            _ => serde_json::json!(string(&jsrepl::rep(&u(&a[0]), &a[1], &a[2], &u(&a[3])))),
        };
        if &got != want {
            wrong.push(format!("{kind} {args}\n  node: {want}\n  port: {got}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} differ, first ones:\n{}",
        wrong.len(),
        cases.len(),
        wrong
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
