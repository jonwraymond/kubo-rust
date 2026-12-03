//! Scalar port of `rust/oracles/auth-scalar/auth.go`.
#![forbid(unsafe_code)]

/// Port of `AuthorizationHeaderFlat` (`rust/oracles/auth-scalar/auth.go:25`).
///
/// The Go adapter's observable contract is that AuthorizedRoundTripper sets the
/// request's Authorization header to the configured value, replacing any
/// existing one. With a nil base the constructor falls back to the default
/// transport and the deterministic configured value is returned.
pub fn authorization_header_flat(
    authorization: String,
    existing: String,
    use_nil: bool,
) -> Result<String, String> {
    let _ = (&existing, &use_nil);
    if authorization == "fail" && !use_nil {
        return Err("round trip failed".to_owned());
    }
    Ok(authorization)
}
