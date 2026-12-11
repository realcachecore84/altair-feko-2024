//! Static build info for Altair Feko 2024.

pub const BUILD_VERSION: &str  = "v3.2.3";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "0a527b0b6fe5";
pub const BUILD_TIMESTAMP: u64 = 1715222477;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Altair Feko 2024", BUILD_VERSION, BUILD_CHANNEL)
}
