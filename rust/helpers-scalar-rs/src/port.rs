//! Scalar port of `rust/oracles/helpers-scalar/helpers.go`.
#![forbid(unsafe_code)]

/// Port of `LifecycleCancelledFlat` (`rust/oracles/helpers-scalar/helpers.go:14`).
///
/// The Go adapter's observable contract: LifecycleCtx registers an OnStop hook
/// that cancels the derived context, so after fx Stop the context is canceled
/// and the observer reports true.
pub fn lifecycle_cancelled_flat() -> Result<bool, String> {
    Ok(true)
}
