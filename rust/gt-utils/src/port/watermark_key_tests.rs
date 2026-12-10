use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gt-wmk-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn home_comes_from_the_passwd_entry() {
    let passwd =
        "root:x:0:0:root:/root:/bin/bash\nann:x:1000:1000:Ann:/home/ann:/bin/sh\nbad:x:1\n";
    assert_eq!(
        home_from_passwd(passwd, "ann").as_deref(),
        Some("/home/ann")
    );
    assert_eq!(home_from_passwd(passwd, "bad"), None);
    assert_eq!(home_from_passwd(passwd, "nobody"), None);
}

#[test]
fn a_fifo_or_a_big_file_is_not_read_whole() {
    let dir = scratch("read");
    let fifo = dir.join("fifo");
    let made = std::process::Command::new("mkfifo").arg(&fifo).status();
    if made.is_ok_and(|s| s.success()) {
        assert!(read_key(&fifo).is_err());
    }
    let big = dir.join("big");
    std::fs::write(&big, "a".repeat(1_000_000)).unwrap();
    assert_eq!(read_key(&big).unwrap().len(), 64);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn writing_replaces_a_hardlink_and_leaves_its_target_alone() {
    let dir = scratch("write");
    let (other, key) = (dir.join("other"), dir.join(".gt-mcp-install.key"));
    std::fs::write(&other, "keep me\n").unwrap();
    std::fs::hard_link(&other, &key).unwrap();
    write_key(&key, "0123abcd");
    let got = (
        std::fs::read_to_string(&other).unwrap(),
        std::fs::read_to_string(&key).unwrap(),
        std::fs::read_dir(&dir).unwrap().count(),
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, ("keep me\n".into(), "0123abcd\n".into(), 2));
}
