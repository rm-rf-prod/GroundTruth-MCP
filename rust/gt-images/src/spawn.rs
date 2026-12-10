//! Running a browser: the page URL, a scratch folder, and execFileSync with a timeout.

use crate::fsscan::io_text;
use crate::jsv::R;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// pathToFileURL(path).href for an absolute path.
pub fn file_url(path: &Path) -> String {
    let mut url = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        match b {
            b' '
            | b'"'
            | b'#'
            | b'<'
            | b'>'
            | b'?'
            | b'`'
            | b'{'
            | b'}'
            | b'%'
            | b'\\'
            | 0..=0x1f
            | 0x7f.. => url.push_str(&format!("%{b:02X}")),
            _ => url.push(char::from(b)),
        }
    }
    url
}

pub fn temp_dir() -> R<PathBuf> {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let base = std::env::temp_dir();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    for _ in 0..100 {
        let n = nanos
            ^ std::process::id().rotate_left(16)
            ^ COUNT
                .fetch_add(1, Ordering::Relaxed)
                .wrapping_mul(0x9E37_79B1);
        let dir = base.join(format!("gt-img-{:06x}", n & 0xff_ffff));
        match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(io_text(&e, "mkdtemp", &base.join("gt-img-XXXXXX"))),
        }
    }
    Err(io_text(
        &ErrorKind::AlreadyExists.into(),
        "mkdtemp",
        &base.join("gt-img-XXXXXX"),
    ))
}

/// execFileSync with stdout ignored and stderr kept for the error text.
pub fn run(bin: &str, args: &[String], timeout: Duration) -> R<()> {
    let spawn_err = |e: &std::io::Error| {
        let code = match e.kind() {
            ErrorKind::NotFound => "ENOENT".to_owned(),
            ErrorKind::PermissionDenied => "EACCES".to_owned(),
            _ => e.to_string(),
        };
        format!("spawnSync {bin} {code}")
    };
    let mut child = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| spawn_err(&e))?;
    let pipe = child.stderr.take();
    let (tx, drained) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut p) = pipe {
            let _ = p.read_to_end(&mut buf);
        }
        let _ = tx.send(buf);
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                // The drain thread is left to finish on its own: a browser's helper process can hold the pipe open.
                return Err(format!("spawnSync {bin} ETIMEDOUT"));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(e) => return Err(spawn_err(&e)),
        }
    };
    // A helper process can keep stderr open after the browser exits: wait for it only until the deadline.
    let left = timeout
        .saturating_sub(started.elapsed())
        .max(Duration::from_secs(1));
    let stderr =
        String::from_utf8_lossy(&drained.recv_timeout(left).unwrap_or_default()).into_owned();
    match status {
        s if s.success() => Ok(()),
        _ => {
            let cmd = if args.is_empty() {
                bin.to_owned()
            } else {
                format!("{bin} {}", args.join(" "))
            };
            Err(if stderr.is_empty() {
                format!("Command failed: {cmd}")
            } else {
                format!("Command failed: {cmd}\n{stderr}")
            })
        }
    }
}
