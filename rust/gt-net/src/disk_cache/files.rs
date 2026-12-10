//! The file side of the disk cache: a directory only this user owns and can read, entry reads with a
//! size cap, and writes that never follow a file someone else planted.

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use tokio::io::AsyncWriteExt;

/// Entries hold one fetched page; a larger file is not one this cache wrote.
const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;

/// Creates the directory (0700) and accepts it only when this user owns it. Another user's directory
/// could feed planted entries to the model or read cached private content, so it is refused.
#[cfg(unix)]
pub(super) async fn own_dir(dir: &Path) -> bool {
    let created = tokio::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .await;
    let Ok(meta) = created.and(tokio::fs::metadata(dir).await) else {
        return false;
    };
    if !meta.is_dir() || meta.uid() != rustix::process::geteuid().as_raw() {
        return false;
    }
    meta.mode() & 0o077 == 0
        || tokio::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
            .await
            .is_ok()
}

/// Windows has no uid or mode bits to check: the directory sits in the user's own profile.
#[cfg(not(unix))]
pub(super) async fn own_dir(dir: &Path) -> bool {
    tokio::fs::create_dir_all(dir).await.is_ok()
        && tokio::fs::metadata(dir).await.is_ok_and(|m| m.is_dir())
}

/// The bytes of an entry file, `None` when it is missing, not a regular file or too large.
pub(super) async fn read_capped(path: &Path) -> Option<Vec<u8>> {
    let meta = tokio::fs::symlink_metadata(path).await.ok()?;
    if !meta.is_file() || meta.len() > MAX_ENTRY_BYTES {
        return None;
    }
    tokio::fs::read(path).await.ok()
}

/// Writes a new file readable by this user only; fails when the name already exists.
pub(super) async fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    let mut opts = tokio::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o600);
    let mut file = opts.open(path).await?;
    file.write_all(text.as_bytes()).await?;
    file.flush().await
}
