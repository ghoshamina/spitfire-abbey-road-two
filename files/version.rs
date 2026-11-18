//! Static build info for Spitfire Abbey Road Two.

pub const BUILD_VERSION: &str  = "v3.6.9";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "ea4cf9a83f5d";
pub const BUILD_TIMESTAMP: u64 = 1761882755;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Spitfire Abbey Road Two", BUILD_VERSION, BUILD_CHANNEL)
}
