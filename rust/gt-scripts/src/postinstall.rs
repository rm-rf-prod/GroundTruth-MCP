//! postinstall.mjs: create the persistent install ID (~/.gt-mcp-install.key) used for invisible
//! response watermarking, and print the license notice. The key file code is the hardened one of
//! gt-utils (no symlink followed, regular file of at most 64 bytes, written by rename).

use crate::env::{Io, Res};
use crate::error::JsError;

/// `Class: message` back into an error.
fn from_tagged(tagged: &str) -> JsError {
    match tagged.split_once(": ") {
        Some((class @ ("TypeError" | "SyntaxError" | "RangeError"), message)) => JsError::new(
            if class == "TypeError" {
                "TypeError"
            } else if class == "SyntaxError" {
                "SyntaxError"
            } else {
                "RangeError"
            },
            message,
        ),
        Some(("Error", message)) => JsError::error(message),
        _ => JsError::error(tagged),
    }
}

/// The notice the install prints, for an install ID.
pub fn notice(id: &str) -> String {
    format!(
        "\n  @groundtruth-mcp/gt-mcp installed successfully.\n\n  Install ID : {id}\n  License    : Elastic License 2.0 (ELv2)\n\n  Free for personal and internal use.\n  Commercial redistribution or use as a hosted service requires a commercial license.\n  https://github.com/rm-rf-prod/GroundTruth-MCP/blob/main/LICENSE\n"
    )
}

/// getOrCreateKey, then the notice. The key lives in the HOME of this process.
pub fn run(io: &mut Io) -> Res<()> {
    let id = gt_utils::port::get_install_id().map_err(|e| from_tagged(&e))?;
    io.log(&notice(&id));
    Ok(())
}
