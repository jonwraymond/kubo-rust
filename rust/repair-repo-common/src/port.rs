//! Port of `rust/oracles/common-json/common.go`: the JSON adapter over the
//! reference `repo/common` map helpers.
//!
//! The reference is Go, so JSON is re-encoded the way Go's `encoding/json` does
//! with `SetEscapeHTML(false)`: object keys sorted bytewise, floats in Go's
//! shortest form, and control characters escaped.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// Port of `Apply` (`rust/oracles/common-json/common.go:12`).
pub fn apply(
    operation: String,
    document: String,
    key: String,
    value: String,
) -> Result<String, String> {
    let mut object = parse_go_object(&document)?;
    let result = match operation.as_str() {
        "get" => map_get_kv(&object, &key)?,
        "set" => {
            let input = parse_go_value(&value)?;
            map_set_kv(&mut object, &key, input)?;
            Value::Object(object)
        }
        "merge" => {
            let right = parse_go_object(&value)?;
            map_merge_deep(&object, &right)
        }
        other => return Err(format!("unsupported operation: {other}")),
    };
    Ok(encode(&result))
}

// ---- the reference helpers ------------------------------------------------------------------

/// `MapGetKV`: walk a dotted key through nested maps.
fn map_get_kv(object: &Map<String, Value>, key: &str) -> Result<Value, String> {
    let parts: Vec<&str> = key.split('.').collect();
    let mut cursor: Option<&Value> = None;
    for (i, part) in parts.iter().enumerate() {
        let sofar = parts[..i].join(".");
        let map = match cursor {
            None => object,
            Some(Value::Object(inner)) => inner,
            // A nil interface, or any non-map, fails the assertion.
            _ => return Err(format!("{sofar} key is not a map")),
        };
        match map.get(*part) {
            Some(found) => cursor = Some(found),
            None => {
                let path = if sofar.is_empty() {
                    (*part).to_string()
                } else {
                    format!("{sofar}.{part}")
                };
                return Err(format!("{path} not found"));
            }
        }
    }
    // The loop always sets the cursor: `parts` has at least one element.
    Ok(cursor.cloned().unwrap_or(Value::Null))
}

/// `MapSetKV`: set a dotted key, creating intermediate maps.
fn map_set_kv(object: &mut Map<String, Value>, key: &str, value: Value) -> Result<(), String> {
    let parts: Vec<&str> = key.split('.').collect();
    let mut cursor = object;
    for (i, part) in parts.iter().enumerate() {
        let sofar = parts[..i].join(".");
        if i == parts.len() - 1 {
            cursor.insert((*part).to_string(), value);
            return Ok(());
        }
        // Missing and JSON-null intermediate values are created as maps. Existing
        // non-map values are preserved and reported using the full path.
        let is_null = matches!(cursor.get(*part), Some(Value::Null));
        if is_null {
            cursor.insert((*part).to_string(), Value::Object(Map::new()));
        } else if let Some(existing) = cursor.get(*part) {
            if !matches!(existing, Value::Object(_)) {
                let path = parts[..=i].join(".");
                return Err(format!("{path} key is not a map"));
            }
        } else {
            cursor.insert((*part).to_string(), Value::Object(Map::new()));
        }
        cursor = match cursor.get_mut(*part) {
            Some(Value::Object(inner)) => inner,
            _ => {
                let path = parts[..=i].join(".");
                return Err(format!("{path} key is not a map"));
            }
        };
    }
    Ok(())
}

/// `MapMergeDeep`: merge `right` into a copy of `left`, recursing into maps.
fn map_merge_deep(left: &Map<String, Value>, right: &Map<String, Value>) -> Value {
    let mut result = left.clone();
    for (key, right_val) in right {
        if let Value::Object(right_map) = right_val {
            if let Some(Value::Object(left_map)) = result.get(key) {
                result.insert(key.clone(), map_merge_deep(left_map, right_map));
                continue;
            }
        }
        result.insert(key.clone(), right_val.clone());
    }
    Value::Object(result)
}

// ---- Go-compatible JSON ---------------------------------------------------------------------

/// Parse a JSON document the way the reference does into a map.
fn parse_go_object(text: &str) -> Result<Map<String, Value>, String> {
    match parse_go(text)? {
        Value::Object(map) => Ok(map),
        Value::Null => Ok(Map::new()),
        other => Err(format!(
            "json: cannot unmarshal {} into Go value of type map[string]interface {{}}",
            go_type(&other)
        )),
    }
}

/// Parse a JSON document the way the reference does into an `any`.
fn parse_go_value(text: &str) -> Result<Value, String> {
    parse_go(text)
}

fn go_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn parse_go(text: &str) -> Result<Value, String> {
    if text.is_empty() {
        return Err("unexpected end of JSON input".into());
    }
    serde_json::from_str(text).map_err(|e| go_syntax_error(text, e))
}

/// Restate a serde_json syntax error the way Go's decoder reports it.
fn go_syntax_error(text: &str, error: serde_json::Error) -> String {
    use serde_json::error::Category;
    let (line, column) = (error.line(), error.column());
    let byte = offset_of(text, line, column);
    let ch = text[byte..].chars().next().unwrap_or('\u{fffd}');
    match error.classify() {
        Category::Eof => "unexpected end of JSON input".into(),
        _ if error.to_string().contains("trailing characters") => {
            format!("invalid character '{ch}' after top-level value")
        }
        _ => format!("invalid character '{ch}' looking for beginning of value"),
    }
}

/// serde_json reports 1-based line/column; the byte offset of that column.
fn offset_of(text: &str, line: usize, column: usize) -> usize {
    let mut at = 0;
    for _ in 1..line {
        match text[at..].find('\n') {
            Some(nl) => at += nl + 1,
            None => return text.len(),
        }
    }
    at + column.saturating_sub(1)
}

/// Encode a value the way Go's `encoding/json` does with `SetEscapeHTML(false)`.
fn encode(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value);
    out
}

fn write_value(out: &mut String, value: &Value) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(number) => out.push_str(&go_float(number.as_f64().unwrap_or(f64::NAN))),
        Value::String(text) => write_string(out, text),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(out, item);
            }
            out.push(']');
        }
        Value::Object(map) => {
            // Go sorts object keys bytewise.
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
            out.push('{');
            for (i, key) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(out, key);
                out.push(':');
                write_value(out, &map[*key]);
            }
            out.push('}');
        }
    }
}

/// Escape a string the way Go's encoder does with HTML escaping off.
fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Format a float64 the way Go's encoder does.
fn go_float(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    let abs = value.abs();
    if abs >= 1e21 || abs < 1e-6 {
        // Go uses the exponent form, with a two-digit signed exponent.
        let text = format!("{value:e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let exp: i32 = exponent.parse().unwrap_or(0);
        format!(
            "{mantissa}e{}{:02}",
            if exp < 0 { '-' } else { '+' },
            exp.abs()
        )
    } else {
        // Rust's shortest decimal form matches Go's 'f' with precision -1.
        format!("{value}")
    }
}
