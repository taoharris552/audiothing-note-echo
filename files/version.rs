//! Static build info for Audiothing Note Echo.

pub const BUILD_VERSION: &str  = "v4.3.27";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "6f8593e38503";
pub const BUILD_TIMESTAMP: u64 = 1771684371;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Audiothing Note Echo", BUILD_VERSION, BUILD_CHANNEL)
}
