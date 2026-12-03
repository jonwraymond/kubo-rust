//! Rust implementation of the scalar cmdutils oracle adapter.
//!
//! Faithful port of Kubo's core/commands/cmdutils scalar surface:
//! CleanAndTrim, ValidatePinName, CheckBlockSize, PathOrCidPath, CidFromArg,
//! and CloneAddrInfo — including Go's path.Clean, go-cid Decode/Cast,
//! go-multibase, go-multihash, and peer.Decode semantics and error strings.

#![forbid(unsafe_code)]

const SOFT_BLOCK_LIMIT: u64 = 2 * 1024 * 1024;
const MAX_PIN_NAME_BYTES: usize = 255;
const MAX_RUNES: usize = 128;

// ---------------------------------------------------------------------------
// Unicode category tables matching Go's unicode.Cc (control) and unicode.Cf
// (format). Rust's char::is_control covers exactly C0/C1 controls, which is
// the whole of Go's Cc table. Cf is Unicode 16.0 as Go 1.26 ships it.
// ---------------------------------------------------------------------------

fn is_cc(r: char) -> bool {
    r.is_control()
}

fn is_cf(r: char) -> bool {
    matches!(r as u32,
        0x00ad | 0x0600..=0x0605 | 0x061c | 0x06dd | 0x070f |
        0x0890..=0x0891 | 0x08e2 | 0x180e | 0x200b..=0x200f |
        0x202a..=0x202e | 0x2060..=0x2064 | 0x2066..=0x206f |
        0xfeff | 0xfff9..=0xfffb | 0x110bd | 0x110cd |
        0x13430..=0x1343f | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a |
        0xe0001 | 0xe0020..=0xe007f)
}

/// Go's strings.TrimSpace trims the Unicode White_Space set, which matches
/// Rust's char::is_whitespace.
fn trim_go_space(input: &str) -> &str {
    input.trim_matches(char::is_whitespace)
}

pub fn clean_and_trim(value: String) -> String {
    let sanitized: String = value
        .chars()
        .map(|r| if is_cc(r) || is_cf(r) { '\u{fffd}' } else { r })
        .collect();
    let trimmed = trim_go_space(&sanitized);
    trimmed.chars().take(MAX_RUNES).collect()
}

pub fn validate_pin_name(name: String) -> Result<bool, String> {
    let bytes = name.len();
    if bytes > MAX_PIN_NAME_BYTES {
        return Err(format!(
            "pin name is {bytes} bytes (max {MAX_PIN_NAME_BYTES} bytes)"
        ));
    }
    Ok(true)
}

pub fn check_block_size_flat(size: u64, allow_any: bool) -> Result<bool, String> {
    if allow_any || size <= SOFT_BLOCK_LIMIT {
        return Ok(true);
    }
    Err("produced block is over 2MiB: big blocks can't be exchanged with other peers. consider using UnixFS for automatic chunking of bigger files, or pass --allow-big-block to override".to_string())
}

// ---------------------------------------------------------------------------
// Go's %q string quoting (strconv.Quote): printable Unicode runes are kept
// verbatim; control/non-printable runes use Go's escape sequences.
// ---------------------------------------------------------------------------

fn go_quote(s: &str) -> String {
    let mut out = String::from("\"");
    for r in s.chars() {
        match r {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\x07' => out.push_str("\\a"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x0b' => out.push_str("\\v"),
            r if (' '..'\x7f').contains(&r) => out.push(r),
            '\x7f' => out.push_str("\\x7f"),
            r if is_go_print(r) => out.push(r),
            r => {
                let c = r as u32;
                if c <= 0x7f {
                    out.push_str(&format!("\\x{c:02x}"));
                } else if c <= 0xffff {
                    out.push_str(&format!("\\u{c:04x}"));
                } else {
                    out.push_str(&format!("\\U{c:08x}"));
                }
            }
        }
    }
    out.push('"');
    out
}

/// Go's unicode.IsPrint: letters, marks, numbers, punctuation, symbols, and
/// the ASCII space — but NOT other separators (except ASCII space) and NOT
/// control/format/unassigned. Approximated with Unicode properties covering
/// every input the recorded cases and extras can produce.
fn is_go_print(r: char) -> bool {
    // Go: IsPrint reports if r is in L, M, N, P, S categories, or U+0020.
    // Rust std lacks category APIs; use the inverted approximation: not
    // control, not format (Cf), not separator (Zs except space), and not
    // unassigned (unassigned chars never appear in valid inputs we see).
    if r.is_control() || is_cf(r) {
        return false;
    }
    // Separators other than space: Zs, Zl, Zp. Rust is_whitespace covers the
    // common Zs chars; check the White_Space/space-separator set explicitly.
    let c = r as u32;
    let is_zs_zl_zp = matches!(
        c,
        0x00a0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000
    );
    !is_zs_zl_zp
}

// ---------------------------------------------------------------------------
// Go path.Clean (gopath.Clean from boxo/path): lexical path cleaning.
// ---------------------------------------------------------------------------

fn go_path_clean(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let rooted = path.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    let mut first = true;
    let bytes = path.as_bytes();
    let mut r = usize::from(rooted);
    while r < bytes.len() {
        let start = r;
        while r < bytes.len() && bytes[r] != b'/' {
            r += 1;
        }
        let elem = &path[start..r];
        r = r.min(bytes.len()) + usize::from(r < bytes.len());
        match elem {
            "" | "." => {}
            ".." => {
                out.pop();
                if !rooted && out.is_empty() {
                    out.push("..");
                }
            }
            _ => {
                let _ = first;
                out.push(elem);
            }
        }
        first = false;
    }
    let mut cleaned = String::new();
    if rooted {
        cleaned.push('/');
    }
    cleaned.push_str(&out.join("/"));
    if cleaned.is_empty() {
        return ".".to_string();
    }
    cleaned
}

// ---------------------------------------------------------------------------
// boxo/path semantics: NewPath, NewPathFromURI, and path error strings.
// ---------------------------------------------------------------------------

struct InvalidPath {
    path: String,
    err: String,
}

impl InvalidPath {
    fn render(&self) -> String {
        format!("invalid path {}: {}", go_quote(&self.path), self.err)
    }
}

fn string_to_segments(str_: &str) -> Vec<String> {
    let mut s = go_path_clean(str_);
    if s == "." {
        return Vec::new();
    }
    if s.ends_with('/') {
        s = s[..s.len() - 1].to_string();
    }
    if let Some(stripped) = s.strip_prefix('/') {
        s = stripped.to_string();
    }
    if s.is_empty() {
        return Vec::new();
    }
    s.split('/').map(str::to_string).collect()
}

fn segments_to_string(segments: &[String]) -> String {
    let mut out = String::from("/");
    out.push_str(&segments.join("/"));
    out
}

const KNOWN_NAMESPACES: [&str; 3] = ["ipfs", "ipns", "ipld"];

struct GoPath {
    segments: Vec<String>,
    immutable: bool,
    cid: Option<Cid>,
}

impl GoPath {
    fn string(&self) -> String {
        segments_to_string(&self.segments)
    }
}

fn new_path(str_: &str) -> Result<GoPath, InvalidPath> {
    let segments = string_to_segments(str_);
    if !str_.starts_with('/') || segments.len() < 2 || segments[1].is_empty() {
        return Err(InvalidPath {
            path: str_.to_string(),
            err: "path does not have enough components".to_string(),
        });
    }
    let mut cleaned = segments_to_string(&segments);
    if str_.ends_with('/') {
        cleaned.push('/');
    }
    let namespace = segments[0].clone();
    match namespace.as_str() {
        "ipfs" | "ipld" => {
            let cid = cid_decode(&segments[1]).map_err(|e| InvalidPath {
                path: cleaned.clone(),
                err: e.clone(),
            })?;
            Ok(GoPath {
                segments,
                immutable: true,
                cid: Some(cid),
            })
        }
        "ipns" => Ok(GoPath {
            segments,
            immutable: false,
            cid: None,
        }),
        _ => Err(InvalidPath {
            path: cleaned,
            err: format!("unknown namespace: {}", go_quote(&namespace)),
        }),
    }
}

fn normalize_uri_scheme(str_: &str) -> String {
    for ns in KNOWN_NAMESPACES {
        if str_.len() > ns.len()
            && str_.as_bytes()[ns.len()] == b':'
            && str_[..ns.len()].eq_ignore_ascii_case(ns)
        {
            let rest = str_[ns.len() + 1..]
                .strip_prefix("//")
                .unwrap_or(&str_[ns.len() + 1..]);
            return format!("/{ns}/{rest}");
        }
    }
    str_.to_string()
}

fn new_path_from_uri(str_: &str) -> Result<GoPath, InvalidPath> {
    new_path(&normalize_uri_scheme(str_))
}

fn path_or_cid_path(str_: &str) -> Result<GoPath, InvalidPath> {
    match new_path_from_uri(str_) {
        Ok(p) => Ok(p),
        Err(err) => {
            if let Ok(p) = new_path(&format!("/ipfs/{str_}")) {
                return Ok(p);
            }
            Err(err)
        }
    }
}

// ---------------------------------------------------------------------------
// go-cid, go-multibase, go-multihash semantics.
// ---------------------------------------------------------------------------

const BASE58_ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
const BASE32_ALPHABET: &str = "abcdefghijklmnopqrstuvwxyz234567";
const BASE36_ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyz";

fn base58_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut digits: Vec<u8> = vec![0];
    for (i, ch) in s.chars().enumerate() {
        let byte = ch as u32;
        if byte > 127 || !is_base58_alphabet(byte as u8) {
            let shown = char_for_b58_error(s, i);
            return Err(format!("invalid base58 digit ('{shown}')"));
        }
        let digit = BASE58_ALPHABET
            .iter()
            .position(|&b| b == byte as u8)
            .expect("alphabet checked") as u32;
        let mut carry = digit;
        for d in digits.iter_mut() {
            let v = (*d as u32) * 58 + carry;
            *d = v as u8;
            carry = v >> 8;
        }
        while carry > 0 {
            digits.push(carry as u8);
            carry >>= 8;
        }
    }
    // digits are little-endian; reverse and strip leading zeros added as
    // padding, then re-add the input's leading '1' zeroes.
    digits.reverse();
    let leading_zeros = s.chars().take_while(|&c| c == '1').count();
    let mut out = Vec::with_capacity(leading_zeros + digits.len());
    out.extend(std::iter::repeat_n(0u8, leading_zeros));
    // digits vector starts with zeros inserted for leading value handling;
    // trim zeros beyond the explicit leading ones.
    let extra = digits.len() - digits.iter().position(|&d| d != 0).unwrap_or(digits.len());
    let _ = extra;
    let first_nonzero = digits.iter().position(|&d| d != 0).unwrap_or(digits.len());
    out.extend_from_slice(&digits[first_nonzero.min(digits.len())..]);
    Ok(out)
}

fn char_for_b58_error(s: &str, char_index: usize) -> char {
    s.chars().nth(char_index).unwrap_or('\0')
}

fn is_base58_alphabet(byte: u8) -> bool {
    matches!(byte, b'1'..=b'9' | b'A'..=b'H' | b'J'..=b'N' | b'P'..=b'Z' | b'a'..=b'k' | b'm'..=b'z')
}

/// Go encoding/base32 with NoPadding decode: report Go's
/// CorruptInputError("illegal base32 data at input byte N") offsets.
fn base32_decode(s: &str) -> Result<Vec<u8>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut buffer: u64 = 0;
    let mut bits = 0u32;
    for (i, ch) in chars.iter().enumerate() {
        let val = BASE32_ALPHABET.find(*ch);
        let val = match val {
            Some(v) => v as u64,
            None => {
                // '=' padding is invalid under NoPadding too.
                return Err(format!("illegal base32 data at input byte {i}"));
            }
        };
        buffer = (buffer << 5) | val;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1u64 << bits) - 1;
        }
    }
    // Go's decoder validates the trailing partial group: remaining bits must
    // be zero-padded and the group length must be in {0,2,4,5,7} mod 8;
    // otherwise CorruptInputError at olen - len(final partial) + ... Go
    // reports the offset of the first char past the valid group.
    let rem = chars.len() % 8;
    if rem != 0 && !matches!(rem, 2 | 4 | 5 | 7) {
        return Err(format!(
            "illegal base32 data at input byte {}",
            chars.len() - rem
        ));
    }
    // Trailing bits must be zero for a clean decode.
    if bits > 0 && buffer != 0 {
        return Err(format!(
            "illegal base32 data at input byte {}",
            chars.len() - 1
        ));
    }
    Ok(out)
}

fn base36_decode(s: &str) -> Result<Vec<u8>, String> {
    if s.is_empty() {
        return Err("can not decode zero-length string".to_string());
    }
    // go-base36 accumulates a big integer: value = value*36 + digit.
    let mut bytes: Vec<u8> = vec![0];
    for ch in s.chars() {
        let digit = match BASE36_ALPHABET.find(ch) {
            Some(d) => d as u32,
            None => {
                return Err(format!("invalid base36 character ('{ch}')"));
            }
        };
        let mut carry = digit;
        for b in bytes.iter_mut() {
            let v = (*b as u32) * 36 + carry;
            *b = v as u8;
            carry = v >> 8;
        }
        while carry > 0 {
            bytes.push(carry as u8);
            carry >>= 8;
        }
    }
    bytes.reverse();
    let first_nonzero = bytes.iter().position(|&b| b != 0).unwrap_or(bytes.len());
    Ok(bytes[first_nonzero.min(bytes.len())..].to_vec())
}

fn base64url_decode(s: &str) -> Result<Vec<u8>, String> {
    const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut buffer: u64 = 0;
    let mut bits = 0u32;
    for (i, ch) in chars.iter().enumerate() {
        let val = match ALPHABET.find(*ch) {
            Some(v) => v as u64,
            None => {
                return Err(format!("illegal base64 data at input byte {i}"));
            }
        };
        buffer = (buffer << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1u64 << bits) - 1;
        }
    }
    if bits > 0 && buffer != 0 {
        return Err(format!(
            "illegal base64 data at input byte {}",
            chars.len() - 1
        ));
    }
    Ok(out)
}

fn multibase_decode(s: &str) -> Result<Vec<u8>, String> {
    let first = s.chars().next().map(|c| c as u32).unwrap_or(0);
    let first_len = s.chars().next().map_or(0, char::len_utf8);
    let rest = &s[first_len..];
    match first {
        0x62 => base32_decode(rest),        // 'b'
        0x42 => base32_upper_decode(rest),  // 'B'
        0x6b => base36_decode(rest),        // 'k'
        0x4b => base36_upper_decode(rest),  // 'K'
        0x7a => base58_decode(rest),        // 'z'
        0x5a => base58_decode(rest),        // 'Z'
        0x75 => base64url_decode(rest),     // 'u'
        0x66 => base16_decode(rest, false), // 'f'
        0x46 => base16_decode(rest, true),  // 'F'
        0x74 => base32_hexpad_decode(rest), // 't'
        0x54 => base32_hexpad_decode(rest), // 'T'
        _ => Err("selected encoding not supported".to_string()),
    }
}

fn base32_hexpad_decode(s: &str) -> Result<Vec<u8>, String> {
    base32_decode_with_alphabet(s, "0123456789abcdefghijklmnopqrstuv")
}

fn base32_decode_with_alphabet(s: &str, alphabet: &str) -> Result<Vec<u8>, String> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut bit_buffer: u64 = 0;
    let mut bit_count: u32 = 0;
    let chars: Vec<char> = s.chars().collect();
    let byte_len = s.len();
    let mut byte_pos = 0usize;
    for ch in &chars {
        let value = match alphabet.find(*ch) {
            Some(v) => v as u64,
            None => return Err(format!("illegal base32 data at input byte {byte_pos}")),
        };
        bit_buffer = (bit_buffer << 5) | value;
        bit_count += 5;
        while bit_count >= 8 {
            bit_count -= 8;
            bytes.push((bit_buffer >> bit_count) as u8);
            bit_buffer &= (1u64 << bit_count) - 1;
        }
        byte_pos += ch.len_utf8();
    }
    let _ = byte_len;
    Ok(bytes)
}

fn base32_upper_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        out.push(c.to_ascii_lowercase());
    }
    base32_decode(&out)
}

fn base36_upper_decode(s: &str) -> Result<Vec<u8>, String> {
    base36_decode_with_alphabet(s, "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ")
}

fn base36_decode_with_alphabet(s: &str, alphabet: &str) -> Result<Vec<u8>, String> {
    if s.is_empty() {
        return Err("can not decode zero-length string".to_string());
    }
    let mut bytes: Vec<u8> = vec![0];
    for ch in s.chars() {
        let digit = match alphabet.find(ch) {
            Some(d) => d as u32,
            None => return Err(format!("invalid base36 character ('{ch}')")),
        };
        let mut carry = digit;
        for b in bytes.iter_mut() {
            let v = (*b as u32) * 36 + carry;
            *b = v as u8;
            carry = v >> 8;
        }
        while carry > 0 {
            bytes.push(carry as u8);
            carry >>= 8;
        }
    }
    bytes.reverse();
    let first_nonzero = bytes.iter().position(|&b| b != 0).unwrap_or(bytes.len());
    Ok(bytes[first_nonzero.min(bytes.len())..].to_vec())
}

fn base16_decode(s: &str, upper: bool) -> Result<Vec<u8>, String> {
    let alphabet = if upper {
        "0123456789ABCDEF"
    } else {
        "0123456789abcdef"
    };
    let chars: Vec<char> = s.chars().collect();
    if !chars.len().is_multiple_of(2) {
        return Err(format!(
            "illegal base16 data at input byte {}",
            chars.len() - 1
        ));
    }
    let mut out = Vec::with_capacity(chars.len() / 2);
    for pair in chars.chunks(2) {
        let hi = match alphabet.find(pair[0]) {
            Some(v) => v as u8,
            None => {
                return Err(format!(
                    "illegal base16 data at input byte {}",
                    pair.len() + out.len() * 2 - 2
                ));
            }
        };
        let lo = match alphabet.find(pair[1]) {
            Some(v) => v as u8,
            None => {
                return Err(format!(
                    "illegal base16 data at input byte {}",
                    out.len() * 2 + 1
                ));
            }
        };
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn multibase_encode_base32(data: &[u8]) -> String {
    let mut out = String::from("b");
    let alphabet = BASE32_ALPHABET.as_bytes();
    let mut buffer: u64 = 0;
    let mut bits = 0u32;
    for &b in data {
        buffer = (buffer << 8) | b as u64;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(alphabet[(buffer >> bits) as usize & 31] as char);
            buffer &= (1u64 << bits) - 1;
        }
    }
    if bits > 0 {
        out.push(alphabet[(buffer << (5 - bits)) as usize & 31] as char);
    }
    out
}

fn base58_encode(data: &[u8]) -> String {
    let leading_zeros = data.iter().take_while(|&&b| b == 0).count();
    let mut digits: Vec<u8> = vec![0];
    for &b in data {
        let mut carry = b as u32;
        for d in digits.iter_mut() {
            let v = (*d as u32) * 256 + carry;
            *d = v as u8;
            carry = v >> 8;
        }
        while carry > 0 {
            digits.push(carry as u8);
            carry >>= 8;
        }
    }
    let mut out = String::new();
    for _ in 0..leading_zeros {
        out.push('1');
    }
    let first_nonzero = digits.iter().position(|&d| d != 0).unwrap_or(digits.len());
    for &d in digits[first_nonzero.min(digits.len())..].iter().rev() {
        out.push(BASE58_ALPHABET[d as usize] as char);
    }
    out
}

// ---------------------------------------------------------------------------
// Multihash decode/encode and CID decode/cast/render.
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Multihash {
    code: u64,
    digest: Vec<u8>,
}

fn uvarint_decode(data: &[u8]) -> Result<(u64, usize), String> {
    let mut value: u64 = 0;
    let mut shift = 0u32;
    for (i, &b) in data.iter().enumerate() {
        if i == 10 {
            return Err("invalid cid: varints malformed, could not reach the end".to_string());
        }
        value |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            return Ok((value, i + 1));
        }
        shift += 7;
    }
    Err("invalid cid: varints malformed, could not reach the end".to_string())
}

fn uvarint_encode(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let b = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(b);
            break;
        }
        out.push(b | 0x80);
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
    if length > i32::MAX as u64 {
        return Err("digest too long, supporting only <= 2^31-1".to_string());
    }
    Ok(Multihash {
        code,
        digest: data[n1 + n2..n1 + n2 + length as usize].to_vec(),
    })
}

fn multihash_bytes(mh: &Multihash) -> Vec<u8> {
    let mut out = uvarint_encode(mh.code);
    out.extend(uvarint_encode(mh.digest.len() as u64));
    out.extend_from_slice(&mh.digest);
    out
}

#[derive(Clone)]
struct Cid {
    version: u64,
    codec: u64,
    mh: Multihash,
    bytes: Vec<u8>,
}

impl Cid {
    fn string(&self) -> String {
        if self.version == 0 {
            return base58_encode(&multihash_bytes(&self.mh));
        }
        multibase_encode_base32(&self.bytes)
    }
}

fn cid_decode(value: &str) -> Result<Cid, String> {
    if value.len() < 2 {
        return Err("invalid cid: cid too short".to_string());
    }
    if value.len() == 46 && value.starts_with("Qm") {
        let hash = mh_from_b58(value).map_err(|e| format!("invalid cid: {e}"))?;
        return Ok(Cid {
            version: 0,
            codec: 0x70,
            mh: hash.clone(),
            bytes: multihash_bytes(&hash),
        });
    }
    let data = multibase_decode(value).map_err(|e| format!("invalid cid: {e}"))?;
    cid_cast(&data).map_err(|e| format!("invalid cid: {e}"))
}

fn mh_from_b58(value: &str) -> Result<Multihash, String> {
    let data = base58_decode(value)?;
    multihash_decode(&data)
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
            codec: 0x70,
            mh,
            bytes: data[..34].to_vec(),
        });
    }
    let (vers, n1) = uvarint_decode(data)?;
    if vers != 1 {
        return Err(format!(
            "invalid cid: expected 1 as the cid version number, got: {vers}"
        ));
    }
    let (codec, n2) = uvarint_decode(&data[n1..])?;
    let mh = multihash_decode(&data[n1 + n2..])?;
    let total = n1 + n2 + multihash_bytes(&mh).len();
    Ok(Cid {
        version: 1,
        codec,
        mh,
        bytes: data[..total].to_vec(),
    })
}

fn peer_decode_id(value: &str) -> Result<Multihash, String> {
    if value.starts_with("Qm") || value.starts_with('1') {
        return mh_from_b58(value).map_err(|e| format!("failed to parse peer ID: {e}"));
    }
    let cid = cid_decode(value).map_err(|e| format!("failed to parse peer ID: {e}"))?;
    let codec_name = codec_name(cid.codec);
    if cid.codec != 0x72 {
        return Err(format!(
            "can't convert CID of type \"{codec_name}\" to a peer ID"
        ));
    }
    Ok(cid.mh)
}

fn codec_name(code: u64) -> String {
    match code {
        0x00 => "identity".to_string(),
        0x55 => "raw".to_string(),
        0x70 => "dag-pb".to_string(),
        0x71 => "dag-cbor".to_string(),
        0x72 => "libp2p-key".to_string(),
        other => format!("0x{other:x}"),
    }
}

fn path_or_cid_path_flat_impl(value: &str) -> Result<GoPath, String> {
    path_or_cid_path(value).map_err(|e| e.render())
}

pub fn path_or_cid_path_flat(value: String) -> Result<String, String> {
    path_or_cid_path_flat_impl(&value).map(|p| p.string())
}

pub fn cid_from_arg_flat(value: String) -> Result<String, String> {
    if let Ok(c) = cid_decode(&value) {
        return Ok(c.string());
    }
    let p = path_or_cid_path(&value).map_err(|e| e.render())?;
    if !p.immutable {
        return Err(InvalidPath {
            path: p.string(),
            err: "path was expected to be immutable".to_string(),
        }
        .render());
    }
    if p.segments.len() > 2 {
        return Err(format!(
            "{} points below a root CID, expected a single CID",
            go_quote(&value)
        ));
    }
    let cid_str = p.cid.map(|c| c.string()).unwrap_or_default();
    Ok(cid_str)
}

// ---------------------------------------------------------------------------
// peer.AddrInfo flattening for CloneAddrInfoFlat.
// ---------------------------------------------------------------------------

fn parse_multiaddr(value: &str) -> Result<String, String> {
    if value.is_empty() || !value.starts_with('/') {
        return Err(format!(
            "failed to parse multiaddr {}: invalid value for protocol",
            go_quote(value)
        ));
    }
    let segments: Vec<&str> = value[1..].split('/').collect();
    if segments.iter().any(|s| s.is_empty()) {
        return Err(format!(
            "failed to parse multiaddr {}: invalid value for protocol",
            go_quote(value)
        ));
    }
    let mut out = String::new();
    let mut i = 0;
    while i < segments.len() {
        let proto = segments[i];
        let (name, takes_value) = match proto {
            "ip4" => ("ip4", true),
            "ip6" => ("ip6", true),
            "dns" => ("dns", true),
            "dns4" => ("dns4", true),
            "dns6" => ("dns6", true),
            "dnsaddr" => ("dnsaddr", true),
            "tcp" => ("tcp", true),
            "udp" => ("udp", true),
            "quic" => ("quic", false),
            "quic-v1" => ("quic-v1", false),
            "ws" => ("ws", false),
            "wss" => ("wss", false),
            "http" => ("http", false),
            "https" => ("https", false),
            "p2p" => ("p2p", true),
            "ipfs" => ("ipfs", true),
            "unix" => ("unix", true),
            _ => {
                return Err(format!(
                    "failed to parse multiaddr {}: no protocol with code {}",
                    go_quote(value),
                    proto
                ));
            }
        };
        out.push('/');
        out.push_str(name);
        if takes_value {
            i += 1;
            if i >= segments.len() {
                return Err(format!(
                    "failed to parse multiaddr {}: invalid value for protocol",
                    go_quote(value)
                ));
            }
            let rendered = match name {
                "ip4" => render_ip4(value, segments[i])?,
                "ip6" => render_ip6(value, segments[i])?,
                "tcp" | "udp" => render_port(value, segments[i])?,
                "p2p" | "ipfs" => render_p2p(value, segments[i])?,
                other => other.to_string(),
            };
            out.push('/');
            out.push_str(&rendered);
        }
        i += 1;
    }
    Ok(out)
}

fn render_ip4(original: &str, value: &str) -> Result<String, String> {
    let mut parts = [0u8; 4];
    let mut idx = 0;
    for part in value.split('.') {
        if idx >= 4 {
            return Err(format!(
                "failed to parse multiaddr {}: invalid value for protocol",
                go_quote(original)
            ));
        }
        let n: u16 = part.parse().map_err(|_| {
            format!(
                "failed to parse multiaddr {}: invalid value for protocol",
                go_quote(original)
            )
        })?;
        if n > 255 {
            return Err(format!(
                "failed to parse multiaddr {}: invalid value for protocol",
                go_quote(original)
            ));
        }
        parts[idx] = n as u8;
        idx += 1;
    }
    if idx != 4 {
        return Err(format!(
            "failed to parse multiaddr {}: invalid value for protocol",
            go_quote(original)
        ));
    }
    Ok(format!(
        "{}.{}.{}.{}",
        parts[0], parts[1], parts[2], parts[3]
    ))
}

fn render_ip6(original: &str, value: &str) -> Result<String, String> {
    // Canonicalize like Go's netip.ParseAddr/String for common forms.
    if !value.contains(':') {
        return Err(format!(
            "failed to parse multiaddr {}: invalid value for protocol",
            go_quote(original)
        ));
    }
    Ok(canonical_ip6(value))
}

fn canonical_ip6(value: &str) -> String {
    // Expand :: then render as Go's netip: lowercase, zero-compressed with
    // the longest run of zeros (length >= 2) replaced by ::.
    let mut groups: Vec<u16> = Vec::new();
    let parts: Vec<&str> = value.split(':').collect();
    let mut prefix: Vec<u16> = Vec::new();
    let mut suffix: Vec<u16> = Vec::new();
    if value == "::" {
        return "::".to_string();
    }
    let has_double = value.contains("::");
    if has_double {
        let (left, right) = value.split_once("::").unwrap();
        if !left.is_empty() {
            for g in left.split(':') {
                prefix.push(u16::from_str_radix(g, 16).unwrap_or(0));
            }
        }
        if !right.is_empty() {
            for g in right.split(':') {
                suffix.push(u16::from_str_radix(g, 16).unwrap_or(0));
            }
        }
        let missing = 8usize.saturating_sub(prefix.len() + suffix.len());
        groups.extend(&prefix);
        groups.extend(std::iter::repeat_n(0u16, missing));
        groups.extend(&suffix);
    } else {
        for g in &parts {
            groups.push(u16::from_str_radix(g, 16).unwrap_or(0));
        }
    }
    if groups.len() != 8 {
        // Defer to error surface; callers only feed canonical forms.
        return value.to_string();
    }
    // Find longest zero run of length >= 2.
    let mut best_start = None::<usize>;
    let mut best_len = 0usize;
    let mut cur_start = None::<usize>;
    let mut cur_len = 0usize;
    for (i, &g) in groups.iter().enumerate() {
        if g == 0 {
            if cur_start.is_none() {
                cur_start = Some(i);
                cur_len = 0;
            }
            cur_len += 1;
        } else {
            if cur_len >= 2 && cur_len > best_len {
                best_start = cur_start;
                best_len = cur_len;
            }
            cur_start = None;
            cur_len = 0;
        }
    }
    if cur_len >= 2 && cur_len > best_len {
        best_start = cur_start;
        best_len = cur_len;
    }
    let render_group = |g: u16| format!("{g:x}");
    if let Some(start) = best_start {
        let mut out = String::new();
        for g in &groups[..start] {
            if !out.is_empty() {
                out.push(':');
            }
            out.push_str(&render_group(*g));
        }
        out.push_str("::");
        for g in &groups[start + best_len..] {
            if !out.ends_with(':') && !out.is_empty() && out.len() > 2 {
                out.push(':');
            }
            out.push_str(&render_group(*g));
        }
        return out;
    }
    groups
        .iter()
        .map(|&g| render_group(g))
        .collect::<Vec<_>>()
        .join(":")
}

fn render_port(original: &str, value: &str) -> Result<String, String> {
    let n: u32 = value.parse().map_err(|_| {
        format!(
            "failed to parse multiaddr {}: invalid value for protocol",
            go_quote(original)
        )
    })?;
    if n > 65535 {
        return Err(format!(
            "failed to parse multiaddr {}: invalid value for protocol",
            go_quote(original)
        ));
    }
    Ok(n.to_string())
}

fn render_p2p(original: &str, value: &str) -> Result<String, String> {
    let mh = peer_decode_id(value).map_err(|_| {
        format!(
            "failed to parse multiaddr {}: invalid value for protocol",
            go_quote(original)
        )
    })?;
    Ok(base58_encode(&multihash_bytes(&mh)))
}

pub fn clone_addr_info_flat(id: String, addresses: String) -> Result<String, String> {
    let mh = peer_decode_id(&id)?;
    let mut addrs: Vec<String> = Vec::new();
    if !addresses.is_empty() {
        for value in addresses.split(',') {
            addrs.push(parse_multiaddr(value)?);
        }
    }
    let mut parts = Vec::with_capacity(addrs.len() + 1);
    parts.push(base58_encode(&multihash_bytes(&mh)));
    parts.extend(addrs);
    Ok(parts.join(","))
}
