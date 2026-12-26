//! An answer that belongs to one question and one address.
use crate::hex;
use crate::mark::mark;
use crate::sha256::sha256;

pub fn answer(secret: &[u8], question: &str, address: &str) -> String {
    let text = format!("{question} {address}");
    hex(&mark(sha256, secret, text.as_bytes())[..4])
}
