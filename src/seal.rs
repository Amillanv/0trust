//! The seal: the signature of the owner (SPEC.md, "Words" and decisions 3 and 4).
//! The key is an Ed25519 SSH key. zerotrust reads the public key in its own code.

use sha2::{Digest, Sha256};

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The start of the blob of an Ed25519 public key: the length and the name of the type, and
/// the length of the key. The 32 bytes of the key come after it.
const KEY_START: &[u8] = b"\0\0\0\x0bssh-ed25519\0\0\0\x20";

/// Gives bytes as base64 with no padding.
pub fn encode(bytes: &[u8]) -> String {
    let mut text = String::new();
    for part in bytes.chunks(3) {
        let bits = part
            .iter()
            .fold(0, |bits, byte| (bits << 8) | u32::from(*byte));
        let bits = bits << (8 * (3 - part.len()));
        for index in 0..=part.len() {
            text.push(ALPHABET[(bits >> (18 - 6 * index)) as usize & 63] as char);
        }
    }
    text
}

/// Reads base64, with full padding or with none. Gives `None` for each other text.
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let body = text.trim_end_matches('=');
    if text.len() != body.len() && text.len() != body.len().div_ceil(4) * 4 {
        return None;
    }
    let (mut bytes, mut bits, mut count) = (Vec::new(), 0u32, 0);
    for sign in body.bytes() {
        bits = (bits << 6) | ALPHABET.iter().position(|other| *other == sign)? as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
        }
    }
    // Only the text that `encode` gives is accepted. Thus each text has one meaning.
    (encode(&bytes) == body).then_some(bytes)
}

/// Reads the text of a public key file: one line with `ssh-ed25519`, the key in base64, and
/// possibly a comment. Gives the blob of the key, or `None` for each other text.
pub fn key(text: &str) -> Option<Vec<u8>> {
    let line = text.strip_suffix('\n').unwrap_or(text);
    let mut fields = line.split(' ');
    let blob = match (fields.next(), fields.next()) {
        (Some("ssh-ed25519"), Some(base64)) if !line.contains('\n') => decode(base64)?,
        _ => return None,
    };
    (blob.len() == KEY_START.len() + 32 && blob.starts_with(KEY_START)).then_some(blob)
}

/// Gives the line of the file `key.pub`: the type and the key. It has no comment, because a
/// comment often names a person and a computer.
pub fn key_line(blob: &[u8]) -> String {
    format!("ssh-ed25519 {}\n", encode(blob))
}

/// Gives the fingerprint of a key in the form that `ssh-keygen -l` shows (SPEC.md, decision 4).
pub fn fingerprint(blob: &[u8]) -> String {
    format!("SHA256:{}", encode(&Sha256::digest(blob)))
}
