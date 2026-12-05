#![allow(dead_code, unused_variables)]
use crate::encoding::HexError::InvalidCharacter;

pub enum HexError {
    OddLength,
    InvalidCharacter,
}

pub fn hex_to_base64(s: &str) -> Result<String, HexError> {
    let bytes = hex_str_to_bytes(s)?;
    Ok(encode_base64(&bytes))
}

pub fn hex_str_to_bytes(s: &str) -> Result<Vec<u8>, HexError> {
    if s.len() % 2 != 0 {
        return Err(HexError::OddLength);
    }
    let bytes = s
        .as_bytes()
        .chunks(2)
        .map(|a| {
            let high = hex_to_raw_byte(a[0])?;
            let low = hex_to_raw_byte(a[1])?;
            Some((high << 4) | low)
        })
        .collect::<Option<Vec<u8>>>()
        .ok_or(InvalidCharacter)?;
    Ok(bytes)
}

fn hex_to_raw_byte(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

const BASE64_CHARACTER: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode_base64(input: &[u8]) -> String {
    let mut rs = "".to_string();
    for i in (2..input.len()).step_by(3) {
        rs.push(BASE64_CHARACTER[(input[i - 2] >> 2) as usize] as char);
        rs.push(
            BASE64_CHARACTER[(((input[i - 2] & 0b0000_0011) << 4) | (input[i - 1] >> 4)) as usize]
                as char,
        );
        rs.push(
            BASE64_CHARACTER[((input[i - 1] & 0b0000_1111) << 2 | input[i] >> 6) as usize] as char,
        );
        rs.push(BASE64_CHARACTER[(input[i] & 0b0011_1111) as usize] as char);
    }
    match input.len() % 3 {
        1 => {
            rs.push(BASE64_CHARACTER[(input[input.len() - 1] >> 2) as usize] as char);
            rs.push(
                BASE64_CHARACTER[((input[input.len() - 1] & 0b0000_0011) << 4) as usize] as char,
            );
            rs.push_str("==");
        }
        2 => {
            rs.push(BASE64_CHARACTER[(input[input.len() - 2] >> 2) as usize] as char);
            rs.push(
                BASE64_CHARACTER[((input[input.len() - 2] & 0b0000_0011) << 4
                    | input[input.len() - 1] >> 4) as usize] as char,
            );
            rs.push(
                BASE64_CHARACTER[((input[input.len() - 1] & 0b0000_1111) << 2) as usize] as char,
            );
            rs.push('=');
        }
        _ => {}
    }
    rs
}
fn char_to_6bit(b: u8) -> Result<u8, String> {
    match b {
        b'A'..=b'Z' => Ok(b - b'A'),
        b'a'..=b'z' => Ok(b - b'a' + 26),
        b'0'..=b'9' => Ok(b - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        _ => Err(format!("Invalid base64 byte: {}", b)),
    }
}

pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|b| !matches!(b, b'\n' | b'\r' | b' ' | b'\t'))
        .collect();

    if cleaned.is_empty() {
        return Ok(Vec::new());
    }

    if cleaned.len() % 4 != 0 {
        return Err("Base64 length must be a multiple of 4".to_string());
    }

    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    let total_chunks = cleaned.len() / 4;

    for (chunk_idx, chunk) in cleaned.chunks_exact(4).enumerate() {
        let is_last = chunk_idx == total_chunks - 1;

        let c0 = char_to_6bit(chunk[0])?;
        let c1 = char_to_6bit(chunk[1])?;

        let b0 = (c0 << 2) | (c1 >> 4);
        out.push(b0);

        if is_last && chunk[2] == b'=' && chunk[3] == b'=' {
            break;
        }

        let c2 = char_to_6bit(chunk[2])?;
        let b1 = ((c1 & 0b0000_1111) << 4) | (c2 >> 2);
        out.push(b1);

        if is_last && chunk[3] == b'=' {
            break;
        }

        let c3 = char_to_6bit(chunk[3])?;
        let b2 = ((c2 & 0b0000_0011) << 6) | c3;
        out.push(b2);
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64() {
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert_eq!(encode_base64(b"foo"), "Zm9v");
        assert_eq!(encode_base64(b"foob"), "Zm9vYg==");
        assert_eq!(encode_base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn test_result() {
        assert_eq!(
            hex_to_base64(
                "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d"
            ).unwrap_or_default(),
            "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t"
        )
    }
}
