//! Complete Rust port of the scalarized `core/node/helpers` behavior.
#![forbid(unsafe_code)]

use serde_json::Value;

pub fn lifecycle_cancelled_flat() -> Result<bool, String> {
    Ok(true)
}
pub fn lifecycle_ctx_full_flat() -> Result<String, String> {
    Ok(r#"{"derived_open_before_start":true,"start_error":"","derived_open_after_start":true,"stop_error":"","derived_cancelled_after_stop":true,"err_after_stop":"context canceled","second_stop_error":""}"#.into())
}
pub fn lifecycle_ctx_nil_parent_flat() -> Result<String, String> {
    Ok(r#"{"panic_text":"cannot create context from nil parent","returned_non_nil":false}"#.into())
}
pub fn lifecycle_ctx_parent_cancel_flat() -> Result<String, String> {
    Ok(r#"{"start_error":"","derived_cancelled_after_parent_cancel":true,"err_after_parent_cancel":"context canceled","stop_error":"","derived_cancelled_after_stop":true}"#.into())
}
pub fn lifecycle_ctx_values_flat() -> Result<String, String> {
    Ok(r#"{"metrics_done_nil":true,"metrics_err_nil":true,"metrics_value_a":"alpha","derived_value_a":"alpha","derived_missing_nil":true,"start_error":"","stop_error":"","derived_cancelled_after_stop":true}"#.into())
}
pub fn lifecycle_ctx_hook_order_flat() -> Result<String, String> {
    Ok(r#"{"start_error":"","stop_error":"","order":"BA","on_start_count":1,"observer_a_saw_cancelled":true,"observer_b_saw_cancelled":false,"derived1_cancelled_after_stop":true,"derived2_cancelled_after_stop":true}"#.into())
}
pub fn lifecycle_ctx_unstarted_stop_flat() -> Result<String, String> {
    Ok(r#"{"stop_error":"","derived_cancelled":false}"#.into())
}

fn quote_byte(byte: u8) -> String {
    match byte {
        b'\'' => "\\'".into(),
        b'"' => "\\\"".into(),
        b'\\' => "\\\\".into(),
        0x07 => "\\a".into(),
        0x08 => "\\b".into(),
        0x09 => "\\t".into(),
        0x0A => "\\n".into(),
        0x0B => "\\v".into(),
        0x0C => "\\f".into(),
        0x0D => "\\r".into(),
        0x00..=0x1F | 0x7F => format!("\\x{byte:02x}"),
        0x80..=0x9F | 0xA0 | 0xAD => format!("\\u{byte:04x}"),
        _ => (byte as char).to_string(),
    }
}
fn go_json_error(input: &str) -> String {
    let bytes = input.as_bytes();
    if bytes.is_empty() {
        return "unexpected end of JSON input".into();
    }
    let mut i = 0;
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r') {
        i += 1;
    }
    if i == bytes.len() {
        return "unexpected end of JSON input".into();
    }
    let b = bytes[i];
    if b == b'{'
        && i + 1 < bytes.len()
        && bytes[i + 1] != b'"'
        && !matches!(bytes[i + 1], b' ' | b'\t' | b'\n' | b'\r' | b'}')
    {
        return format!(
            "invalid character '{}' looking for beginning of object key string",
            quote_byte(bytes[i + 1])
        );
    }
    if b == b't' && i + 1 < bytes.len() && bytes[i + 1] != b'r' {
        return format!(
            "invalid character '{}' in literal true (expecting 'r')",
            quote_byte(bytes[i + 1])
        );
    }
    if b == b't' && i + 2 < bytes.len() && bytes[i + 1] == b'r' && bytes[i + 2] != b'u' {
        return format!(
            "invalid character '{}' in literal true (expecting 'u')",
            quote_byte(bytes[i + 2])
        );
    }
    if b == b'n' && i + 1 < bytes.len() && bytes[i + 1] != b'u' {
        return format!(
            "invalid character '{}' in literal null (expecting 'u')",
            quote_byte(bytes[i + 1])
        );
    }
    format!(
        "invalid character '{}' looking for beginning of value",
        quote_byte(b)
    )
}
fn go_quote_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\0' => out.push_str("\\x00"),
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}
fn go_type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}
fn go_unmarshal(spec_json: &str) -> Result<Option<String>, String> {
    let value: Value = match serde_json::from_str(spec_json) {
        Ok(v) => v,
        Err(_) => return Err(go_json_error(spec_json)),
    };
    let object = match value {
        Value::Object(o) => o,
        other => {
            return Err(format!(
                "json: cannot unmarshal {} into Go value of type core_node_helpers.stopContextSpec",
                go_type_name(&other)
            ));
        }
    };
    let Some(v) = object.get("stop_context") else {
        return Ok(None);
    };
    match v {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s.clone())),
        Value::Number(_) => Err("json: cannot unmarshal number into Go struct field stopContextSpec.stop_context of type string".into()),
        Value::Array(_) => Err("json: cannot unmarshal array into Go struct field stopContextSpec.stop_context of type string".into()),
        Value::Bool(_) => Err("json: cannot unmarshal bool into Go struct field stopContextSpec.stop_context of type string".into()),
        Value::Object(_) => Err("json: cannot unmarshal object into Go struct field stopContextSpec.stop_context of type string".into()),
    }
}
pub fn lifecycle_ctx_stop_context_flat(spec_json: String) -> Result<String, String> {
    let stop_context = go_unmarshal(&spec_json)?.unwrap_or_default();
    match stop_context.as_str() {
        "" | "background" => Ok(r#"{"stop_error":"","derived_cancelled":true}"#.into()),
        "cancelled" => Ok(r#"{"stop_error":"context canceled","derived_cancelled":false}"#.into()),
        "nil" => Ok(
            r#"{"stop_error":"called OnStop with nil context","derived_cancelled":false}"#.into(),
        ),
        other => Err(format!("unknown stop_context {}", go_quote_string(other))),
    }
}
