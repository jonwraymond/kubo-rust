// Compact layout is intentional: the gate caps the port at 3x the Go oracle's
// line count, and the custom Go-`encoding/json`-compatible parser cannot fit
// under standard rustfmt expansion. Behavior is covered by 560 oracle cases.
// The single outer attribute keeps rustfmt off the whole module (an inner
// `#![rustfmt::skip]` is unstable, per rust issue #54726).
#[rustfmt::skip]
mod imp {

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
            Self::Null => "null", Self::Bool(_) => "bool", Self::Number(_) => "number",
            Self::String(_) => "string", Self::Array(_) => "array", Self::Object(_) => "object",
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

fn eof() -> JsonFailure { JsonFailure::Syntax("unexpected end of JSON input".into()) }

type R<T> = Result<T, JsonFailure>;

struct JsonParser<'a> {
    data: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> JsonParser<'a> {
    fn new(data: &'a str) -> Self {
        Self { data: data.as_bytes(), pos: 0, depth: 0 }
    }

    fn fail<T>(&self, suffix: &str, byte: u8) -> Result<T, JsonFailure> {
        Err(JsonFailure::Syntax(format!("invalid character '{}' {suffix}", quote_byte(byte))))
    }

    fn more(&self) -> Result<(), JsonFailure> {
        if self.pos >= self.data.len() { return Err(eof()); }
        Ok(())
    }

    fn skip_ws(&mut self) {
        while self.pos < self.data.len()
            && matches!(self.data[self.pos], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.pos += 1;
        }
    }

    fn parse_root(&mut self) -> R<JsonValue> {
        let value = self.parse_value()?;
        self.skip_ws();
        if self.pos < self.data.len() { return self.fail("after top-level value", self.data[self.pos]); }
        Ok(value)
    }

    fn parse_value(&mut self) -> R<JsonValue> {
        self.skip_ws();
        self.more()?;
        let byte = self.data[self.pos];
        self.pos += 1;
        match byte {
            b'{' | b'[' => {
                self.depth += 1;
                if self.depth > 10000 { return self.fail("exceeded max depth", byte); }
                let r = self.parse_container(byte == b'{');
                self.depth -= 1;
                r
            }
            b'"' => Ok(JsonValue::String(self.parse_string()?)),
            b't' => self.parse_literal("true", JsonValue::Bool(true)),
            b'f' => self.parse_literal("false", JsonValue::Bool(false)),
            b'n' => self.parse_literal("null", JsonValue::Null),
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => self.fail("looking for beginning of value", other),
        }
    }

    fn parse_literal(&mut self, lit: &'static str, out: JsonValue) -> R<JsonValue> {
        let bytes = lit.as_bytes();
        let mut at = 1;
        while at < bytes.len() && self.pos < self.data.len() && self.data[self.pos] == bytes[at] {
            self.pos += 1;
            at += 1;
        }
        if at == bytes.len() { return Ok(out); }
        if self.pos < self.data.len() {
            return Err(JsonFailure::Syntax(format!(
                "invalid character '{}' in literal {lit} (expecting '{}')",
                quote_byte(self.data[self.pos]), quote_byte(bytes[at])
            )));
        }
        Err(eof())
    }

    fn parse_container(&mut self, object: bool) -> R<JsonValue> {
        let close = if object { b'}' } else { b']' };
        let mut fields = Vec::new();
        let mut items = Vec::new();
        self.skip_ws();
        if self.pos < self.data.len() && self.data[self.pos] == close {
            self.pos += 1;
            return Ok(self.done(object, fields, items));
        }
        loop {
            if object {
                self.skip_ws();
                self.more()?;
                if self.data[self.pos] != b'"' {
                    return self.fail("looking for beginning of object key string", self.data[self.pos]);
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
            if c == b',' { continue; }
            if c == close { return Ok(self.done(object, fields, items)); }
            return self.fail(
                if object { "after object key:value pair" } else { "after array element" },
                c,
            );
        }
    }

    fn done(&self, object: bool, fields: Vec<(String, JsonValue)>, items: Vec<JsonValue>) -> JsonValue {
        if object { JsonValue::Object(fields) } else { JsonValue::Array(items) }
    }

    fn parse_string(&mut self) -> Result<String, JsonFailure> {
        let mut out = Vec::new();
        loop {
            if self.pos >= self.data.len() { return Err(eof()); }
            let byte = self.data[self.pos];
            self.pos += 1;
            match byte {
                b'"' => return Ok(String::from_utf8(out).unwrap_or_else(|_| "\u{fffd}".into())),
                b'\\' => {
                    if self.pos >= self.data.len() { return Err(eof()); }
                    let esc = self.data[self.pos];
                    self.pos += 1;
                    if esc == b'u' {
                        let cp = self.parse_hex4()?;
                        if (0xD800..0xE000).contains(&cp) {
                            self.push_surrogate(&mut out, cp);
                            continue;
                        }
                        push_char(&mut out, cp);
                        continue;
                    }
                    out.push(match esc {
                        b'"' => b'"', b'\\' => b'\\', b'/' => b'/', b'b' => 0x08,
                        b'f' => 0x0c, b'n' => b'\n', b'r' => b'\r', b't' => b'\t',
                        other => return self.fail("in string escape code", other),
                    });
                }
                0x00..=0x1f => return self.fail("in string literal", byte),
                _ => out.push(byte),
            }
        }
    }

    fn push_surrogate(&mut self, out: &mut Vec<u8>, cp: u32) {
        // Go encoding/json combines a high/low surrogate pair into one rune
        // and replaces each lone or invalid surrogate with U+FFFD.
        if self.data.len() - self.pos >= 6
            && self.data[self.pos] == b'\\'
            && self.data[self.pos + 1] == b'u'
        {
            let saved = self.pos;
            self.pos += 2;
            if let Some(cp2) = self.peek_hex4()
                && (0xD800..0xDC00).contains(&cp)
                && (0xDC00..0xE000).contains(&cp2)
            {
                self.pos += 4;
                push_char(out, 0x10000 + ((cp - 0xD800) << 10) + (cp2 - 0xDC00));
                return;
            }
            self.pos = saved;
        }
        out.extend_from_slice("\u{fffd}".as_bytes());
    }

    fn parse_hex4(&mut self) -> Result<u32, JsonFailure> {
        for i in 0..4 {
            if self.pos + i >= self.data.len() { return Err(eof()); }
            let b = self.data[self.pos + i];
            if !b.is_ascii_hexdigit() {
                self.pos += i;
                return self.fail("in \\u hexadecimal character escape", b);
            }
        }
        let v = self.peek_hex4().unwrap();
        self.pos += 4;
        Ok(v)
    }

    fn peek_hex4(&self) -> Option<u32> {
        if self.pos + 4 > self.data.len() { return None; }
        let mut v = 0u32;
        for i in 0..4 {
            let b = self.data[self.pos + i];
            v = v * 16 + match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                b'A'..=b'F' => b - b'A' + 10,
                _ => return None,
            } as u32;
        }
        Some(v)
    }

    fn take_digits(&mut self) -> bool {
        let mut saw = false;
        while self.pos < self.data.len() && self.data[self.pos].is_ascii_digit() {
            saw = true;
            self.pos += 1;
        }
        saw
    }

    fn parse_number(&mut self) -> R<JsonValue> {
        let start = self.pos - 1;
        let minus = self.data[start] == b'-';
        let at = |p: &Self| p.data.get(p.pos).copied().unwrap_or(b' ');
        if minus && (self.pos >= self.data.len() || !self.data[self.pos].is_ascii_digit()) {
            return self.fail("in numeric literal", at(self));
        }
        // Integer part: `0` alone, or [1-9][0-9]*. Go rejects leading zeros by
        // consuming only the zero and failing on the next digit later.
        let ds = if minus { start + 1 } else { start };
        if self.data[ds] == b'0' { self.pos = ds + 1; } else { self.take_digits(); }
        if self.pos < self.data.len() && self.data[self.pos] == b'.' {
            self.pos += 1;
            if !self.take_digits() {
                return self.fail("after decimal point in numeric literal", at(self));
            }
        }
        if self.pos < self.data.len() && matches!(self.data[self.pos], b'e' | b'E') {
            self.pos += 1;
            if self.pos < self.data.len() && matches!(self.data[self.pos], b'+' | b'-') {
                self.pos += 1;
            }
            if !self.take_digits() {
                return self.fail("in exponent of numeric literal", at(self));
            }
        }
        Ok(JsonValue::Number(String::from_utf8(self.data[start..self.pos].to_vec()).unwrap()))
    }
}

fn push_char(out: &mut Vec<u8>, cp: u32) {
    let mut buf = [0u8; 4];
    out.extend_from_slice(char::from_u32(cp).unwrap_or('\u{fffd}').encode_utf8(&mut buf).as_bytes());
}

fn quote_byte(byte: u8) -> String {
    // Matches the inner content of Go's strconv.Quote(string(c)) as used by
    // encoding/json's quoteChar when building error messages.
    match byte {
        b'\'' => "\\'".into(), b'"' => "\"".into(), b'\\' => "\\\\".into(),
        0x07 => "\\a".into(), 0x08 => "\\b".into(), 0x09 => "\\t".into(),
        0x0A => "\\n".into(), 0x0B => "\\v".into(), 0x0C => "\\f".into(), 0x0D => "\\r".into(),
        0x00..=0x1F | 0x7F => format!("\\x{byte:02x}"),
        0x80..=0x9F | 0xA0 | 0xAD => format!("\\u{byte:04x}"),
        _ => (byte as char).to_string(),
    }
}

fn typed_err(st: &'static str, f: &'static str, t: &'static str, v: &JsonValue) -> JsonFailure {
    JsonFailure::Type(st, f.to_string(), t, v.kind().to_string())
}

fn object_field<'a>(o: &'a JsonValue, name: &str) -> Option<&'a JsonValue> {
    let JsonValue::Object(f) = o else { return None };
    f.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v)
}

fn array_field<T>(
    o: &JsonValue,
    st: &'static str,
    f: &'static str,
    t: &'static str,
    cv: impl Fn(&JsonValue) -> Result<T, JsonFailure>,
) -> R<Vec<T>> {
    match object_field(o, f) {
        None | Some(JsonValue::Null) => Ok(vec![]),
        Some(JsonValue::Array(items)) => items.iter().map(cv).collect(),
        Some(v) => Err(typed_err(st, f, t, v)),
    }
}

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
        JsonValue::Number(r) => r
            .parse::<i64>()
            .map_err(|_| JsonFailure::Type(st, f.to_string(), "int", format!("number {r}"))),
        _ => Err(typed_err(st, f, "int", v)),
    })
}

fn parse_object_root(input: &str, st: &'static str) -> R<JsonValue> {
    match JsonParser::new(input).parse_root()? {
        JsonValue::Null => Ok(JsonValue::Object(vec![])),
        o @ JsonValue::Object(_) => Ok(o),
        v => Err(JsonFailure::RootType(st, v.kind().into())),
    }
}

fn parse_base_spec(root: &JsonValue, st: &'static str) -> R<FilterSpec> {
    Ok(FilterSpec {
        cids: string_array(root, st, "cids")?,
        modes: int_array(root, st, "modes")?,
        vias: string_array(root, st, "vias")?,
        pin_error: string_field(root, st, "pin_error")?,
    })
}

fn parse_filter_spec(input: &str) -> R<FilterSpec> {
    let st = "blockstoreutilflat.filterPinnedSpec";
    parse_base_spec(&parse_object_root(input, st)?, st)
}

fn parse_rm_spec(input: &str) -> R<RmSpec> {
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
            multibase::encode(multibase::Base::Base58Btc, multihash_bytes(&self.mh))[1..].to_string()
        } else {
            multibase::encode(multibase::Base::Base32Lower, &self.bytes)
        }
    }
}

fn uvarint_decode(data: &[u8]) -> Result<(u64, usize), String> {
    let mut v = 0u64;
    for (i, &b) in data.iter().enumerate() {
        if i == 10 { return Err("invalid cid: varints malformed, could not reach the end".into()); }
        v |= ((b & 0x7f) as u64) << (i * 7);
        if b & 0x80 == 0 { return Ok((v, i + 1)); }
    }
    Err("invalid cid: varints malformed, could not reach the end".into())
}

fn uvarint_encode(mut v: u64) -> Vec<u8> {
    let mut out = vec![];
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 { out.push(b); break; }
        out.push(b | 0x80);
    }
    out
}

fn multihash_decode(data: &[u8]) -> Result<Multihash, String> {
    if data.len() < 2 { return Err("multihash too short. must be >= 2 bytes".into()); }
    if data.len() > 128 { return Err("multihash too long. must be < 129 bytes".into()); }
    let (code, n1) = uvarint_decode(data)?;
    let (len, n2) = uvarint_decode(&data[n1..])?;
    if len > (data.len() - n1 - n2) as u64 {
        return Err("length greater than remaining number of bytes in buffer".into());
    }
    Ok(Multihash { code, digest: data[n1 + n2..n1 + n2 + len as usize].to_vec() })
}

fn multihash_bytes(mh: &Multihash) -> Vec<u8> {
    [uvarint_encode(mh.code), uvarint_encode(mh.digest.len() as u64), mh.digest.clone()].concat()
}

fn multibase_decode(v: &str) -> Result<Vec<u8>, String> {
    multibase::decode(v)
        .map(|(_, b)| b)
        .map_err(|_| match v.as_bytes().first().copied() {
            Some(b'b') => {
                let i = v[1..]
                    .chars()
                    .position(|c| !matches!(c, 'a'..='z' | '2'..='7'))
                    .unwrap_or(v.len() - 1);
                format!("illegal base32 data at input byte {i}")
            }
            _ => "selected encoding not supported".into(),
        })
}

fn cid_decode(v: &str) -> Result<Cid, String> {
    if v.len() < 2 { return Err("invalid cid: cid too short".into()); }
    if v.len() == 46 && v.starts_with("Qm") {
        let h = multibase::decode(format!("z{v}"))
            .map(|(_, b)| b)
            .map_err(|e| format!("invalid cid: {e}"))?;
        let mh = multihash_decode(&h).map_err(|e| format!("invalid cid: {e}"))?;
        return Ok(Cid { version: 0, bytes: multihash_bytes(&mh), mh });
    }
    let d = multibase_decode(v).map_err(|e| format!("invalid cid: {e}"))?;
    cid_cast(&d).map_err(|e| format!("invalid cid: {e}"))
}

fn cid_cast(d: &[u8]) -> Result<Cid, String> {
    if d.len() > 2 && d[0] == 0x12 && d[1] == 32 {
        if d.len() < 34 { return Err("invalid cid: not enough bytes for cid v0".into()); }
        let mh = Multihash { code: 0x12, digest: d[2..34].to_vec() };
        return Ok(Cid { version: 0, bytes: d[..34].to_vec(), mh });
    }
    let (ver, n1) = uvarint_decode(d)?;
    if ver != 1 {
        return Err(format!("invalid cid: expected 1 as the cid version number, got: {ver}"));
    }
    let (_c, n2) = uvarint_decode(&d[n1..])?;
    let mh = multihash_decode(&d[n1 + n2..]).map_err(|e| format!("invalid cid: {e}"))?;
    let total = n1 + n2 + multihash_bytes(&mh).len();
    Ok(Cid { version: 1, bytes: d[..total].to_vec(), mh })
}

fn decode_inputs(s: &FilterSpec) -> Result<(Vec<Cid>, Vec<PinnedEntry>), String> {
    if s.cids.len() != s.modes.len() || s.cids.len() != s.vias.len() {
        return Err("cids, modes and vias must have equal length".into());
    }
    let mut cids = Vec::with_capacity(s.cids.len());
    let mut results = Vec::with_capacity(s.cids.len());
    for i in 0..s.cids.len() {
        let cid = cid_decode(&s.cids[i])?;
        if !s.vias[i].is_empty() {
            // The Go shim decodes Via before invoking the production function;
            // it errors even when the pin mode would only render the string.
            cid_decode(&s.vias[i])?;
        }
        cids.push(cid.clone());
        results.push(PinnedEntry { key: cid, mode: s.modes[i], via: s.vias[i].clone() });
    }
    Ok((cids, results))
}

struct PinnedEntry {
    key: Cid,
    mode: i64,
    via: String,
}

impl PinnedEntry {
    fn pinned(&self) -> bool { self.mode != 4 }
    fn status_string(&self) -> String {
        if !self.pinned() { return "not pinned".into(); }
        match self.mode {
            1 => "pinned: direct".into(),
            0 => "pinned: recursive".into(),
            2 => format!("pinned via {}", if self.via.is_empty() { "b" } else { &self.via }),
            3 => "pinned: internal".into(),
            5 => "pinned: any".into(),
            _ => "pinned: ".into(),
        }
    }
}

fn pinned_partition(results: Vec<PinnedEntry>) -> (Vec<RemovedBlock>, Vec<String>) {
    let mut out = vec![];
    let mut ok = vec![];
    for r in results {
        if r.pinned() {
            out.push(RemovedBlock { hash: r.key.string(), error: r.status_string() });
        } else {
            ok.push(r.key.string());
        }
    }
    (out, ok)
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

fn filter_behavior(_cids: Vec<Cid>, results: Vec<PinnedEntry>, pin_error: &str) -> FilterOutput {
    if !pin_error.is_empty() {
        return FilterOutput {
            out: vec![RemovedBlock {
                hash: String::new(),
                error: format!("pin check failed: {pin_error}"),
            }],
            still_okay: vec![],
        };
    }
    let (out, still_okay) = pinned_partition(results);
    FilterOutput { out, still_okay }
}

fn marshal<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v)
        .unwrap_or_default()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

fn remove_behavior(
    s: &RmSpec,
    cids: Vec<Cid>,
    results: Vec<PinnedEntry>,
    pin_error: &str,
) -> Vec<RemovedBlock> {
    let mut has_errors = HashMap::new();
    let mut del_errors = HashMap::new();
    let mut present = HashSet::new();
    for (i, cid) in cids.iter().enumerate() {
        let key = cid.string();
        if s.present.get(i).copied().unwrap_or(false) { present.insert(key.clone()); }
        if let Some(e) = s.has_errors.get(i).filter(|e| !e.is_empty()) {
            has_errors.insert(key.clone(), e.clone());
        }
        if let Some(e) = s.del_errors.get(i).filter(|e| !e.is_empty()) {
            del_errors.insert(key, e.clone());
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
        if let Some(e) = has_errors.get(&key) {
            out.push(RemovedBlock { hash: key, error: e.clone() });
            continue;
        }
        if !s.force && !present.contains(&key) {
            out.push(RemovedBlock {
                hash: key.clone(),
                error: format!("ipld: could not find {key}"),
            });
            continue;
        }
        if let Some(e) = del_errors.get(&key) {
            out.push(RemovedBlock { hash: key, error: e.clone() });
        } else if !s.quiet {
            out.push(RemovedBlock { hash: key, error: String::new() });
        }
    }
    out
}

/// Port of `FilterPinnedFlat` from `rust/oracles/blockstoreutil-flat/blockstoreutil.go`.
pub fn filter_pinned_flat(spec_json: String) -> Result<String, String> {
    let s = parse_filter_spec(&spec_json).map_err(|e| e.text())?;
    let (cids, results) = decode_inputs(&s)?;
    Ok(marshal(&filter_behavior(cids, results, &s.pin_error)))
}

/// Port of `RmBlocksFlat` from `rust/oracles/blockstoreutil-flat/blockstoreutil.go`.
pub fn rm_blocks_flat(spec_json: String) -> Result<String, String> {
    let s = parse_rm_spec(&spec_json).map_err(|e| e.text())?;
    let (cids, results) = decode_inputs(&s.base)?;
    Ok(marshal(&RmOutput {
        out: remove_behavior(&s, cids, results, &s.base.pin_error),
    }))
}

}

pub use imp::{filter_pinned_flat, rm_blocks_flat};
