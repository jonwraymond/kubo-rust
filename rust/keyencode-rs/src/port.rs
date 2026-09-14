//! Peer-key formatting derived from recorded adapter behavior and CID wire formats.
#![forbid(unsafe_code)]

use multibase::Base;

fn base(label: &str) -> Result<Base, String> {
    let names = [
        ("identity", '\0'),
        ("base2", '0'),
        ("base16", 'f'),
        ("base16upper", 'F'),
        ("base32", 'b'),
        ("base32upper", 'B'),
        ("base32pad", 'c'),
        ("base32padupper", 'C'),
        ("base32hex", 'v'),
        ("base32hexupper", 'V'),
        ("base32hexpad", 't'),
        ("base32hexpadupper", 'T'),
        ("base36", 'k'),
        ("base36upper", 'K'),
        ("base58btc", 'z'),
        ("base58flickr", 'Z'),
        ("base64", 'm'),
        ("base64pad", 'M'),
        ("base64url", 'u'),
        ("base64urlpad", 'U'),
        ("base256emoji", '🚀'),
    ];
    if label.is_empty() {
        return Err("empty multibase encoding".into());
    }
    names
        .iter()
        .find(|(name, code)| *name == label || code.to_string() == label)
        .and_then(|(_, code)| Base::from_code(*code).ok())
        .ok_or_else(|| format!("unsupported multibase encoding: {label}"))
}

// Go's JSON bridge replaces each invalid UTF-8 byte, not each invalid byte sequence.
fn go_string(mut bytes: &[u8]) -> String {
    let mut out = String::new();
    while !bytes.is_empty() {
        match std::str::from_utf8(bytes) {
            Ok(s) => {
                out.push_str(s);
                break;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                if let Ok(s) = std::str::from_utf8(&bytes[..valid]) {
                    out.push_str(s);
                }
                out.push('\u{fffd}');
                bytes = &bytes[valid + 1..];
            }
        }
    }
    out
}

fn peer_hash(id: &str) -> Result<Vec<u8>, String> {
    let bad = "failed to parse peer ID: invalid cid: ";
    if id.len() < 2 {
        return Err(format!("{bad}cid too short"));
    }
    let hash = if id.starts_with("Qm") || id.starts_with('1') {
        bs58::decode(id)
            .into_vec()
            .map_err(|_| format!("{bad}selected encoding not supported"))?
    } else {
        let (_, bytes) =
            multibase::decode(id).map_err(|_| format!("{bad}selected encoding not supported"))?;
        let cid = cid::Cid::try_from(bytes.as_slice()).map_err(|e| format!("{bad}{e}"))?;
        if cid.codec() != 0x72 {
            return Err("can't convert CID of type other than libp2p-key into a peer ID".into());
        }
        cid.hash().to_bytes()
    };
    cid::multihash::Multihash::<1024>::from_bytes(&hash)
        .map_err(|e| format!("failed to parse peer ID: {e}"))?;
    Ok(hash)
}

/// Format a textual peer ID as a bare multihash or libp2p-key CID.
pub fn format(format_label: String, id_str: String) -> Result<String, String> {
    let bare = matches!(format_label.as_str(), "b58mh" | "v0");
    let encoding = if bare {
        Base::Base58Btc
    } else {
        base(&format_label)?
    };
    let hash = peer_hash(&id_str)?;
    if bare {
        return Ok(bs58::encode(hash).into_string());
    }
    let mut bytes = vec![1, 0x72];
    bytes.extend_from_slice(&hash);
    if encoding == Base::Identity {
        bytes.insert(0, 0);
        return Ok(go_string(&bytes));
    }
    Ok(multibase::encode(encoding, bytes))
}
