//! Byte-for-byte port of Go 1.26.5 `time.ParseDuration` (`src/time/format.go`, lines 1631-1728)
//! and the `time` package's simplified `quote` (line 865), on the input's UTF-8 bytes, like Go
//! strings. Overflow accumulation wraps (`d += v` on uint64), matching Go.

#![forbid(unsafe_code)]

/// Port of `time.quote`: escapes bytes >= 0x80 or < 0x20 as `\xHH` (lowercase); everything else
/// is literal except `"` and `\`, which get a backslash.
fn quote(s: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for &b in s.as_bytes() {
        if !(b' '..0x80).contains(&b) {
            out.push_str("\\x");
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 15) as usize] as char);
        } else {
            if b == b'"' || b == b'\\' {
                out.push('\\');
            }
            out.push(b as char);
        }
    }
    out.push('"');
    out
}

fn invalid(orig: &str) -> String {
    format!("time: invalid duration {}", quote(orig))
}

/// One `([0-9]*)(\.[0-9]*)?unit` component of a duration: the scaled nanoseconds and the index
/// after it, or Go's exact error text.
fn component(orig: &str, b: &[u8], mut i: usize) -> Result<(u64, usize), String> {
    const LIMIT: u64 = 1 << 63;
    if b[i] != b'.' && !b[i].is_ascii_digit() {
        return Err(invalid(orig));
    }
    let pre = b[i].is_ascii_digit();
    let (mut v, mut f, mut scale, mut post, mut ovf) = (0u64, 0u64, 1f64, false, false);
    while i < b.len() && b[i].is_ascii_digit() {
        if v > LIMIT / 10 {
            return Err(invalid(orig));
        }
        v = v * 10 + u64::from(b[i] - b'0');
        if v > LIMIT {
            return Err(invalid(orig));
        }
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            post = true;
            if !ovf && f > (LIMIT - 1) / 10 {
                ovf = true;
            }
            if !ovf {
                let y = f * 10 + u64::from(b[i] - b'0');
                if y <= LIMIT {
                    f = y;
                    scale *= 10.0;
                }
                ovf |= y > LIMIT;
            }
            i += 1;
        }
    }
    if !pre && !post {
        return Err(invalid(orig));
    }
    let start = i;
    while i < b.len() && b[i] != b'.' && !b[i].is_ascii_digit() {
        i += 1;
    }
    if start == i {
        return Err(format!("time: missing unit in duration {}", quote(orig)));
    }
    let unit = &orig[start..i];
    let n: u64 = match unit {
        "ns" => 1,
        "us" | "µs" | "μs" => 1_000,
        "ms" => 1_000_000,
        "s" => 1_000_000_000,
        "m" => 60_000_000_000,
        "h" => 3_600_000_000_000,
        _ => {
            return Err(format!(
                "time: unknown unit {} in duration {}",
                quote(unit),
                quote(orig)
            ));
        }
    };
    if v > LIMIT / n {
        return Err(invalid(orig));
    }
    v *= n;
    if f > 0 {
        v = v.wrapping_add((f as f64 * (n as f64 / scale)) as u64);
        if v > LIMIT {
            return Err(invalid(orig));
        }
    }
    Ok((v, i))
}

/// Port of `time.ParseDuration`: the duration in nanoseconds, or Go's exact error text.
pub fn parse(orig: &str) -> Result<i64, String> {
    const LIMIT: u64 = 1 << 63;
    let b = orig.as_bytes();
    let (neg, mut i) = (
        b.first() == Some(&b'-'),
        usize::from(matches!(b.first(), Some(b'-' | b'+'))),
    );
    if &orig[i..] == "0" {
        return Ok(0);
    }
    if i == b.len() {
        return Err(invalid(orig));
    }
    let mut d = 0u64;
    while i < b.len() {
        let (v, next) = component(orig, b, i)?;
        i = next;
        d = d.wrapping_add(v);
        if d > LIMIT {
            return Err(invalid(orig));
        }
    }
    if neg {
        Ok(0u64.wrapping_sub(d) as i64)
    } else if d > i64::MAX as u64 {
        Err(invalid(orig))
    } else {
        Ok(d as i64)
    }
}
