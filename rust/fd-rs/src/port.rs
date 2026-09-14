//! The Rust port of `core/node/libp2p/fd/sys_unix.go`.
//!
//! Returns the current RLIMIT_NOFILE (max open file descriptors).

/// Port of `GetNumFDs` (`core/node/libp2p/fd/sys_unix.go:10`).
///
/// Reads the current soft limit on open file descriptors via `getrlimit(RLIMIT_NOFILE)`.
/// Returns 0 on error (matching the Go original).
pub fn get_num_f_ds() -> Result<i64, String> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` with a stack-allocated rlimit and RLIMIT_NOFILE is safe.
    let rc = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) };
    if rc != 0 {
        return Ok(0);
    }
    Ok(limit.rlim_cur as i64)
}
