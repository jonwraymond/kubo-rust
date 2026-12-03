use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    fn kind(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "bool",
            Self::Number(_) => "number",
            Self::String(_) => "string",
            Self::Array(_) => "array",
            Self::Object(_) => "object",
        }
    }
}

#[derive(Debug)]
enum JsonFailure {
    Syntax(String),
    RootType(&'static str, String),
    Type(&'static str, String, &'static str, String),
}

impl JsonFailure {
    fn text(&self) -> String {
        match self {
            Self::Syntax(e) => e.clone(),
            Self::RootType(t, v) => format!("json: cannot unmarshal {v} into Go value of type {t}"),
            Self::Type(s, f, t, v) => format!(
                "json: cannot unmarshal {v} into Go struct field {}.{f} of type {t}",
                s.rsplit('.').next().unwrap_or(s)
            ),
        }
    }
}

fn eof_error() -> JsonFailure {
    JsonFailure::Syntax("unexpected end of JSON input".to_string())
}

fn done(object: bool, fields: Vec<(String, JsonValue)>, items: Vec<JsonValue>) -> JsonValue {
    if object {
        JsonValue::Object(fields)
    } else {
        JsonValue::Array(items)
    }
}

struct JsonParser<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(data: &'a str) -> Self {
        Self {
            data: data.as_bytes(),
            pos: 0,
        }
    }

    fn fail<T>(&self, suffix: &str, byte: u8) -> Result<T, JsonFailure> {
        Err(JsonFailure::Syntax(format!(
            "invalid character '{}' {suffix}",
            quote_byte(byte)
        )))
    }

    fn more(&self) -> Result<(), JsonFailure> {
        if self.pos >= self.data.len() {
            return Err(eof_error());
        }
        Ok(())
    }

    fn parse_root(&mut self) -> Result<JsonValue, JsonFailure> {
        let value = self.parse_value()?;
        self.skip_ws();
        if self.pos < self.data.len() {
            return self.fail("after top-level value", self.data[self.pos]);
        }
        Ok(value)
    }

    fn skip_ws(&mut self) {
        while self.pos < self.data.len()
            && matches!(self.data[self.pos], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self) -> Result<JsonValue, JsonFailure> {
        self.skip_ws();
        self.more()?;
        let byte = self.data[self.pos];
        self.pos += 1;
        match byte {
            b'{' => self.parse_container(true),
            b'[' => self.parse_container(false),
            b'"' => Ok(JsonValue::String(self.parse_string()?)),
            b't' => self.parse_literal("true", JsonValue::Bool(true)),
            b'f' => self.parse_literal("false", JsonValue::Bool(false)),
            b'n' => self.parse_literal("null", JsonValue::Null),
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => self.fail("looking for beginning of value", other),
        }
    }

    fn parse_literal(&mut self, literal: &'static str, out: JsonValue) -> R<JsonValue> {
        let bytes = literal.as_bytes();
        let mut at = 1;
        while at < bytes.len() && self.pos < self.data.len() && self.data[self.pos] == bytes[at] {
            self.pos += 1;
            at += 1;
        }
        if at == bytes.len() {
            return Ok(out);
        }
        if self.pos < self.data.len() {
            return Err(JsonFailure::Syntax(format!(
                "invalid character '{}' in literal {literal} (expecting '{}')",
                quote_byte(self.data[self.pos]),
                quote_byte(bytes[at])
            )));
        }
        Err(eof_error())
    }

    fn parse_container(&mut self, object: bool) -> Result<JsonValue, JsonFailure> {
        let close = if object { b'}' } else { b']' };
        let mut fields = Vec::new();
        let mut items = Vec::new();
        self.skip_ws();
        if self.pos < self.data.len() && self.data[self.pos] == close {
            self.pos += 1;
            return Ok(done(object, fields, items));
        }
        loop {
            if object {
                self.skip_ws();
                self.more()?;
                if self.data[self.pos] != b'"' {
                    return self.fail(
                        "looking for beginning of object key string",
                        self.data[self.pos],
                    );
                }
                self.pos += 1;
                let key = self.parse_string()?;
                self.skip_ws();
                self.more()?;
                if self.data[self.pos] != b':' {
                    return self.fail("after object key", self.data[self.pos]);
                }
                self.pos += 1;
                fields.push((key, self.parse_value()?));
            } else {
                items.push(self.parse_value()?);
            }
            self.skip_ws();
            self.more()?;
            let c = self.data[self.pos];
            self.pos += 1;
            if c == b',' {
                continue;
            }
            if c == close {
                return Ok(done(object, fields, items));
            }
            let msg = if object {
                "after object key:value pair"
            } else {
                "after array element"
            };
            return self.fail(msg, c);
        }
    }

    fn parse_string(&mut self) -> Result<String, JsonFailure> {
        let mut out = Vec::new();
        loop {
            if self.pos >= self.data.len() {
                return Err(eof_error());
            }
            let byte = self.data[self.pos];
            self.pos += 1;
            match byte {
                b'"' => {
                    return Ok(String::from_utf8(out).unwrap_or_else(|_| "\u{fffd}".to_string()));
                }
                b'\\' => {
                    if self.pos >= self.data.len() {
                        return Err(eof_error());
                    }
                    let esc = self.data[self.pos];
                    self.pos += 1;
                    if esc == b'u' {
                        let cp = self.parse_hex4()?;
                        let mut buf = [0u8; 4];
                        out.extend_from_slice(
                            char::from_u32(cp)
                                .unwrap_or('\u{fffd}')
                                .encode_utf8(&mut buf)
                                .as_bytes(),
                        );
                        continue;
                    }
                    out.push(match esc {
                        b'"' => b'"',
                        b'\\' => b'\\',
                        b'/' => b'/',
                        b'b' => 0x08,
                        b'f' => 0x0c,
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        other => return self.fail("in string escape code", other),
                    });
                }
                0x00..=0x1f => return self.fail("in string literal", byte),
                _ => out.push(byte),
            }
        }
    }

    fn parse_hex4(&mut self) -> Result<u32, JsonFailure> {
        let mut value = 0u32;
        for _ in 0..4 {
            if self.pos >= self.data.len() {
                return Err(eof_error());
            }
            let byte = self.data[self.pos];
            self.pos += 1;
            let digit = match byte {
                b'0'..=b'9' => byte - b'0',
                b'a'..=b'f' => byte - b'a' + 10,
                b'A'..=b'F' => byte - b'A' + 10,
                other => return self.fail("in \\u hexadecimal character escape", other),
            };
            value = value * 16 + digit as u32;
        }
        Ok(value)
    }

    fn take_digits(&mut self) -> bool {
        let mut saw = false;
        while self.pos < self.data.len() && self.data[self.pos].is_ascii_digit() {
            saw = true;
            self.pos += 1;
        }
        saw
    }

    fn parse_number(&mut self) -> Result<JsonValue, JsonFailure> {
        let start = self.pos - 1;
        let minus = self.data[start] == b'-';
        if minus && !self.take_digits() {
            return self.fail(
                "in numeric literal",
                self.data.get(self.pos).copied().unwrap_or(b' '),
            );
        }
        if !minus {
            self.take_digits();
        }
        if self.pos < self.data.len() && self.data[self.pos] == b'.' {
            self.pos += 1;
            if !self.take_digits() {
                return Err(JsonFailure::Syntax("invalid number format".to_string()));
            }
        }
        if self.pos < self.data.len() && matches!(self.data[self.pos], b'e' | b'E') {
            self.pos += 1;
            if self.pos < self.data.len() && matches!(self.data[self.pos], b'+' | b'-') {
                self.pos += 1;
            }
            if !self.take_digits() {
                return Err(JsonFailure::Syntax("invalid number format".to_string()));
            }
        }
        Ok(JsonValue::Number(
            String::from_utf8(self.data[start..self.pos].to_vec()).unwrap(),
        ))
    }
}

fn quote_byte(byte: u8) -> String {
    let ch = byte as char;
    if ch.is_control() {
        format!("\\u{byte:04x}")
    } else {
        ch.to_string()
    }
}

fn typed_err(
    st: &'static str,
    field: &'static str,
    target: &'static str,
    value: &JsonValue,
) -> JsonFailure {
    JsonFailure::Type(st, field.to_string(), target, value.kind().to_string())
}

fn object_field<'a>(object: &'a JsonValue, name: &str) -> Option<&'a JsonValue> {
    let JsonValue::Object(fields) = object else {
        return None;
    };
    fields
        .iter()
        .rev()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

fn array_field<T, F>(
    object: &JsonValue,
    st: &'static str,
    field: &'static str,
    target: &'static str,
    convert: F,
) -> Result<Vec<T>, JsonFailure>
where
    F: Fn(&JsonValue) -> Result<T, JsonFailure>,
{
    match object_field(object, field) {
        None | Some(JsonValue::Null) => Ok(Vec::new()),
        Some(JsonValue::Array(items)) => items.iter().map(&convert).collect(),
        Some(other) => Err(typed_err(st, field, target, other)),
    }
}

type R<T> = Result<T, JsonFailure>;

fn string_array(o: &JsonValue, st: &'static str, f: &'static str) -> R<Vec<String>> {
    array_field(o, st, f, "[]string", |v| match v {
        JsonValue::String(s) => Ok(s.clone()),
        _ => Err(typed_err(st, f, "string", v)),
    })
}

fn bool_array(o: &JsonValue, st: &'static str, f: &'static str) -> R<Vec<bool>> {
    array_field(o, st, f, "[]bool", |v| match v {
        JsonValue::Bool(b) => Ok(*b),
        _ => Err(typed_err(st, f, "bool", v)),
    })
}

fn bool_field(o: &JsonValue, st: &'static str, f: &'static str) -> R<bool> {
    match object_field(o, f) {
        None | Some(JsonValue::Null) => Ok(false),
        Some(JsonValue::Bool(b)) => Ok(*b),
        Some(v) => Err(typed_err(st, f, "bool", v)),
    }
}

fn string_field(o: &JsonValue, st: &'static str, f: &'static str) -> R<String> {
    match object_field(o, f) {
        None | Some(JsonValue::Null) => Ok(String::new()),
        Some(JsonValue::String(s)) => Ok(s.clone()),
        Some(v) => Err(typed_err(st, f, "string", v)),
    }
}

fn int_array(o: &JsonValue, st: &'static str, f: &'static str) -> R<Vec<i64>> {
    array_field(o, st, f, "[]int", |v| match v {
        JsonValue::Number(raw) => raw
            .parse::<i64>()
            .map_err(|_| JsonFailure::Type(st, f.to_string(), "int", format!("number {raw}"))),
        _ => Err(typed_err(st, f, "int", v)),
    })
}

fn parse_object_root(input: &str, st: &'static str) -> Result<JsonValue, JsonFailure> {
    match JsonParser::new(input).parse_root()? {
        JsonValue::Null => Ok(JsonValue::Object(Vec::new())),
        JsonValue::Object(o) => Ok(JsonValue::Object(o)),
        v => Err(JsonFailure::RootType(st, v.kind().into())),
    }
}

fn parse_base_spec(root: &JsonValue, st: &'static str) -> Result<FilterSpec, JsonFailure> {
    Ok(FilterSpec {
        cids: string_array(root, st, "cids")?,
        modes: int_array(root, st, "modes")?,
        vias: string_array(root, st, "vias")?,
        pin_error: string_field(root, st, "pin_error")?,
    })
}

fn parse_filter_spec(input: &str) -> Result<FilterSpec, JsonFailure> {
    let st = "blockstoreutilflat.filterPinnedSpec";
    parse_base_spec(&parse_object_root(input, st)?, st)
}

fn parse_rm_spec(input: &str) -> Result<RmSpec, JsonFailure> {
    let st = "blockstoreutilflat.rmBlocksSpec";
    let root = parse_object_root(input, st)?;
    Ok(RmSpec {
        base: parse_base_spec(&root, st)?,
        present: bool_array(&root, st, "present")?,
        has_errors: string_array(&root, st, "has_errors")?,
        del_errors: string_array(&root, st, "del_errors")?,
        quiet: bool_field(&root, st, "quiet")?,
        force: bool_field(&root, st, "force")?,
    })
}

#[derive(Default)]
struct FilterSpec {
    cids: Vec<String>,
    modes: Vec<i64>,
    vias: Vec<String>,
    pin_error: String,
}

#[derive(Default)]
struct RmSpec {
    base: FilterSpec,
    present: Vec<bool>,
    has_errors: Vec<String>,
    del_errors: Vec<String>,
    quiet: bool,
    force: bool,
}

#[derive(Clone)]
struct Multihash {
    code: u64,
    digest: Vec<u8>,
}

#[derive(Clone)]
struct Cid {
    version: u64,
    bytes: Vec<u8>,
    mh: Multihash,
}

impl Cid {
    fn string(&self) -> String {
        if self.version == 0 {
            multibase::encode(multibase::Base::Base58Btc, multihash_bytes(&self.mh))[1..]
                .to_string()
        } else {
            multibase::encode(multibase::Base::Base32Lower, &self.bytes)
        }
    }
}

fn uvarint_decode(data: &[u8]) -> Result<(u64, usize), String> {
    let mut value = 0u64;
    for (i, &byte) in data.iter().enumerate() {
        if i == 10 {
            return Err("invalid cid: varints malformed, could not reach the end".to_string());
        }
        value |= ((byte & 0x7f) as u64) << (i * 7);
        if byte & 0x80 == 0 {
            return Ok((value, i + 1));
        }
    }
    Err("invalid cid: varints malformed, could not reach the end".to_string())
}

fn uvarint_encode(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
    out
}

fn multihash_decode(data: &[u8]) -> Result<Multihash, String> {
    if data.len() < 2 {
        return Err("multihash too short. must be >= 2 bytes".to_string());
    }
    if data.len() > 128 {
        return Err("multihash too long. must be < 129 bytes".to_string());
    }
    let (code, n1) = uvarint_decode(data)?;
    let (length, n2) = uvarint_decode(&data[n1..])?;
    if length > (data.len() - n1 - n2) as u64 {
        return Err("length greater than remaining number of bytes in buffer".to_string());
    }
    Ok(Multihash {
        code,
        digest: data[n1 + n2..n1 + n2 + length as usize].to_vec(),
    })
}

fn multihash_bytes(mh: &Multihash) -> Vec<u8> {
    [
        uvarint_encode(mh.code),
        uvarint_encode(mh.digest.len() as u64),
        mh.digest.clone(),
    ]
    .concat()
}

fn multibase_decode(value: &str) -> Result<Vec<u8>, String> {
    multibase::decode(value)
        .map(|(_, bytes)| bytes)
        .map_err(|_| match value.as_bytes().first().copied() {
            Some(b'b') => {
                let invalid = value[1..]
                    .chars()
                    .position(|ch| !matches!(ch, 'a'..='z' | '2'..='7'))
                    .unwrap_or(value.len() - 1);
                format!("illegal base32 data at input byte {invalid}")
            }
            _ => "selected encoding not supported".to_string(),
        })
}

fn cid_decode(value: &str) -> Result<Cid, String> {
    if value.len() < 2 {
        return Err("invalid cid: cid too short".to_string());
    }
    if value.len() == 46 && value.starts_with("Qm") {
        let hash = multibase::decode(format!("z{value}"))
            .map(|(_, bytes)| bytes)
            .map_err(|e| format!("invalid cid: {e}"))?;
        let mh = multihash_decode(&hash).map_err(|e| format!("invalid cid: {e}"))?;
        return Ok(Cid {
            version: 0,
            bytes: multihash_bytes(&mh),
            mh,
        });
    }
    let data = multibase_decode(value).map_err(|e| format!("invalid cid: {e}"))?;
    cid_cast(&data).map_err(|e| format!("invalid cid: {e}"))
}

fn cid_cast(data: &[u8]) -> Result<Cid, String> {
    if data.len() > 2 && data[0] == 0x12 && data[1] == 32 {
        if data.len() < 34 {
            return Err("invalid cid: not enough bytes for cid v0".to_string());
        }
        let mh = Multihash {
            code: 0x12,
            digest: data[2..34].to_vec(),
        };
        return Ok(Cid {
            version: 0,
            bytes: data[..34].to_vec(),
            mh,
        });
    }
    let (version, n1) = uvarint_decode(data)?;
    if version != 1 {
        return Err(format!(
            "invalid cid: expected 1 as the cid version number, got: {version}"
        ));
    }
    let (_codec, n2) = uvarint_decode(&data[n1..])?;
    let mh = multihash_decode(&data[n1 + n2..]).map_err(|e| format!("invalid cid: {e}"))?;
    let total = n1 + n2 + multihash_bytes(&mh).len();
    Ok(Cid {
        version: 1,
        bytes: data[..total].to_vec(),
        mh,
    })
}

fn decode_inputs(spec: &FilterSpec) -> Result<(Vec<Cid>, Vec<PinnedEntry>), String> {
    if spec.cids.len() != spec.modes.len() || spec.cids.len() != spec.vias.len() {
        return Err("cids, modes and vias must have equal length".to_string());
    }
    let mut cids = Vec::with_capacity(spec.cids.len());
    let mut results = Vec::with_capacity(spec.cids.len());
    for i in 0..spec.cids.len() {
        let cid = cid_decode(&spec.cids[i])?;
        if !spec.vias[i].is_empty() {
            // The Go shim decodes Via before invoking the production function;
            // it errors even when the pin mode would only render the string.
            cid_decode(&spec.vias[i])?;
        }
        cids.push(cid.clone());
        results.push(PinnedEntry {
            key: cid,
            mode: spec.modes[i],
            via: spec.vias[i].clone(),
        });
    }
    Ok((cids, results))
}

struct PinnedEntry {
    key: Cid,
    mode: i64,
    via: String,
}

impl PinnedEntry {
    fn pinned(&self) -> bool {
        self.mode != 4
    }
    fn status_string(&self) -> String {
        if self.pinned() {
            match self.mode {
                1 => "pinned: direct".to_string(),
                0 => "pinned: recursive".to_string(),
                2 => format!(
                    "pinned via {}",
                    if self.via.is_empty() { "b" } else { &self.via }
                ),
                3 => "pinned: internal".to_string(),
                5 => "pinned: any".to_string(),
                _ => "pinned: ".to_string(),
            }
        } else {
            "not pinned".to_string()
        }
    }
}

fn pinned_partition(results: Vec<PinnedEntry>) -> (Vec<RemovedBlock>, Vec<String>) {
    let mut out = Vec::new();
    let mut still_okay = Vec::new();
    for result in results {
        if result.pinned() {
            out.push(RemovedBlock {
                hash: result.key.string(),
                error: result.status_string(),
            });
        } else {
            still_okay.push(result.key.string());
        }
    }
    (out, still_okay)
}

fn filter_behavior(_cids: Vec<Cid>, results: Vec<PinnedEntry>, pin_error: &str) -> FilterOutput {
    if !pin_error.is_empty() {
        return FilterOutput {
            out: vec![RemovedBlock {
                hash: String::new(),
                error: format!("pin check failed: {pin_error}"),
            }],
            still_okay: Vec::new(),
        };
    }
    let (out, still_okay) = pinned_partition(results);
    FilterOutput { out, still_okay }
}

#[derive(serde::Serialize)]
struct RemovedBlock {
    hash: String,
    error: String,
}

#[derive(serde::Serialize)]
struct FilterOutput {
    out: Vec<RemovedBlock>,
    still_okay: Vec<String>,
}

#[derive(serde::Serialize)]
struct RmOutput {
    out: Vec<RemovedBlock>,
}

fn marshal<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value)
        .unwrap_or_default()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

fn remove_behavior(
    spec: &RmSpec,
    _cids: Vec<Cid>,
    results: Vec<PinnedEntry>,
    pin_error: &str,
) -> Vec<RemovedBlock> {
    let mut has_errors = HashMap::new();
    let mut del_errors = HashMap::new();
    let mut present = HashSet::new();
    for (i, cid) in spec.base.cids.iter().enumerate() {
        let key = cid_decode(cid).expect("validated").string();
        if spec.present.get(i).copied().unwrap_or(false) {
            present.insert(key.clone());
        }
        if let Some(err) = spec.has_errors.get(i).filter(|e| !e.is_empty()) {
            has_errors.insert(key.clone(), err.clone());
        }
        if let Some(err) = spec.del_errors.get(i).filter(|e| !e.is_empty()) {
            del_errors.insert(key, err.clone());
        }
    }

    if !pin_error.is_empty() {
        return vec![RemovedBlock {
            hash: String::new(),
            error: format!("pin check failed: {pin_error}"),
        }];
    }

    // FilterPinned writes pinned results immediately, then RmBlocks processes
    // the returned stillOkay slice. Preserve that two-phase channel order.
    let (mut out, removable) = pinned_partition(results);
    for key in removable {
        // Has is always called, even with Force, for backwards compatibility.
        if let Some(err) = has_errors.get(&key) {
            out.push(RemovedBlock {
                hash: key,
                error: err.clone(),
            });
            continue;
        }
        if !spec.force && !present.contains(&key) {
            out.push(RemovedBlock {
                hash: key.clone(),
                error: format!("ipld: could not find {key}"),
            });
            continue;
        }
        if let Some(err) = del_errors.get(&key) {
            out.push(RemovedBlock {
                hash: key,
                error: err.clone(),
            });
        } else if !spec.quiet {
            out.push(RemovedBlock {
                hash: key,
                error: String::new(),
            });
        }
    }
    out
}

/// Port of `FilterPinnedFlat` from `rust/oracles/blockstoreutil-flat/blockstoreutil.go`.
pub fn filter_pinned_flat(spec_json: String) -> Result<String, String> {
    let spec = parse_filter_spec(&spec_json).map_err(|e| e.text())?;
    let (cids, results) = decode_inputs(&spec)?;
    let output = filter_behavior(cids, results, &spec.pin_error);
    Ok(marshal(&output))
}

/// Port of `RmBlocksFlat` from `rust/oracles/blockstoreutil-flat/blockstoreutil.go`.
pub fn rm_blocks_flat(spec_json: String) -> Result<String, String> {
    let spec = parse_rm_spec(&spec_json).map_err(|e| e.text())?;
    let (cids, results) = decode_inputs(&spec.base)?;
    let out = remove_behavior(&spec, cids, results, &spec.base.pin_error);
    Ok(marshal(&RmOutput { out }))
}
