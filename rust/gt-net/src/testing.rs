//! Test seam for stubs on 127.0.0.1, active only with the `test-support` feature (never enabled in
//! the shipped binary): it lets loopback addresses through the URL gate and the DNS filter.

#[cfg(feature = "test-support")]
static ALLOW_LOOPBACK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// After this call loopback addresses (127.0.0.0/8, ::1) are allowed; everything else stays blocked.
#[cfg(feature = "test-support")]
pub fn allow_loopback() {
    ALLOW_LOOPBACK.store(true, std::sync::atomic::Ordering::SeqCst);
}

pub(crate) fn loopback_allowed() -> bool {
    #[cfg(feature = "test-support")]
    {
        ALLOW_LOOPBACK.load(std::sync::atomic::Ordering::SeqCst)
    }
    #[cfg(not(feature = "test-support"))]
    {
        false
    }
}

#[cfg(feature = "test-support")]
static JINA_BASE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Points `fetch_via_jina` at a stub instead of r.jina.ai (`None` restores it).
#[cfg(feature = "test-support")]
pub fn set_jina_base(base: Option<&str>) {
    *JINA_BASE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = base.map(str::to_string);
}

#[cfg(feature = "test-support")]
pub(crate) fn jina_base_override() -> Option<String> {
    JINA_BASE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}
