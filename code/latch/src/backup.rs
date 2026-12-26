//! Backup codes: a way back in, each good for one use.
use crate::sha256::sha256;
use crate::signs::{FOR_PEOPLE, write};
use std::fs::File;
use std::io::Read;

/// Bytes that nobody can guess, from the operating system.
pub fn chance<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .expect("this system has no source of chance");
    bytes
}

/// The fingerprints of the codes that are still good.
pub struct Backup {
    prints: Vec<Vec<u8>>,
}

impl Backup {
    /// Eight new codes: the list for Clara, and what the shop keeps.
    pub fn new() -> (Vec<String>, Backup) {
        let codes: Vec<String> = (0..8)
            .map(|_| write(&chance::<10>(), FOR_PEOPLE))
            .map(|c| [&c[..4], &c[4..8], &c[8..12], &c[12..]].join(" "))
            .collect();
        let prints = codes.iter().map(|c| print_of(c)).collect();
        (codes, Backup { prints })
    }

    pub fn spend(&mut self, typed: &str) -> bool {
        let print = print_of(typed);
        let before = self.prints.len();
        self.prints.retain(|p| *p != print);
        self.prints.len() < before
    }

    pub fn left(&self) -> usize {
        self.prints.len()
    }
}

fn print_of(typed: &str) -> Vec<u8> {
    let plain = typed.replace(' ', "").to_uppercase();
    sha256(plain.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_code_opens_once() {
        let (codes, mut backup) = Backup::new();
        assert_eq!(codes.len(), 8);
        assert!(backup.spend(&codes[3].to_lowercase()));
        assert!(!backup.spend(&codes[3]));
        assert!(!backup.spend(""));
        assert_eq!(backup.left(), 7);
    }
}
