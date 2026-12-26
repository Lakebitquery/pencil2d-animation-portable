//! Static build info for Pencil2D Animation Portable.

pub const BUILD_VERSION: &str  = "v2.3.21";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "2db76f5659ce";
pub const BUILD_TIMESTAMP: u64 = 1779728173;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Pencil2D Animation Portable", BUILD_VERSION, BUILD_CHANNEL)
}
