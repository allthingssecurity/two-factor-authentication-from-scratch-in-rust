//! Six digits from a secret and a clock.
use crate::mark::mark;
use crate::sha1::sha1;

pub const STEP: u64 = 30;

pub fn code(secret: &[u8], step: u64) -> u32 {
    let mark = mark(sha1, secret, &step.to_be_bytes());
    let from = (mark[19] % 16) as usize;
    let four = [mark[from], mark[from + 1], mark[from + 2], mark[from + 3]];
    let number = u32::from_be_bytes(four) % 0x8000_0000;
    number % 1_000_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_examples() {
        let secret = b"12345678901234567890";
        let times = [
            (59, 287082),
            (1111111109, 81804),
            (1111111111, 50471),
            (1234567890, 5924),
            (2000000000, 279037),
            (20000000000, 353130),
        ];
        for (time, want) in times {
            assert_eq!(code(secret, time / STEP), want);
        }
    }
}
