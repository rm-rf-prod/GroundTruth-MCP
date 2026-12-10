//! scripts/swap-private.mjs and revert-private.mjs: swap the private registry and search files
//! into src/ before a publish build, and restore the public ones after it.

use crate::env::{Env, Io, Res};
use crate::error::JsError;
use crate::fs_scan::abs;
use std::path::Path;

/// (private file, public file, backup of the public file)
const SWAPS: [(&str, &str, &str); 2] = [
    (
        "docs/private/registry.ts",
        "src/sources/registry.ts",
        "src/sources/registry.ts.pub",
    ),
    (
        "docs/private/search.ts",
        "src/tools/search.ts",
        "src/tools/search.ts.pub",
    ),
];

/// copyFileSync(from, to): overwrites, keeps the mode.
fn copy(from: &Path, to: &Path) -> Result<(), JsError> {
    std::fs::copy(from, to).map(|_| ()).map_err(|e| {
        JsError::fs(
            &e,
            "copyfile",
            &format!("'{}' -> '{}'", from.display(), to.display()),
        )
    })
}

pub fn swap(env: &Env, io: &mut Io) -> Res<()> {
    for (private, public, backup) in SWAPS {
        let (priv_path, pub_path, backup_path) = (
            abs(&env.root, private),
            abs(&env.root, public),
            abs(&env.root, backup),
        );
        if !priv_path.exists() {
            io.log(&format!(
                "swap: {private} not found \u{2014} skipping (public registry will be used)"
            ));
            continue;
        }
        copy(&pub_path, &backup_path)?;
        copy(&priv_path, &pub_path)?;
        io.log(&format!("swap: {public} <- {private}"));
    }
    Ok(())
}

pub fn revert(env: &Env, io: &mut Io) -> Res<()> {
    for (_, public, backup) in SWAPS {
        let (backup_path, target_path) = (abs(&env.root, backup), abs(&env.root, public));
        if !backup_path.exists() {
            continue;
        }
        copy(&backup_path, &target_path)?;
        std::fs::remove_file(&backup_path)
            .map_err(|e| JsError::fs_path(&e, "unlink", &backup_path))?;
        io.log(&format!("revert: {public} restored"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "swap_private_tests.rs"]
mod tests;
