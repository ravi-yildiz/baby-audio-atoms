//! Static build info for Baby Audio Atoms.

pub const BUILD_VERSION: &str  = "v3.9.11";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "5a3b65d3a8fc";
pub const BUILD_TIMESTAMP: u64 = 1736725622;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Baby Audio Atoms", BUILD_VERSION, BUILD_CHANNEL)
}
