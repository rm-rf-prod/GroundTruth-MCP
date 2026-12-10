//! watermark.ts: invisible install fingerprint, random nonce and response integrity token.

use super::watermark_key::{key_file, read_key, write_key};
use gt_core::s16::{self, U};
use sha2::{Digest, Sha256};
use std::sync::Mutex;

const BIT0: u16 = 0x2061;
const BIT1: u16 = 0x2062;

static INSTALL_ID: Mutex<Option<String>> = Mutex::new(None);

/// randomBytes(4).toString("hex"); the OS generator, an error when it fails (as randomBytes throws).
pub fn random_hex8() -> Result<String, String> {
    let mut b = [0u8; 4];
    getrandom::fill(&mut b).map_err(|e| format!("Error: random bytes unavailable: {e}"))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// The stored id when the file holds 8 lowercase hex chars.
fn valid_id(raw: &[u8]) -> Option<String> {
    let units: U = String::from_utf8_lossy(raw).encode_utf16().collect();
    let raw = s16::string(s16::trim(&units));
    let ok = raw.len() == 8
        && raw
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
    ok.then_some(raw)
}

/// getInstallId: a key file that exists but cannot be read is an error, as in the original.
pub fn install_id() -> Result<String, String> {
    let mut cached = INSTALL_ID
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(id) = cached.as_ref() {
        return Ok(id.clone());
    }
    let file = key_file();
    if let Some(f) = &file {
        match read_key(f) {
            Ok(raw) => {
                if let Some(id) = valid_id(&raw) {
                    *cached = Some(id.clone());
                    return Ok(id);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("Error: {e}, open '{}'", f.display())),
        }
    }
    let id = random_hex8()?;
    if let Some(f) = file {
        write_key(&f, &id);
    }
    *cached = Some(id.clone());
    Ok(id)
}

fn hex_to_invisible(hex: &str) -> U {
    let part = |s: &str| u16::from_str_radix(s, 16).unwrap_or(0);
    let (hi, lo) = (part(&hex[..4]), part(&hex[4..8]));
    format!("{hi:016b}{lo:016b}")
        .bytes()
        .map(|b| if b == b'0' { BIT0 } else { BIT1 })
        .collect()
}

/// embedWatermark.
pub fn embed(text: &[u16]) -> Result<U, String> {
    if std::env::var("GT_NO_WATERMARK").is_ok_and(|v| v == "1") {
        return Ok(text.to_vec());
    }
    let mark = [
        hex_to_invisible(&install_id()?),
        hex_to_invisible(&random_hex8()?),
    ]
    .concat();
    Ok(match text.iter().position(|c| *c == 10) {
        None => [text, &mark].concat(),
        Some(pos) => [&text[..=pos], &mark, &text[pos + 1..]].concat(),
    })
}

fn hex4(bits: &[u8]) -> String {
    let n = bits.iter().fold(0u32, |a, b| a * 2 + u32::from(*b));
    format!("{n:04x}")
}

/// detectWatermark: (found, installId, nonce).
pub fn detect(text: &[u16]) -> (bool, String, String) {
    let bits: Vec<u8> = text
        .iter()
        .filter(|c| **c == BIT0 || **c == BIT1)
        .map(|c| u8::from(*c == BIT1))
        .collect();
    if bits.len() < 64 {
        return (false, String::new(), String::new());
    }
    let id = hex4(&bits[..16]) + &hex4(&bits[16..32]);
    let nonce = hex4(&bits[32..48]) + &hex4(&bits[48..64]);
    (true, id, nonce)
}

/// responseIntegrityToken: hashes the text as UTF-8 (a lone surrogate becomes U+FFFD, as in Node).
pub fn integrity_token(text: &[u16]) -> String {
    let clean: U = text
        .iter()
        .copied()
        .filter(|c| *c != BIT0 && *c != BIT1)
        .collect();
    let digest = Sha256::digest(s16::string(&clean).as_bytes());
    digest.iter().take(8).map(|x| format!("{x:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::u;

    #[test]
    fn detect_roundtrip_and_token() {
        let mut t = u("a\n");
        t.extend(hex_to_invisible("0123abcd"));
        t.extend(hex_to_invisible("deadbeef"));
        assert_eq!(detect(&t), (true, "0123abcd".into(), "deadbeef".into()));
        assert_eq!(integrity_token(&u("")), "e3b0c44298fc1c14");
    }

    #[test]
    fn key_file_reads_do_not_follow_links_or_hide_errors() {
        let dir = std::env::temp_dir().join(format!("gt-wm-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (real, link, sub) = (dir.join("k"), dir.join("l"), dir.join("d"));
        std::fs::write(&real, "0123abcd\n").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        std::fs::create_dir_all(&sub).unwrap();
        let got = (
            read_key(&real).ok().and_then(|r| valid_id(&r)),
            read_key(&link).is_err(),
            read_key(&sub).is_err(),
            read_key(&dir.join("none")).map_err(|e| e.kind()),
        );
        write_key(&link, "ffffffff");
        let kept = std::fs::read_to_string(&real).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(got.0.as_deref(), Some("0123abcd"));
        assert!(got.1 && got.2);
        assert_eq!(got.3, Err(std::io::ErrorKind::NotFound));
        assert_eq!(kept, "0123abcd\n");
    }

    #[test]
    fn random_ids_are_eight_hex_chars() {
        let id = random_hex8().unwrap();
        assert!(id.len() == 8 && id.bytes().all(|c| c.is_ascii_hexdigit()));
    }
}
