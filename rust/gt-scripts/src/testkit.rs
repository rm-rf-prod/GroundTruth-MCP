//! Helpers for tests only: temp trees, fake executables and a captured run.

use crate::env::{Env, Io};
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub use gt_scripts_core::testkit::{read, tree};

/// An executable shell script `name` in `dir`.
pub fn fake_bin(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write script");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
}

/// An Env over `root` whose program lookup sees only `bin`, dated 2030-01-02.
pub fn env(root: &Path, bin: Option<&Path>) -> Env {
    Env {
        root: root.to_path_buf(),
        new_version: None,
        old_version: None,
        path: bin.map(|b| OsString::from(b.as_os_str())),
        tmpdir: std::env::temp_dir(),
        today: "2030-01-02".to_owned(),
    }
}

/// Runs a script body with captured streams: (exit code, stdout, stderr).
pub fn capture(body: impl FnOnce(&mut Io) -> i32) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = body(&mut Io {
        out: &mut out,
        err: &mut err,
    });
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

/// What the HTTP stub answers.
pub struct Reply {
    pub status: u16,
    pub location: Option<String>,
    pub delay_ms: u64,
}

impl Reply {
    pub fn status(status: u16) -> Reply {
        Reply {
            status,
            location: None,
            delay_ms: 0,
        }
    }
}

/// A local HTTP/1.1 server on 127.0.0.2 (not one of the skipped hosts); every request is logged
/// as `METHOD /path`.
pub struct Stub {
    pub addr: std::net::SocketAddr,
    pub log: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    /// The User-Agent header of every request.
    pub agents: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl Stub {
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }

    pub fn requests(&self) -> Vec<String> {
        self.log.lock().map(|l| l.clone()).unwrap_or_default()
    }

    pub fn user_agents(&self) -> Vec<String> {
        self.agents.lock().map(|l| l.clone()).unwrap_or_default()
    }
}

pub fn stub(handler: impl Fn(&str, &str) -> Reply + Send + Sync + 'static) -> Stub {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.2:0").expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let agents = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let (handler, seen, ua_log) = (std::sync::Arc::new(handler), log.clone(), agents.clone());
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let (handler, seen, ua_log) = (handler.clone(), seen.clone(), ua_log.clone());
            std::thread::spawn(move || {
                let mut reader = BufReader::new(&conn);
                let mut first = String::new();
                if reader.read_line(&mut first).is_err() {
                    return;
                }
                let mut parts = first.split_whitespace();
                let (method, path) = (
                    parts.next().unwrap_or("").to_owned(),
                    parts.next().unwrap_or("").to_owned(),
                );
                let mut line = String::new();
                while reader.read_line(&mut line).is_ok_and(|n| n > 0) && line != "\r\n" {
                    if let Some((name, value)) = line
                        .split_once(':')
                        .filter(|(n, _)| n.eq_ignore_ascii_case("user-agent"))
                        && let Ok(mut l) = ua_log.lock()
                    {
                        l.push(format!("{}={}", name.to_ascii_lowercase(), value.trim()));
                    }
                    line.clear();
                }
                if let Ok(mut l) = seen.lock() {
                    l.push(format!("{method} {path}"));
                }
                let reply = handler(&method, &path);
                std::thread::sleep(std::time::Duration::from_millis(reply.delay_ms));
                let loc = reply
                    .location
                    .map(|l| format!("Location: {l}\r\n"))
                    .unwrap_or_default();
                let head = format!(
                    "HTTP/1.1 {} X\r\n{loc}Content-Length: 0\r\nConnection: close\r\n\r\n",
                    reply.status
                );
                let _ = (&conn).write_all(head.as_bytes());
            });
        }
    });
    Stub { addr, log, agents }
}
