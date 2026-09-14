//! The Rust port of `core/commands/mbase-wrapper/mbase.go` — multibase encode/decode/supported.

#![forbid(unsafe_code)]

use multibase::Base;

fn bytes_from_i64(data: &[i64]) -> Vec<u8> {
    data.iter().map(|&b| b as u8).collect()
}

fn bytes_to_i64(data: &[u8]) -> Vec<i64> {
    data.iter().map(|&b| b as i64).collect()
}

/// Maps a multibase encoding name (as accepted by go-multibase's `EncoderByName`)
/// to its multibase prefix character.
fn base_from_name(name: &str) -> Result<Base, String> {
    let code = match name {
        "identity" => '\u{0000}',
        "base2" => '0',
        "base16" => 'f',
        "base16upper" => 'F',
        "base32" => 'b',
        "base32upper" => 'B',
        "base32pad" => 'c',
        "base32padupper" => 'C',
        "base32hex" => 'v',
        "base32hexupper" => 'V',
        "base32hexpad" => 't',
        "base32hexpadupper" => 'T',
        "base36" => 'k',
        "base36upper" => 'K',
        "base58btc" => 'z',
        "base58flickr" => 'Z',
        "base64" => 'm',
        "base64pad" => 'M',
        "base64url" => 'u',
        "base64urlpad" => 'U',
        "base256emoji" => '\u{1F680}',
        _ => return Err(format!("unsupported multibase encoding: {name}")),
    };
    Base::from_code(code).map_err(|e| e.to_string())
}

/// Port of `Encode` (`core/commands/mbase-wrapper/mbase.go:8`).
///
/// Encodes data with the named multibase encoding, prefix included.
pub fn encode(encoding: String, data: Vec<i64>) -> Result<String, String> {
    let base = base_from_name(&encoding)?;
    let bytes = bytes_from_i64(&data);
    Ok(multibase::encode(base, &bytes))
}

/// Port of `Decode` (`core/commands/mbase-wrapper/mbase.go:17`).
///
/// Decodes a multibase string (prefix included), returning the raw bytes.
pub fn decode(s: String) -> Result<Vec<i64>, String> {
    let (_base, data) = multibase::decode(&s).map_err(|e| e.to_string())?;
    Ok(bytes_to_i64(&data))
}

/// Port of `Supported` (`core/commands/mbase-wrapper/mbase.go:26`).
pub fn supported() -> Result<Vec<String>, String> {
    Ok(vec![
        "identity".to_string(),
        "base2".to_string(),
        "base16".to_string(),
        "base16upper".to_string(),
        "base32".to_string(),
        "base32upper".to_string(),
        "base32pad".to_string(),
        "base32padupper".to_string(),
        "base32hex".to_string(),
        "base32hexupper".to_string(),
        "base32hexpad".to_string(),
        "base32hexpadupper".to_string(),
        "base36".to_string(),
        "base36upper".to_string(),
        "base58btc".to_string(),
        "base58flickr".to_string(),
        "base64".to_string(),
        "base64pad".to_string(),
        "base64url".to_string(),
        "base64urlpad".to_string(),
        "base256emoji".to_string(),
    ])
}
