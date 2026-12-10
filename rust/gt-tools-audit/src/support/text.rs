//! UTF-16 text assembly: the original slices strings by code unit, which can cut a surrogate pair, so report text
//! is built in code units and handed back with `s16::out`.

use gt_core::js::number_to_string;
use gt_core::s16::U;

/// A piece of a text under assembly.
pub trait Units {
    fn put(&self, out: &mut U);
}

impl Units for &str {
    fn put(&self, out: &mut U) {
        out.extend(self.encode_utf16());
    }
}

impl Units for String {
    fn put(&self, out: &mut U) {
        out.extend(self.encode_utf16());
    }
}

impl Units for Vec<u16> {
    fn put(&self, out: &mut U) {
        out.extend_from_slice(self);
    }
}

impl Units for &[u16] {
    fn put(&self, out: &mut U) {
        out.extend_from_slice(self);
    }
}

impl Units for usize {
    fn put(&self, out: &mut U) {
        out.extend(number_to_string(*self as f64).encode_utf16());
    }
}

/// `${a}${b}...` over strings, code-unit vectors and numbers.
#[macro_export]
macro_rules! cat {
    ($($piece:expr),* $(,)?) => {{
        let mut out: ::std::vec::Vec<u16> = ::std::vec::Vec::new();
        $( $crate::support::text::Units::put(&$piece, &mut out); )*
        out
    }};
}

/// `parts.join(sep)`.
pub fn join(parts: &[U], sep: &str) -> U {
    let views: Vec<&[u16]> = parts.iter().map(Vec::as_slice).collect();
    gt_core::s16::join(&views, sep)
}
