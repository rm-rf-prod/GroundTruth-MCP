//! The error a fetch rejects with: a name and a message, as `err.name` and `err.message` read in JS.

use std::fmt;

/// What a call signal was aborted with (the `reason` of an AbortSignal).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbortReason {
    pub name: String,
    pub message: String,
}

impl Default for AbortReason {
    /// `controller.abort()` with no reason: a DOMException named AbortError.
    fn default() -> Self {
        AbortReason {
            name: "AbortError".into(),
            message: "This operation was aborted".into(),
        }
    }
}

impl AbortReason {
    pub fn new(name: &str, message: &str) -> Self {
        AbortReason {
            name: name.into(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchError {
    name: String,
    message: String,
    cause: Option<String>,
}

impl FetchError {
    pub fn aborted(reason: &AbortReason) -> Self {
        FetchError {
            name: reason.name.clone(),
            message: reason.message.clone(),
            cause: None,
        }
    }

    /// A network-level failure: undici's `TypeError: fetch failed`, the cause kept for diagnosis.
    pub fn network(cause: impl Into<String>) -> Self {
        FetchError {
            name: "TypeError".into(),
            message: "fetch failed".into(),
            cause: Some(cause.into()),
        }
    }

    /// An error with a chosen name, such as a `SyntaxError` from `JSON.parse`.
    pub fn new_named(name: &str, message: impl Into<String>) -> Self {
        FetchError {
            name: name.into(),
            message: message.into(),
            cause: None,
        }
    }

    /// A body that failed while streaming: undici's `TypeError: terminated`.
    pub fn terminated(cause: impl Into<String>) -> Self {
        FetchError {
            name: "TypeError".into(),
            message: "terminated".into(),
            cause: Some(cause.into()),
        }
    }

    pub fn type_error(message: impl Into<String>) -> Self {
        FetchError {
            name: "TypeError".into(),
            message: message.into(),
            cause: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        FetchError {
            name: "Error".into(),
            message: message.into(),
            cause: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn cause(&self) -> Option<&str> {
        self.cause.as_deref()
    }

    /// `err.name === "AbortError"`: a deadline, not a failing host.
    pub fn is_abort_error(&self) -> bool {
        self.name == "AbortError"
    }
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FetchError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_match_what_node_reports() {
        let abort = FetchError::aborted(&AbortReason::default());
        assert_eq!(
            (abort.name(), abort.message()),
            ("AbortError", "This operation was aborted")
        );
        assert!(abort.is_abort_error());
        let net = FetchError::network("getaddrinfo ENOTFOUND x");
        assert_eq!(
            (net.name(), net.message(), net.cause()),
            ("TypeError", "fetch failed", Some("getaddrinfo ENOTFOUND x"))
        );
        assert!(!net.is_abort_error());
        assert_eq!(
            FetchError::error("Too many redirects for u").to_string(),
            "Too many redirects for u"
        );
        let custom = FetchError::aborted(&AbortReason::new("Error", "client cancelled"));
        assert!(!custom.is_abort_error());
    }
}
