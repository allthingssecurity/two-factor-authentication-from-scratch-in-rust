//! Bytes from chance.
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
