//! Pure-Rust RFC 4648 base64 encoder and decoder for UBL embedded attachments.

use crate::UblError;

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes raw bytes using standard RFC 4648 base64 with `=` padding.
#[must_use]
pub fn encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let (chunks, rem) = input.as_chunks::<3>();
    for chunk in chunks {
        let n = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | (chunk[2] as u32);
        out.push(ALPHABET[((n >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 0x3f) as usize] as char);
        out.push(ALPHABET[((n >> 6) & 0x3f) as usize] as char);
        out.push(ALPHABET[(n & 0x3f) as usize] as char);
    }
    if rem.len() == 1 {
        let n = (rem[0] as u32) << 16;
        out.push(ALPHABET[((n >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 0x3f) as usize] as char);
        out.push('=');
        out.push('=');
    } else if rem.len() == 2 {
        let n = ((rem[0] as u32) << 16) | ((rem[1] as u32) << 8);
        out.push(ALPHABET[((n >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 0x3f) as usize] as char);
        out.push(ALPHABET[((n >> 6) & 0x3f) as usize] as char);
        out.push('=');
    }
    out
}

/// Decodes standard RFC 4648 base64 (ignoring ASCII whitespace).
pub fn decode(input: &str) -> Result<Vec<u8>, UblError> {
    let mut buf = [0u8; 4];
    let mut count = 0usize;
    let mut out = Vec::with_capacity((input.len() / 4) * 3);
    let mut seen_padding = false;

    for byte in input.bytes() {
        if matches!(byte, b' ' | b'\n' | b'\r' | b'\t') {
            continue;
        }
        if seen_padding {
            return Err(UblError::InvalidBase64(
                "unexpected characters after base64 padding".to_owned(),
            ));
        }
        buf[count] = byte;
        count += 1;
        if count == 4 {
            decode_quad(buf, &mut out, &mut seen_padding)?;
            count = 0;
        }
    }

    if count != 0 {
        return Err(UblError::InvalidBase64(
            "base64 input length must be a multiple of 4".to_owned(),
        ));
    }

    Ok(out)
}

fn decode_quad(quad: [u8; 4], out: &mut Vec<u8>, seen_padding: &mut bool) -> Result<(), UblError> {
    let a = decode_char(quad[0])?;
    let b = decode_char(quad[1])?;
    match (quad[2], quad[3]) {
        (b'=', b'=') => {
            *seen_padding = true;
            out.push((a << 2) | (b >> 4));
        }
        (c_byte, b'=') => {
            *seen_padding = true;
            let c = decode_char(c_byte)?;
            out.push((a << 2) | (b >> 4));
            out.push((b << 4) | (c >> 2));
        }
        (b'=', _) => {
            return Err(UblError::InvalidBase64(
                "invalid base64 padding placement".to_owned(),
            ));
        }
        (c_byte, d_byte) => {
            let c = decode_char(c_byte)?;
            let d = decode_char(d_byte)?;
            out.push((a << 2) | (b >> 4));
            out.push((b << 4) | (c >> 2));
            out.push((c << 6) | d);
        }
    }
    Ok(())
}

fn decode_char(byte: u8) -> Result<u8, UblError> {
    match byte {
        b'A'..=b'Z' => Ok(byte - b'A'),
        b'a'..=b'z' => Ok(byte - b'a' + 26),
        b'0'..=b'9' => Ok(byte - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        _ => Err(UblError::InvalidBase64(format!(
            "invalid base64 byte 0x{byte:02x}"
        ))),
    }
}
