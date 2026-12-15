//! Static build info for Audiomodern Riffer 3.

pub const BUILD_VERSION: &str  = "v2.2.6";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "2d48f6d1aca4";
pub const BUILD_TIMESTAMP: u64 = 1707388412;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Audiomodern Riffer 3", BUILD_VERSION, BUILD_CHANNEL)
}
