//! A password is kept as a fingerprint that takes long to make.
use crate::backup::chance;
use crate::mark::mark;
use crate::sha256::sha256;

const ROUNDS: u32 = 600_000;

pub struct Password {
    salt: [u8; 16],
    print: Vec<u8>,
}

impl Password {
    pub fn new(typed: &str) -> Password {
        let salt = chance();
        Password {
            salt,
            print: slow(typed, &salt, ROUNDS),
        }
    }

    pub fn fits(&self, typed: &str) -> bool {
        slow(typed, &self.salt, ROUNDS) == self.print
    }
}

/// PBKDF2: marks of marks of marks, all mixed together.
fn slow(typed: &str, salt: &[u8], rounds: u32) -> Vec<u8> {
    let first = [salt, &[0, 0, 0, 1]].concat();
    let mut last = mark(sha256, typed.as_bytes(), &first);
    let mut all = last.clone();
    for _ in 1..rounds {
        last = mark(sha256, typed.as_bytes(), &last);
        for (a, b) in all.iter_mut().zip(&last) {
            *a ^= b;
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex;

    #[test]
    fn the_well_known_examples() {
        assert_eq!(
            hex(&slow("password", b"salt", 1)),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b"
        );
        assert_eq!(
            hex(&slow("password", b"salt", 4096)),
            "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a"
        );
    }
}
