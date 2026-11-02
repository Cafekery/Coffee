//! Wire encodings shared by the manifest and its signing tool.

pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = ((chunk[0] as u32) << 16) | ((*chunk.get(1).unwrap_or(&0) as u32) << 8) | *chunk.get(2).unwrap_or(&0) as u32;
        for shift in [18, 12] { out.push(ALPHABET[((n >> shift) & 63) as usize] as char); }
        out.push(if chunk.len() > 1 { ALPHABET[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { ALPHABET[(n & 63) as usize] as char } else { '=' });
    }
    out
}

pub(crate) fn unbase64<const N: usize>(text: &str) -> Result<[u8; N], String> {
    let digit = |c| match c {
        b'A'..=b'Z' => Some(c - b'A'), b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52), b'+' => Some(62), b'/' => Some(63), _ => None,
    };
    if !text.len().is_multiple_of(4) { return Err("invalid base64 length".into()); }
    let mut bytes = Vec::new();
    for chunk in text.as_bytes().chunks(4) {
        let a = digit(chunk[0]).ok_or("invalid base64")? as u32;
        let b = digit(chunk[1]).ok_or("invalid base64")? as u32;
        let c = if chunk[2] == b'=' { 0 } else { digit(chunk[2]).ok_or("invalid base64")? as u32 };
        let d = if chunk[3] == b'=' { 0 } else { digit(chunk[3]).ok_or("invalid base64")? as u32 };
        let n = a << 18 | b << 12 | c << 6 | d;
        bytes.push((n >> 16) as u8);
        if chunk[2] != b'=' { bytes.push((n >> 8) as u8); }
        if chunk[3] != b'=' { bytes.push(n as u8); }
    }
    let array: [u8; N] = bytes.try_into().map_err(|_| "wrong decoded base64 length")?;
    if base64(&array) != text { return Err("non-canonical base64".into()); }
    Ok(array)
}

pub(crate) fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

pub(crate) fn unhex(text: &str) -> Result<[u8; 32], String> {
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) { return Err("invalid SHA-256 hex".into()); }
    let mut digest = [0; 32];
    for (i, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).map_err(|_| "invalid SHA-256 hex")?;
    }
    Ok(digest)
}
