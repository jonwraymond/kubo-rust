//! The Rust port of `core/shutdown/state.go`.
//!
//! Tracks daemon-wide graceful shutdown state using an atomic timestamp.
//! Error messages match the Go originals byte-for-byte.

#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Global shutdown started-at timestamp. Zero means not started.
static STARTED_AT: AtomicI64 = AtomicI64::new(0);

/// Port of `MarkStarted` (`core/shutdown/state.go:19`).
///
/// Records that graceful shutdown has begun. Safe to call multiple times
/// concurrently; only the first call wins. Returns true on the first call,
/// false on subsequent calls.
pub fn mark_started() -> Result<bool, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("clock error: {}", e))?
        .as_nanos() as i64;
    Ok(STARTED_AT
        .compare_exchange(0, now, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok())
}

/// Port of `InProgress` (`core/shutdown/state.go:33`).
///
/// Reports whether shutdown has been initiated.
pub fn in_progress() -> Result<bool, String> {
    Ok(STARTED_AT.load(Ordering::SeqCst) != 0)
}
