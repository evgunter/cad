//! Base64 (RFC 4648, section 4, with padding) for the files that a
//! document holds: a third shorter than [`super::hexbytes`], which the
//! short payloads keep. Strict on load, so bytes have one spelling.

use serde::{Deserialize, Deserializer, Serializer, de::Error as _};

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `bytes` as text.
#[must_use]
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let at = |i: usize| u32::from(three.get(i).copied().unwrap_or(0));
        let word = at(0) << 16 | at(1) << 8 | at(2);
        for digit in 0..4 {
            out.push(if digit <= three.len() {
                char::from(DIGITS[(word >> (18 - 6 * digit)) as usize & 63])
            } else {
                '='
            });
        }
    }
    out
}

/// The bytes that `text` spells as [`encode`] spells them, and `None` for
/// any other text.
#[must_use]
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    for four in text.as_bytes().chunks(4) {
        let digits = four.iter().take_while(|&&c| c != b'=').count();
        if digits < 2 {
            return None;
        }
        let mut word = 0;
        for &c in &four[..digits] {
            word = word << 6 | value(c)?;
        }
        word <<= 6 * (4 - digits);
        let [_, bytes @ ..] = u32::to_be_bytes(word);
        out.extend_from_slice(&bytes[..digits - 1]);
    }
    // One spelling: whole groups, padding at the end alone, no spare bits.
    (encode(&out) == text).then_some(out)
}

fn value(c: u8) -> Option<u32> {
    Some(u32::from(match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    }))
}

/// Serializes `bytes` as [`encode`] spells them.
///
/// # Errors
///
/// The serializer's own.
pub fn serialize<S: Serializer>(bytes: &[u8], ser: S) -> Result<S::Ok, S::Error> {
    ser.serialize_str(&encode(bytes))
}

/// Deserializes what [`serialize`] wrote.
///
/// # Errors
///
/// A refusal of any other text.
pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<Vec<u8>, D::Error> {
    decode(&String::deserialize(de)?).ok_or_else(|| D::Error::custom("a file is not in base64"))
}

#[cfg(test)]
mod tests {
    use super::{decode, encode};

    #[test]
    fn the_rfcs_own_examples() {
        for (bytes, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(encode(bytes.as_bytes()), text);
            assert_eq!(decode(text).as_deref(), Some(bytes.as_bytes()));
        }
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(decode(&encode(&all)), Some(all));
    }

    #[test]
    fn no_other_spelling_is_read() {
        for text in [
            "Zg", "Zg=", "Zh==", "Zm9", "Zm9=", "Zg==Zg==", "=", "====", "Z===", "Zm 9", "Zm9v\n",
            "Zm-_",
        ] {
            assert_eq!(decode(text), None, "{text:?}");
        }
    }
}
