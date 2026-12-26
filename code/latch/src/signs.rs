//! Bytes written as letters and figures.

/// 32 signs, without 0, 1 and 8, which look like O, I and B.
pub const FOR_PEOPLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Writes `bytes` with the given signs.
pub fn write(bytes: &[u8], signs: &str) -> String {
    let signs = signs.as_bytes();
    let size = signs.len().ilog2() as usize;
    let bits: String = bytes.iter().map(|b| format!("{b:08b}")).collect();
    bits.as_bytes()
        .chunks(size)
        .map(|few| {
            let place = few.iter().fold(0, |n, b| n * 2 + (b - b'0') as usize);
            signs[place << (size - few.len())] as char
        })
        .collect()
}

/// Reads what was written with the 32 signs. Spaces don't matter.
pub fn read(text: &str) -> Option<Vec<u8>> {
    let mut bits = String::new();
    for sign in text.to_uppercase().chars().filter(|c| *c != ' ') {
        let place = FOR_PEOPLE.find(sign)?;
        bits += &format!("{place:05b}");
    }
    let eights = bits.as_bytes().chunks_exact(8);
    Some(
        eights
            .map(|eight| eight.iter().fold(0, |n, b| n * 2 + (b - b'0')))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back() {
        assert_eq!(write(b"foobar", FOR_PEOPLE), "MZXW6YTBOI");
        for text in ["", "f", "fo", "foo", "foob", "fooba", "foobar"] {
            let written = write(text.as_bytes(), FOR_PEOPLE);
            assert_eq!(read(&written).unwrap(), text.as_bytes());
        }
        assert_eq!(read("ABC1"), None);
    }
}
