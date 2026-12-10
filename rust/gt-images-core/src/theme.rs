//! Design tokens shared by every image (theme.mjs). Text colors keep at least 4.5:1 on every card surface.

pub const BG0: &str = "#070b0a";
pub const BG1: &str = "#0d1513";
pub const CARD: &str = "#101816";
pub const CARD2: &str = "#16211e";
pub const LINE: &str = "#1e2b27";
pub const LINE2: &str = "#2b3b36";
pub const LINE3: &str = "#3d514a";
pub const TEXT: &str = "#f3f7f5";
pub const TEXT2: &str = "#b0bdb8";
pub const MUTED: &str = "#8a9892";
pub const TEAL: &str = "#00d9ae";
pub const TEAL_SOFT: &str = "#7ef0d6";
pub const TEAL_DEEP: &str = "#0c4a3f";
pub const BAR: &str = "#00b894";
pub const BAR_MUTED: &str = "#62716b";

/// Ordinal severity, brightest first: the order survives any color vision.
pub const SEVERITIES: [&str; 4] = ["critical", "high", "medium", "low"];
const SEV: [&str; 4] = ["#d6fff5", "#00e0b4", "#00a884", "#3d7a6c"];

/// The color of one severity step; the names come from SEVERITIES.
pub fn sev(name: &str) -> &'static str {
    SEVERITIES
        .iter()
        .position(|s| *s == name)
        .map_or(SEV[3], |i| SEV[i])
}

pub const SANS: &str = "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Ubuntu Sans', 'Helvetica Neue', Ubuntu, Arial, sans-serif";
pub const MONO: &str = "'JetBrains Mono', 'SF Mono', SFMono-Regular, Menlo, Consolas, 'Ubuntu Sans Mono', 'Ubuntu Mono', 'DejaVu Sans Mono', monospace";

pub const W: f64 = 1280.0;
pub const M: f64 = 64.0;
