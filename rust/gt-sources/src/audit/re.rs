//! `re!(r##"source"##)` and `re!(r##"source"##, "flags")`: one JS regex literal of the original,
//! compiled once on the linear matcher (ADR-012). The source is the literal's text between the
//! slashes, copied as it is; a test compares the sequence of call sites with the original's.

macro_rules! re {
    ($src:expr) => {
        re!($src, "")
    };
    ($src:expr, $flags:expr) => {{
        static RE: std::sync::LazyLock<gt_core::rx::Rx> =
            std::sync::LazyLock::new(|| gt_core::rx::fixed($src, $flags));
        &*RE
    }};
}

pub(super) use re;
