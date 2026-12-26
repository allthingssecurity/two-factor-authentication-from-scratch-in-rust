//! Large numbers on a clock face: after the last hour comes 0 again.

/// A number of up to 256 bits, in four pieces, the smallest piece first.
pub type Number = [u64; 4];

pub const ZERO: Number = [0; 4];

pub fn small(n: u64) -> Number {
    [n, 0, 0, 0]
}

/// From 32 bytes, the largest first.
pub fn from_bytes(bytes: &[u8]) -> Number {
    let mut out = ZERO;
    for (piece, b) in out.iter_mut().rev().zip(bytes.chunks_exact(8)) {
        *piece = b.iter().fold(0, |n, b| n << 8 | *b as u64);
    }
    out
}

pub fn less(a: &Number, b: &Number) -> bool {
    a.iter().rev().lt(b.iter().rev())
}

fn bit(a: &Number, i: usize) -> bool {
    a[i / 64] >> (i % 64) & 1 == 1
}

/// The bits of a number, the largest first.
pub fn bits(a: &Number) -> impl Iterator<Item = bool> {
    (0..256).rev().map(|i| bit(a, i))
}

pub fn take(a: &Number, b: &Number) -> Number {
    let (mut out, mut borrow) = (ZERO, false);
    for i in 0..4 {
        let (part, first) = a[i].overflowing_sub(b[i]);
        let (part, second) = part.overflowing_sub(borrow as u64);
        (out[i], borrow) = (part, first || second);
    }
    out
}

/// a + b, on a clock with `hours` hours.
pub fn plus(a: &Number, b: &Number, hours: &Number) -> Number {
    let (mut out, mut carry) = (ZERO, false);
    for i in 0..4 {
        let (part, first) = a[i].overflowing_add(b[i]);
        let (part, second) = part.overflowing_add(carry as u64);
        (out[i], carry) = (part, first || second);
    }
    if carry || !less(&out, hours) {
        out = take(&out, hours);
    }
    out
}

pub fn minus(a: &Number, b: &Number, hours: &Number) -> Number {
    plus(a, &take(hours, b), hours)
}

/// a × b: double and add, one bit of b after the other.
pub fn times(a: &Number, b: &Number, hours: &Number) -> Number {
    let mut out = ZERO;
    for bit in bits(b) {
        out = plus(&out, &out, hours);
        if bit {
            out = plus(&out, a, hours);
        }
    }
    out
}

/// a ÷ b, on a clock whose number of hours is prime.
pub fn divide(a: &Number, b: &Number, hours: &Number) -> Number {
    // b multiplied by itself hours - 2 times undoes one "times b".
    let mut undo = small(1);
    for bit in bits(&take(hours, &small(2))) {
        undo = times(&undo, &undo, hours);
        if bit {
            undo = times(&undo, b, hours);
        }
    }
    times(a, &undo, hours)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_a_clock_with_19_hours() {
        let hours = small(19);
        let (a, b) = (small(15), small(7));
        assert_eq!(plus(&a, &b, &hours), small(3));
        assert_eq!(minus(&b, &a, &hours), small(11));
        assert_eq!(times(&a, &b, &hours), small(10));
        assert_eq!(divide(&small(10), &b, &hours), a);
    }
}
