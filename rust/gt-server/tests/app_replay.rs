//! The recorded app cases that need no tool, replayed against the dev binary with a stub Host: stdout, stderr and
//! exit code must equal what the original printed. A case whose output carries the stub's tool marker needs the
//! real tools and is left to the app replay of the full binary.

#![cfg(feature = "dev-bin")]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use gt_net::constants::SERVER_VERSION;

const MARKER: &str = "GT_STUB_TOOL_CALL";
/// Tool-free cases compared, and cases left to the full binary (pinned: a drift means a case changed class).
const COMPARED: usize = 150;
const SKIPPED: usize = 223;

/// The recordings hold the version the original reported then; the binary reports the package.json one.
const RECORDED_VERSION: &str = "8.1.1";

fn current(recorded: Vec<u8>) -> Vec<u8> {
    match String::from_utf8(recorded) {
        Ok(text) => text.replace(RECORDED_VERSION, SERVER_VERSION).into_bytes(),
        Err(raw) => raw.into_bytes(),
    }
}

struct Case {
    name: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
    code: i32,
    stdin: Option<Vec<u8>>,
    stdout: Vec<u8>,
    stderr: String,
}

fn load(dir: &Path, name: &str) -> Case {
    let table: toml::Table =
        toml::from_str(&std::fs::read_to_string(dir.join(format!("{name}.toml"))).expect("case toml")).expect("toml parses");
    let args = table["args"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
    let env = table
        .get("env")
        .and_then(|e| e.get("add"))
        .and_then(|a| a.as_table())
        .map(|t| t.iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))).collect())
        .unwrap_or_default();
    let code = table["status"]["code"].as_integer().expect("status code") as i32;
    let read = |ext: &str| std::fs::read(dir.join(format!("{name}.{ext}"))).ok();
    Case {
        name: name.into(),
        args,
        env,
        code,
        stdin: read("stdin"),
        stdout: current(read("stdout").unwrap_or_default()),
        stderr: String::from_utf8_lossy(&current(read("stderr").unwrap_or_default())).into_owned(),
    }
}

/// `[..]` in a recorded line stands for text that differs per run.
fn line_matches(want: &str, got: &str) -> bool {
    let parts: Vec<&str> = want.split("[..]").collect();
    let mut rest = got;
    for (i, part) in parts.iter().enumerate() {
        match rest.find(part) {
            Some(at) if i > 0 || at == 0 => rest = &rest[at + part.len()..],
            _ => return false,
        }
    }
    parts.len() == 1 && rest.is_empty() || parts.len() > 1 && (rest.is_empty() || parts.last() == Some(&""))
}

fn stderr_matches(want: &str, got: &str) -> bool {
    let (w, g): (Vec<&str>, Vec<&str>) = (want.lines().collect(), got.lines().collect());
    w.len() == g.len() && w.iter().zip(&g).all(|(w, g)| line_matches(w, g))
}

fn run(root: &Path, scratch: &Path, case: &Case) -> (i32, Vec<u8>, String) {
    let mut cmd = Command::new("/usr/bin/timeout");
    cmd.arg("30").arg(env!("CARGO_BIN_EXE_gt-server-dev")).args(&case.args).current_dir(root).env_clear();
    cmd.env("PATH", "/usr/bin:/bin").env("GT_LOG_LEVEL", "error").env("XDG_DATA_HOME", scratch.join("xdg"));
    for (k, v) in &case.env {
        // The fixture cache is shared by every case: a run must not prune it.
        let value =
            if k == "GT_CACHE_DIR" && v.starts_with("rust/") { scratch.join("cache").to_string_lossy().into_owned() } else { v.clone() };
        cmd.env(k, value);
    }
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn dev binary");
    let mut stdin = child.stdin.take().expect("stdin pipe");
    let input = case.stdin.clone().unwrap_or_default();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let out = child.wait_with_output().expect("binary finishes");
    let _ = writer.join();
    (out.status.code().unwrap_or(-1), out.stdout, String::from_utf8_lossy(&out.stderr).into_owned())
}

#[test]
fn tool_free_cases_match_the_recording() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join("rust/app-cases");
    let scratch = tempfile::tempdir().expect("scratch dir");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("cases dir")
        .filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".toml").map(String::from))
        .collect();
    names.sort();
    let (mut compared, mut skipped) = (0, Vec::new());
    let mut failures = Vec::new();
    for name in &names {
        let case = load(&dir, name);
        let (code, stdout, stderr) = run(&root, scratch.path(), &case);
        if stderr.contains(MARKER) || String::from_utf8_lossy(&stdout).contains(MARKER) {
            skipped.push(case.name.clone());
            continue;
        }
        compared += 1;
        let env_case = name.starts_with("env-");
        let error_line = |s: &str| s.lines().find(|l| l.starts_with("Error:")).unwrap_or_default().to_string();
        let ok = code == case.code
            && if env_case {
                error_line(&stderr) == error_line(&case.stderr) && stdout == case.stdout
            } else {
                stdout == case.stdout && stderr_matches(&case.stderr, &stderr)
            };
        if !ok {
            failures.push(format!(
                "{name}: code {code} want {}; stdout equal {}; stderr equal {}",
                case.code,
                stdout == case.stdout,
                stderr_matches(&case.stderr, &stderr)
            ));
        }
    }
    assert!(failures.is_empty(), "{} of {compared} tool-free cases differ:\n{}", failures.len(), failures.join("\n"));
    assert_eq!((compared, skipped.len()), (COMPARED, SKIPPED), "case classes drifted; skipped: {skipped:?}");
}
