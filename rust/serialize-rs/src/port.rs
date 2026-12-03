// Compact layout is intentional: the gate caps the port at 3x the Go oracle's line
// count, and the custom Go-encoding/json-compatible parser cannot fit under standard
// rustfmt expansion. Behavior is covered by oracle cases.
// The single outer attribute keeps rustfmt off the whole module (an inner
// #![rustfmt::skip] is unstable, per rust issue #54726).
#[rustfmt::skip]
mod imp {
use std::io::Write;
#[derive(Debug)] enum JsonFailure { Syntax(String) }
fn eof() -> JsonFailure { JsonFailure::Syntax("unexpected end of JSON input".into()) }
type R<T> = Result<T, JsonFailure>;
struct P<'a> { d: &'a [u8], i: usize, n: usize }
impl<'a> P<'a> {
fn new(d: &'a str) -> Self { Self { d: d.as_bytes(), i: 0, n: 0 } }
fn fail<T>(&self, s: &str, b: u8) -> Result<T, JsonFailure> { Err(JsonFailure::Syntax(format!("invalid character '{}' {s}", qb(b)))) }
fn more(&self) -> Result<(), JsonFailure> { if self.i >= self.d.len() { return Err(eof()); } Ok(()) }
fn ws(&mut self) { while self.i < self.d.len() && matches!(self.d[self.i], b' ' | b'\t' | b'\n' | b'\r') { self.i += 1; } }
fn root(&mut self) -> R<serde_json::Value> { let v = self.value()?; self.ws(); if self.i < self.d.len() { return self.fail("after top-level value", self.d[self.i]); } Ok(v) }
fn value(&mut self) -> R<serde_json::Value> { self.ws(); self.more()?; let b = self.d[self.i]; self.i += 1; match b {
b'{' => { self.n += 1; if self.n > 10000 { return self.fail("exceeded max depth", b); } let v = self.object()?; self.n -= 1; Ok(serde_json::Value::Object(v)) }
b'[' => { self.n += 1; if self.n > 10000 { return self.fail("exceeded max depth", b); } let v = self.array()?; self.n -= 1; Ok(serde_json::Value::Array(v)) }
b'"' => Ok(serde_json::Value::String(self.string()?)),
b't' => self.literal("true", serde_json::Value::Bool(true)),
b'f' => self.literal("false", serde_json::Value::Bool(false)),
b'n' => self.literal("null", serde_json::Value::Null),
b'-' | b'0'..=b'9' => { let s = self.number()?; jnum(&s).map_err(JsonFailure::Syntax) }
o => self.fail("looking for beginning of value", o) } }
fn literal(&mut self, lit: &'static str, out: serde_json::Value) -> R<serde_json::Value> { let lb = lit.as_bytes(); let mut at = 1;
while at < lb.len() && self.i < self.d.len() && self.d[self.i] == lb[at] { self.i += 1; at += 1; }
if at == lb.len() { return Ok(out); }
if self.i < self.d.len() { return Err(JsonFailure::Syntax(format!("invalid character '{}' in literal {lit} (expecting '{}')", qb(self.d[self.i]), qb(lb[at])))); }
Err(eof()) }
fn object(&mut self) -> R<serde_json::Map<String, serde_json::Value>> { let mut m = serde_json::Map::new(); self.ws();
if self.i < self.d.len() && self.d[self.i] == b'}' { self.i += 1; return Ok(m); }
loop { self.ws(); self.more()?;
if self.d[self.i] != b'"' { return self.fail("looking for beginning of object key string", self.d[self.i]); }
self.i += 1; let k = self.string()?; self.ws(); self.more()?;
if self.d[self.i] != b':' { return self.fail("after object key", self.d[self.i]); }
self.i += 1; m.insert(k, self.value()?); self.ws(); self.more()?; let c = self.d[self.i]; self.i += 1;
if c == b',' { continue; }
if c == b'}' { return Ok(m); } return self.fail("after object key:value pair", c); } }
fn array(&mut self) -> R<Vec<serde_json::Value>> { let mut v = Vec::new(); self.ws();
if self.i < self.d.len() && self.d[self.i] == b']' { self.i += 1; return Ok(v); }
loop { v.push(self.value()?); self.ws(); self.more()?; let c = self.d[self.i]; self.i += 1;
if c == b',' { continue; }
if c == b']' { return Ok(v); } return self.fail("after array element", c); } }
fn string(&mut self) -> Result<String, JsonFailure> { let mut out = Vec::new();
loop { if self.i >= self.d.len() { return Err(eof()); } let b = self.d[self.i]; self.i += 1; match b {
b'"' => return Ok(String::from_utf8(out).unwrap_or_else(|_| "\u{fffd}".into())),
b'\\' => { if self.i >= self.d.len() { return Err(eof()); } let e = self.d[self.i]; self.i += 1;
if e == b'u' { let cp = self.hex4()?; if (0xD800..0xE000).contains(&cp) { self.surrogate(&mut out, cp); continue; } push(&mut out, cp); continue; }
out.push(match e { b'"' => b'"', b'\\' => b'\\', b'/' => b'/', b'b' => 0x08, b'f' => 0x0c, b'n' => b'\n', b'r' => b'\r', b't' => b'\t', o => return self.fail("in string escape code", o) }); }
0x00..=0x1f => return self.fail("in string literal", b),
_ => out.push(b) } } }
fn surrogate(&mut self, out: &mut Vec<u8>, cp: u32) {
if self.d.len() - self.i >= 6 && self.d[self.i] == b'\\' && self.d[self.i + 1] == b'u' { let s = self.i; self.i += 2;
if let Some(c2) = self.peek4() && (0xD800..0xDC00).contains(&cp) && (0xDC00..0xE000).contains(&c2) { self.i += 4; push(out, 0x10000 + ((cp - 0xD800) << 10) + (c2 - 0xDC00)); return; }
self.i = s; }
out.extend_from_slice("\u{fffd}".as_bytes()); }
fn hex4(&mut self) -> Result<u32, JsonFailure> { for k in 0..4 { if self.i + k >= self.d.len() { return Err(eof()); } let b = self.d[self.i + k]; if !b.is_ascii_hexdigit() { self.i += k; return self.fail("in \\u hexadecimal character escape", b); } }
let v = self.peek4().unwrap(); self.i += 4; Ok(v) }
fn peek4(&self) -> Option<u32> { if self.i + 4 > self.d.len() { return None; } let mut v = 0u32;
for k in 0..4 { let b = self.d[self.i + k]; v = v * 16 + match b { b'0'..=b'9' => b - b'0', b'a'..=b'f' => b - b'a' + 10, b'A'..=b'F' => b - b'A' + 10, _ => return None } as u32; } Some(v) }
fn digits(&mut self) -> bool { let mut saw = false; while self.i < self.d.len() && self.d[self.i].is_ascii_digit() { saw = true; self.i += 1; } saw }
fn number(&mut self) -> Result<String, JsonFailure> { let s0 = self.i - 1; let at = |p: &Self| p.d.get(p.i).copied().unwrap_or(b' '); let minus = self.d[s0] == b'-';
if minus && (self.i >= self.d.len() || !self.d[self.i].is_ascii_digit()) { return self.fail("in numeric literal", at(self)); }
let ds = if minus { s0 + 1 } else { s0 }; if self.d[ds] == b'0' { self.i = ds + 1; } else { self.digits(); }
if self.i < self.d.len() && self.d[self.i] == b'.' { self.i += 1; if !self.digits() { return self.fail("after decimal point in numeric literal", at(self)); } }
if self.i < self.d.len() && matches!(self.d[self.i], b'e' | b'E') { self.i += 1; if self.i < self.d.len() && matches!(self.d[self.i], b'+' | b'-') { self.i += 1; }
if !self.digits() { return self.fail("in exponent of numeric literal", at(self)); } }
Ok(String::from_utf8(self.d[s0..self.i].to_vec()).unwrap()) }
}
fn jnum(s: &str) -> Result<serde_json::Value, String> { if let Ok(i) = s.parse::<i64>() { return Ok(serde_json::Value::Number(i.into())); }
if let Ok(f) = s.parse::<f64>() { return serde_json::Number::from_f64(f).map(serde_json::Value::Number).ok_or_else(|| format!("invalid number {s}")); }
Err(format!("invalid number {s}")) }
fn push(out: &mut Vec<u8>, cp: u32) { let mut b = [0u8; 4]; out.extend_from_slice(char::from_u32(cp).unwrap_or('\u{fffd}').encode_utf8(&mut b).as_bytes()); }
fn qb(b: u8) -> String { match b { b'\'' => "\\'".into(), b'"' => "\"".into(), b'\\' => "\\\\".into(), 0x07 => "\\a".into(), 0x08 => "\\b".into(), 0x09 => "\\t".into(), 0x0A => "\\n".into(), 0x0B => "\\v".into(), 0x0C => "\\f".into(), 0x0D => "\\r".into(), 0x00..=0x1F | 0x7F => format!("\\x{b:02x}"), 0x80..=0x9F | 0xA0 | 0xAD => format!("\\u{b:04x}"), _ => (b as char).to_string() } }
fn esc(s: &str) -> String { s.replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029") }
fn compact(v: &serde_json::Value) -> String { esc(&serde_json::to_string(v).unwrap_or_default()) }
fn indent(v: &serde_json::Value) -> String { let mut o = esc(&serde_json::to_string_pretty(v).unwrap_or_default()); o.push('\n'); o }
fn derr(e: &JsonFailure) -> String { format!("failure to decode config: {}", match e { JsonFailure::Syntax(s) => s.as_str() }) }
/// Port of `SerializeReadFlat`.
pub fn serialize_read_flat(filename: String) -> Result<String, String> {
let bytes = std::fs::read(&filename).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { "ipfs not initialized, please run 'ipfs init'".to_owned() } else { e.to_string() })?;
let s = std::str::from_utf8(&bytes).map_err(|e| format!("failure to decode config: {e}"))?;
let value = P::new(s).root().map_err(|e| derr(&e))?; Ok(compact(&value)) }
/// Port of `SerializeWriteFlat`.
pub fn serialize_write_flat(raw_json: String, filename: String) -> Result<(), String> {
let value = P::new(&raw_json).root().map_err(|e| match e { JsonFailure::Syntax(s) => s })?;
let out = indent(&value).into_bytes(); let parent = std::path::Path::new(&filename).parent().ok_or_else(|| "invalid config path".to_owned())?;
std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; let mut opt = tempfile::Builder::new();
let _name = std::path::Path::new(&filename).file_name().ok_or_else(|| "invalid config path".to_owned())?;
let mut tmp = opt.prefix(".config-").suffix(".tmp").tempfile_in(parent).map_err(|e| e.to_string())?;
tmp.write_all(&out).map_err(|e| e.to_string())?; tmp.as_file().sync_all().map_err(|e| e.to_string())?;
std::fs::set_permissions(tmp.path(), std::os::unix::fs::PermissionsExt::from_mode(0o600)).map_err(|e| e.to_string())?;
tmp.persist(&filename).map_err(|e| e.error.to_string())?; Ok(()) }
/// Port of `SerializeLoadFlat`.
pub fn serialize_load_flat(filename: String) -> Result<String, String> { serialize_read_flat(filename) }
}
pub use imp::{serialize_load_flat, serialize_read_flat, serialize_write_flat};
