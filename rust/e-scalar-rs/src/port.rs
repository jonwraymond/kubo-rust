//! Scalar port of `rust/oracles/e-scalar/e.go`.
#![forbid(unsafe_code)]

fn go_type_name(tag: &str) -> &'static str {
    match tag {
        "nil" => "<nil>",
        "string" => "string",
        "int" => "int",
        "int64" => "int64",
        "uint64" => "uint64",
        "bool" => "bool",
        "[]byte" => "[]uint8",
        "error" => "*errors.errorString",
        _ => "escalar.namedValue",
    }
}

/// Port of `TypeErrFlat` (`rust/oracles/e-scalar/e.go:40`).
pub fn type_err_flat(expected_type: String, actual_type: String) -> Result<String, String> {
    Ok(format!(
        "expected type {}, got {}",
        go_type_name(&expected_type),
        go_type_name(&actual_type)
    ))
}

/// Port of `HandlerErrorFlat` (`rust/oracles/e-scalar/e.go:45`).
pub fn handler_error_flat(message: String, stack: String) -> Result<String, String> {
    Ok(format!("{} in:\n{}", message, stack))
}

/// Port of `TypeErrUnknown` (`rust/oracles/e-scalar/e.go:52`).
pub fn type_err_unknown(expected_type: String, actual_type: String) -> Result<String, String> {
    type_err_flat(expected_type, actual_type)
}
