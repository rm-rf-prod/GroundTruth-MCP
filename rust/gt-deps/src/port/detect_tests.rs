use super::*;
use std::sync::mpsc;
use std::time::Duration;

fn dir(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("gt-deps-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn detect_in(p: &std::path::Path) -> Vec<Value> {
    detect(p.to_str().unwrap())
}

const MANIFEST: &str = r#"{"dependencies":{"react":"1"}}"#;

#[test]
fn join_normalizes_like_node() {
    let j = |a, b| join(a, b).to_string_lossy().into_owned();
    assert_eq!(j("", "x"), "x");
    assert_eq!(j("/a/b/../c/", "x"), "/a/c/x");
    assert_eq!(j("..", "x"), "../x");
    assert_eq!(j("/..", "x"), "/x");
    assert_eq!(j(".", "x"), "x");
}

#[test]
fn a_missing_root_has_no_sources() {
    assert!(detect("/no/such/dir/for/deps").is_empty());
}

#[test]
fn a_manifest_above_the_cap_is_skipped() {
    let p = dir("cap");
    let pad = " ".repeat(NOTEBOOK_MAX_BYTES as usize - MANIFEST.len());
    fs::write(p.join("package.json"), format!("{MANIFEST}{pad}")).unwrap();
    assert_eq!(detect_in(&p).len(), 1);
    fs::write(p.join("package.json"), format!("{MANIFEST}{pad} ")).unwrap();
    assert!(detect_in(&p).is_empty());
    let _ = fs::remove_dir_all(&p);
}

#[test]
fn a_symlink_to_a_regular_file_is_read_a_device_or_fifo_is_not() {
    let p = dir("link");
    fs::write(p.join("real.json"), MANIFEST).unwrap();
    std::os::unix::fs::symlink(p.join("real.json"), p.join("package.json")).unwrap();
    assert_eq!(detect_in(&p).len(), 1);
    fs::remove_file(p.join("package.json")).unwrap();
    std::os::unix::fs::symlink("/dev/zero", p.join("package.json")).unwrap();
    let status = std::process::Command::new("mkfifo")
        .arg(p.join("Gemfile"))
        .status()
        .unwrap();
    assert!(status.success());
    let (tx, rx) = mpsc::channel();
    let root = p.clone();
    std::thread::spawn(move || tx.send(detect_in(&root).len()));
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), 0);
    let _ = fs::remove_dir_all(&p);
}
