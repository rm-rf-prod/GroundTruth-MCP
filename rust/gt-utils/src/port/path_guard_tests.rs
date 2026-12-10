use super::*;

fn denied(path: &str) -> bool {
    safeguard_path(path).is_err()
}

#[test]
fn blocks_system_and_hidden_paths() {
    assert_eq!(
        safeguard_path("/etc/passwd"),
        Err("Access to system path denied: /etc/passwd".into())
    );
    assert_eq!(
        safeguard_path("/home/user/x/../y"),
        Ok("/home/user/y".into())
    );
    assert!(denied("/home/user/.secret"));
    assert!(safeguard_path("/home/user/.git/config").is_ok());
}

#[test]
fn macos_private_system_paths_are_blocked_lexically() {
    for p in [
        "/private/etc/passwd",
        "/private/var/log/x",
        "/private/var/run",
        "/private/etc",
    ] {
        assert!(denied(p), "{p}");
    }
    assert!(!denied("/private/tmp/x"));
}

#[test]
fn hidden_allow_list_is_per_component() {
    for p in [
        "/home/u/.1password",
        "/home/u/._x",
        "/home/u/.git-credentials",
        "/home/u/.env.x",
        "/home/u/.gitconfig",
        "/home/u/.git/.secret",
        "/a/.git-x/b",
    ] {
        assert!(denied(p), "{p}");
    }
    for p in [
        "/home/u/.env",
        "/home/u/.git/config",
        "/home/u/.vscode/a.json",
        "/home/u/.github",
    ] {
        assert!(!denied(p), "{p}");
    }
}

#[test]
fn symlink_into_blocked_dir_is_denied() {
    let dir = std::env::temp_dir().join(format!("gt-guard-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let link = dir.join("evil");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink("/etc", &link).unwrap();
    let got = safeguard_path(&link.to_string_lossy());
    let below = safeguard_path(&link.join("new-file").to_string_lossy());
    let dangling = dir.join("dangling");
    std::os::unix::fs::symlink("/etc/gt-guard-missing", &dangling).unwrap();
    let dang = safeguard_path(&dangling.to_string_lossy());
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, Err("Access to system path denied: /etc".into()));
    assert_eq!(
        below,
        Err("Access to system path denied: /etc/new-file".into())
    );
    assert_eq!(
        dang,
        Err("Access to system path denied: /etc/gt-guard-missing".into())
    );
}

#[test]
fn root_home_dirs_of_macos_are_blocked() {
    for p in ["/var/root/x", "/private/var/root", "/var/root"] {
        assert!(denied(p), "{p}");
    }
}

#[test]
fn dangling_target_resolves_against_the_real_parent() {
    let base = std::env::temp_dir().join(format!("gt-guard2-{}", std::process::id()));
    let (shallow, deep) = (base.join("shallow"), base.join("deep/er"));
    std::fs::create_dir_all(&shallow).unwrap();
    std::fs::create_dir_all(&deep).unwrap();
    std::os::unix::fs::symlink(&shallow, deep.join("L")).unwrap();
    std::os::unix::fs::symlink("../../../etc/gt-guard-zz", shallow.join("dang")).unwrap();
    let got = safeguard_path(&deep.join("L/dang").to_string_lossy());
    std::fs::remove_dir_all(&base).unwrap();
    assert_eq!(
        got,
        Err("Access to system path denied: /etc/gt-guard-zz".into())
    );
}

#[test]
fn relative_paths_resolve_against_cwd() {
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(
        safeguard_path("x/../y-missing"),
        Ok(format!("{}/y-missing", cwd.display()))
    );
}

#[test]
fn request_ids_are_eight_hex_chars() {
    let (a, b) = (
        generate_request_id().unwrap(),
        generate_request_id().unwrap(),
    );
    assert!(
        a.len() == 8
            && a.bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
    assert_ne!(a, b);
}
