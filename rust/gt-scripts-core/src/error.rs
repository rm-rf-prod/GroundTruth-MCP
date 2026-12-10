//! JS error values: a class and a message, as Node prints an uncaught one.

use std::fmt;
use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsError {
    pub class: &'static str,
    pub message: String,
}

impl JsError {
    pub fn new(class: &'static str, message: impl Into<String>) -> JsError {
        JsError {
            class,
            message: message.into(),
        }
    }

    pub fn error(message: impl Into<String>) -> JsError {
        JsError::new("Error", message)
    }

    pub fn type_error(message: impl Into<String>) -> JsError {
        JsError::new("TypeError", message)
    }

    pub fn syntax_error(message: impl Into<String>) -> JsError {
        JsError::new("SyntaxError", message)
    }

    /// The `Class: message` string the bindings turn back into a thrown error.
    pub fn tagged(&self) -> String {
        self.to_string()
    }

    /// Node's text for a failed fs call: `ENOENT: no such file or directory, open '/x'`.
    /// `detail` is what follows the comma (already quoted), empty for none.
    pub fn fs(e: &io::Error, syscall: &str, detail: &str) -> JsError {
        let (code, text) = match e.raw_os_error() {
            Some(1) => ("EPERM", "operation not permitted"),
            Some(2) => ("ENOENT", "no such file or directory"),
            Some(13) => ("EACCES", "permission denied"),
            Some(17) => ("EEXIST", "file already exists"),
            Some(20) => ("ENOTDIR", "not a directory"),
            Some(21) => ("EISDIR", "illegal operation on a directory"),
            Some(28) => ("ENOSPC", "no space left on device"),
            Some(30) => ("EROFS", "read-only file system"),
            Some(39) => ("ENOTEMPTY", "directory not empty"),
            Some(40) => ("ELOOP", "too many symbolic links encountered"),
            _ => return JsError::error(format!("{e}, {syscall} {detail}").trim_end().to_owned()),
        };
        let tail = if detail.is_empty() {
            String::new()
        } else {
            format!(" {detail}")
        };
        JsError::error(format!("{code}: {text}, {syscall}{tail}"))
    }

    /// fs error naming one path.
    pub fn fs_path(e: &io::Error, syscall: &str, path: &std::path::Path) -> JsError {
        JsError::fs(e, syscall, &format!("'{}'", path.display()))
    }
}

impl fmt::Display for JsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.class, self.message)
    }
}

impl std::error::Error for JsError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fs_errors_read_like_node() {
        let e = io::Error::from_raw_os_error(2);
        let got = JsError::fs_path(&e, "open", std::path::Path::new("/x/y"));
        assert_eq!(
            got.tagged(),
            "Error: ENOENT: no such file or directory, open '/x/y'"
        );
        let dir = io::Error::from_raw_os_error(21);
        assert_eq!(
            JsError::fs(&dir, "read", "").message,
            "EISDIR: illegal operation on a directory, read"
        );
        let other = io::Error::from_raw_os_error(9999);
        assert!(
            JsError::fs(&other, "open", "'/a'")
                .message
                .ends_with(", open '/a'")
        );
    }
}
