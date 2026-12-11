//! Static build info for Squirrel Sql.

pub const BUILD_VERSION: &str  = "v3.6.10";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "ae424606c6f0";
pub const BUILD_TIMESTAMP: u64 = 1749411960;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Squirrel Sql", BUILD_VERSION, BUILD_CHANNEL)
}
