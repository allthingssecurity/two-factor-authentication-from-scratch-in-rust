//! HMAC: a mark that only those who share a secret can make.

/// A fingerprint function: `sha1`, and later `sha256`.
pub type Hash = fn(&[u8]) -> Vec<u8>;

pub fn mark(hash: Hash, secret: &[u8], text: &[u8]) -> Vec<u8> {
    let mut key = secret.to_vec();
    if key.len() > 64 {
        key = hash(&key);
    }
    key.resize(64, 0);
    let mut inner: Vec<u8> = key.iter().map(|b| b ^ 0x36).collect();
    let mut outer: Vec<u8> = key.iter().map(|b| b ^ 0x5c).collect();
    inner.extend(text);
    outer.extend(hash(&inner));
    hash(&outer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hex, sha1::sha1};

    #[test]
    fn the_published_example() {
        let got = mark(sha1, b"Jefe", b"what do ya want for nothing?");
        assert_eq!(hex(&got), "effcdf6ae5eb2fa2d27416d5f184df9c259a7c79");
        let got = mark(
            sha1,
            &[0xaa; 80],
            b"Test Using Larger Than Block-Size Key - Hash Key First",
        );
        assert_eq!(hex(&got), "aa4ae5e15272d00e95705637ce8a3b55ed402112");
    }
}
