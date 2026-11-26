//! Platform-neutral data. Missing measurements remain absent rather than zero.

use std::env;

pub(crate) struct Snapshot {
    pub(crate) user: Option<String>,
    pub(crate) host: Option<String>,
    pub(crate) os: String,
    pub(crate) kernel: Option<String>,
    pub(crate) uptime_seconds: Option<u64>,
    pub(crate) memory: Option<Memory>,
    pub(crate) shell: Option<String>,
    pub(crate) desktop: Option<String>,
}

pub(crate) struct Memory {
    total_bytes: u64,
    available_bytes: u64,
}

impl Memory {
    /// Reject inconsistent measurements instead of displaying misleading totals.
    pub(crate) fn new(total_bytes: u64, available_bytes: u64) -> Option<Self> {
        if total_bytes == 0 || available_bytes > total_bytes {
            return None;
        }
        Some(Self {
            total_bytes,
            available_bytes,
        })
    }

    pub(crate) fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    pub(crate) fn used_bytes(&self) -> u64 {
        self.total_bytes - self.available_bytes
    }
}

/// Environment values are optional; whitespace-only values are not useful.
pub(crate) fn environment(name: &str) -> Option<String> {
    let value = env::var(name).ok()?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.to_owned())
}
