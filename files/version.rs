//! Static build info for Grasshopper 3D.

pub const BUILD_VERSION: &str  = "v2.2.9";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "9dc0f9c70f32";
pub const BUILD_TIMESTAMP: u64 = 1720795149;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Grasshopper 3D", BUILD_VERSION, BUILD_CHANNEL)
}
