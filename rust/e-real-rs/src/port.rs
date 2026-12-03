//! The Rust port of `rust/oracles/e-real/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

fn go_type_name(tag: &str) -> &'static str {
    match tag {
        "nil" => "<nil>",
        "bool" => "bool",
        "int" => "int",
        "int8" => "int8",
        "int16" => "int16",
        "int32" | "rune" => "int32",
        "int64" => "int64",
        "uint" => "uint",
        "uint8" | "byte" => "uint8",
        "uint16" => "uint16",
        "uint32" => "uint32",
        "uint64" => "uint64",
        "uintptr" => "uintptr",
        "float32" => "float32",
        "float64" => "float64",
        "complex64" => "complex64",
        "complex128" => "complex128",
        "string" => "string",
        "[]byte" => "[]uint8",
        "[]string" => "[]string",
        "map" => "map[string]interface {}",
        "struct" => "struct {}",
        "pointer" => "*ereal.namedPointer",
        "func" => "ereal.namedFunc",
        "chan" => "ereal.namedChan",
        "error" => "*errors.errorString",
        "named-error" => "ereal.namedError",
        "named" => "ereal.namedValue",
        _ => "ereal.namedValue",
    }
}

/// Port of `TypeErrFlat` (`rust/oracles/e-real/e.go:90`).
pub fn type_err_flat(expected_type: String, actual_type: String) -> Result<String, String> {
    Ok(format!(
        "expected type {}, got {}",
        go_type_name(&expected_type),
        go_type_name(&actual_type)
    ))
}

/// Port of `TypeErrUnknown` (`rust/oracles/e-real/e.go:96`).
pub fn type_err_unknown(expected_type: String, actual_type: String) -> Result<String, String> {
    type_err_flat(expected_type, actual_type)
}

/// Port of `HandlerErrorFlat` (`rust/oracles/e-real/e.go:101`).
pub fn handler_error_flat(message: String, stack: String) -> Result<String, String> {
    Ok(format!("{message} in:\n{stack}"))
}

/// Port of `NewFlat` (`rust/oracles/e-real/e.go:108`).
pub fn new_flat(message: String, stack: String) -> Result<String, String> {
    handler_error_flat(message, stack)
}

/// Port of `HandlerErrorNilFlat` (`rust/oracles/e-real/e.go:116`).
pub fn handler_error_nil_flat(stack: String) -> Result<String, String> {
    let _ = &stack;
    Err("runtime error: invalid memory address or nil pointer dereference".to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        handler_error_flat, handler_error_nil_flat, new_flat, type_err_flat, type_err_unknown,
    };

    #[test]
    fn type_err_reaches_builtin_alias_and_named_types() {
        assert_eq!(
            type_err_flat("rune".into(), "byte".into()),
            Ok("expected type int32, got uint8".to_string())
        );
        assert_eq!(
            type_err_flat("pointer".into(), "func".into()),
            Ok("expected type *ereal.namedPointer, got ereal.namedFunc".to_string())
        );
    }

    #[test]
    fn type_err_unknown_uses_named_fallback() {
        assert_eq!(
            type_err_unknown("unknown".into(), "other".into()),
            Ok("expected type ereal.namedValue, got ereal.namedValue".to_string())
        );
    }

    #[test]
    fn handler_error_and_new_preserve_text_exactly() {
        assert_eq!(
            handler_error_flat("boom".into(), "stack line 1\nstack line 2".into()),
            Ok("boom in:\nstack line 1\nstack line 2".to_string())
        );
        assert_eq!(
            new_flat("日本語 👍🏽".into(), "captured stack\n".into()),
            Ok("日本語 👍🏽 in:\ncaptured stack\n".to_string())
        );
    }

    #[test]
    fn nil_error_is_a_failure_not_a_value() {
        assert_eq!(
            handler_error_nil_flat("deterministic stack".into()),
            Err("runtime error: invalid memory address or nil pointer dereference".to_string())
        );
    }
}
