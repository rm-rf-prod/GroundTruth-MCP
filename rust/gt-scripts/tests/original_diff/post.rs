//! postinstall.mjs: the install ID in the key file of HOME, and the license notice.
//! The port's key handling is the hardened one of utils-rs (see BREAKS.md), so the ID is compared
//! as a shape and the notice around it byte for byte.

use crate::harness::Pair;

fn id_of(stdout: &str) -> String {
    let line = stdout
        .lines()
        .find(|l| l.contains("Install ID : "))
        .expect("an Install ID line");
    line.split(" : ").nth(1).expect("the id").to_owned()
}

fn key_file(pair: &Pair) -> (String, String) {
    let read = |t: &crate::harness::Tree| {
        std::fs::read_to_string(t.root.join("home/.gt-mcp-install.key")).expect("key file")
    };
    (read(&pair.orig), read(&pair.port))
}

fn masked(stdout: &str, id: &str) -> String {
    stdout.replace(id, "<id>")
}

#[test]
fn a_fresh_home_gets_a_key_and_the_notice() {
    let pair = Pair::new(&[]);
    let (a, b) = (
        pair.orig.exec("postinstall", &[], &[]),
        pair.port.exec("postinstall", &[], &[]),
    );
    assert_eq!((a.code, b.code), (0, 0), "{}{}", a.stderr, b.stderr);
    let (ia, ib) = (id_of(&a.stdout), id_of(&b.stdout));
    assert_eq!(masked(&a.stdout, &ia), masked(&b.stdout, &ib));
    assert!(
        ia.len() == 8 && ia.chars().all(|c| c.is_ascii_hexdigit()),
        "{ia}"
    );
    assert!(
        ib.len() == 8 && ib.chars().all(|c| c.is_ascii_hexdigit()),
        "{ib}"
    );
    let (ka, kb) = key_file(&pair);
    assert_eq!(ka.trim(), ia);
    assert!(kb.contains(&ib), "{kb:?}");
    let again = pair.port.exec("postinstall", &[], &[]);
    assert_eq!(id_of(&again.stdout), ib, "the key is stable");
}

#[test]
fn a_valid_key_is_reused() {
    let pair = Pair::new(&[("home/.gt-mcp-install.key", "deadbeef\n")]);
    let (a, b) = (
        pair.orig.exec("postinstall", &[], &[]),
        pair.port.exec("postinstall", &[], &[]),
    );
    assert_eq!(id_of(&a.stdout), "deadbeef");
    assert_eq!(a.stdout, b.stdout, "{}", b.stderr);
}
