//! The install key file of watermark.rs: where it lives and how it is read and written.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The key holds 8 hex chars and a newline: nothing past this is read.
const MAX_KEY_BYTES: u64 = 64;

/// The home field of the passwd line of `user`.
#[cfg(not(windows))]
fn home_from_passwd(passwd: &str, user: &str) -> Option<String> {
    passwd.lines().find_map(|line| {
        let f: Vec<&str> = line.split(':').collect();
        (f.len() >= 6 && f[0] == user && !f[5].is_empty()).then(|| f[5].to_owned())
    })
}

/// os.homedir(): HOME, else the passwd entry of the USER (reading the uid needs unsafe).
#[cfg(not(windows))]
fn home_dir() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        return Some(PathBuf::from(home));
    }
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .ok()?;
    let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
    home_from_passwd(&passwd, &user).map(PathBuf::from)
}

/// os.homedir() on Windows: libuv reads USERPROFILE.
#[cfg(windows)]
fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

pub fn key_file() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".gt-mcp-install.key"))
}

/// readFileSync of the key file: not through a symlink, not blocking on a FIFO, a regular
/// file only, at most MAX_KEY_BYTES.
pub fn read_key(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = opts.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("not a regular file"));
    }
    let mut raw = Vec::new();
    file.take(MAX_KEY_BYTES).read_to_end(&mut raw)?;
    Ok(raw)
}

/// Write the id to a new file beside the key, then rename it over the key: a symlink or
/// hardlink at the key path is replaced, and nothing it points to is truncated.
pub fn write_key(path: &Path, id: &str) {
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    let open = || {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600).custom_flags(libc::O_NOFOLLOW);
        }
        opts.open(&tmp)
    };
    // A crashed process with the same pid can leave the temp name behind: clear it once and retry.
    let opened = match open() {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let _ = std::fs::remove_file(&tmp);
            open()
        }
        other => other,
    };
    let Ok(mut f) = opened else { return };
    if f.write_all(format!("{id}\n").as_bytes()).is_err() || std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

#[cfg(test)]
#[path = "watermark_key_tests.rs"]
mod tests;
