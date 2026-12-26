//! Points in a ring, and signatures made with them (ECDSA).
use crate::number::*;

/// A place in the ring. `None` is the place where the walk begins.
pub type Point = Option<(Number, Number)>;

pub struct Ring {
    /// The points have coordinates on a clock with this many hours.
    pub hours: Number,
    /// One number in the rule for the curve.
    pub bend: Number,
    /// One step of the walk.
    pub step: Point,
    /// After so many steps we are back at the beginning.
    pub length: Number,
}

impl Ring {
    /// 19 places: small enough for paper.
    pub fn small() -> Ring {
        Ring {
            hours: small(17),
            bend: small(2),
            step: Some((small(5), small(1))),
            length: small(19),
        }
    }

    /// P-256, the ring that passkeys use.
    pub fn large() -> Ring {
        let hours = [u64::MAX, 0xffff_ffff, 0, 0xffff_ffff_0000_0001];
        let x = [
            0xf4a13945d898c296,
            0x77037d812deb33a0,
            0xf8bce6e563a440f2,
            0x6b17d1f2e12c4247,
        ];
        let y = [
            0xcbb6406837bf51f5,
            0x2bce33576b315ece,
            0x8ee7eb4a7c0f9e16,
            0x4fe342e2fe1a7f9b,
        ];
        Ring {
            hours,
            bend: take(&hours, &small(3)),
            step: Some((x, y)),
            length: [
                0xf3b9cac2fc632551,
                0xbce6faada7179e84,
                u64::MAX,
                0xffff_ffff_0000_0000,
            ],
        }
    }

    /// Walk to `a`, and from there as far as from the beginning to `b`.
    pub fn join(&self, a: Point, b: Point) -> Point {
        let (Some((ax, ay)), Some((bx, by))) = (a, b) else {
            return a.or(b);
        };
        let hours = &self.hours;
        let slope = if ax != bx {
            let up = minus(&by, &ay, hours);
            let along = minus(&bx, &ax, hours);
            divide(&up, &along, hours)
        } else if ay == by && ay != ZERO {
            let xx = times(&ax, &ax, hours);
            let three = plus(&xx, &plus(&xx, &xx, hours), hours);
            let up = plus(&three, &self.bend, hours);
            divide(&up, &plus(&ay, &ay, hours), hours)
        } else {
            return None;
        };
        let both = plus(&ax, &bx, hours);
        let x = minus(&times(&slope, &slope, hours), &both, hours);
        let down = times(&slope, &minus(&ax, &x, hours), hours);
        Some((x, minus(&down, &ay, hours)))
    }

    /// The place after `steps` steps, each as long as `one`.
    pub fn walk(&self, steps: &Number, one: Point) -> Point {
        let mut at = None;
        for bit in bits(steps) {
            at = self.join(at, at);
            if bit {
                at = self.join(at, one);
            }
        }
        at
    }

    /// Only for the small ring. Real keys belong into a device.
    pub fn sign(&self, secret: u64, once: u64, print: u64) -> (Number, Number) {
        let place = self.walk(&small(once), self.step);
        let r = self.left_over(place);
        let mixed = times(&r, &small(secret), &self.length);
        let sum = plus(&small(print), &mixed, &self.length);
        (r, divide(&sum, &small(once), &self.length))
    }

    pub fn check(
        &self,
        public: Point,
        print: &Number,
        (r, s): (Number, Number),
    ) -> bool {
        let good = |n: &Number| *n != ZERO && less(n, &self.length);
        if !good(&r) || !good(&s) || !self.holds(public) {
            return false;
        }
        let first = divide(print, &s, &self.length);
        let second = divide(&r, &s, &self.length);
        let place =
            self.join(self.walk(&first, self.step), self.walk(&second, public));
        place.is_some() && self.left_over(place) == r
    }

    /// How far across the place lies, on the clock of the ring's length.
    fn left_over(&self, place: Point) -> Number {
        let across = place.map_or(ZERO, |(x, _)| x);
        if less(&across, &self.length) {
            across
        } else {
            take(&across, &self.length)
        }
    }

    /// Is this one of the places in the ring?
    fn holds(&self, point: Point) -> bool {
        let Some((x, y)) = point else { return false };
        if !less(&x, &self.hours) || !less(&y, &self.hours) {
            return false;
        }
        // y² - x³ - bend·x is the same number for every place.
        let rest = |x: &Number, y: &Number| {
            let hours = &self.hours;
            let xx = plus(&times(x, x, hours), &self.bend, hours);
            minus(&times(y, y, hours), &times(&xx, x, hours), hours)
        };
        let (sx, sy) = self.step.unwrap();
        rest(&x, &y) == rest(&sx, &sy)
    }
}

/// The two numbers inside a signature, as it comes in a file.
pub fn unpack(signature: &[u8]) -> Option<(Number, Number)> {
    let [0x30, length, rest @ ..] = signature else {
        return None;
    };
    let (r, rest) = one(rest)?;
    let (s, end) = one(rest)?;
    let whole = *length as usize + 2 == signature.len() && end.is_empty();
    whole.then_some((r, s))
}

fn one(bytes: &[u8]) -> Option<(Number, &[u8])> {
    let [0x02, length, rest @ ..] = bytes else {
        return None;
    };
    let (number, rest) = rest.split_at_checked(*length as usize)?;
    let mut full = [0; 32];
    // A 0 may stand in front, so that the number isn't taken as negative.
    let number = number.strip_prefix(&[0]).unwrap_or(number);
    let from = 32_usize.checked_sub(number.len())?;
    full[from..].copy_from_slice(number);
    Some((from_bytes(&full), rest))
}

/// A public key as browsers and OpenSSL write it: x and y stand at the end.
pub fn public_key(file: &[u8]) -> Option<Point> {
    let before = file.len().checked_sub(65)?;
    if file.len() != 91 || file[before] != 4 {
        return None;
    }
    let (x, y) = file[before + 1..].split_at(32);
    Some(Some((from_bytes(x), from_bytes(y))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sha256::sha256;

    #[test]
    fn nineteen_steps_lead_back() {
        let ring = Ring::small();
        assert_eq!(ring.walk(&small(19), ring.step), None);
        assert_eq!(ring.walk(&small(20), ring.step), ring.step);
    }

    #[test]
    fn small_signatures_fit_only_their_own_print() {
        let ring = Ring::small();
        let public = ring.walk(&small(7), ring.step);
        let signed = ring.sign(7, 10, 5);
        let fitting: Vec<u64> = (0..19)
            .filter(|p| ring.check(public, &small(*p), signed))
            .collect();
        assert!(fitting.contains(&5) && fitting.len() <= 2, "{fitting:?}");
    }

    #[test]
    fn the_published_example() {
        let read = |text: &str| {
            let bytes: Vec<u8> = (0..64)
                .step_by(2)
                .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
                .collect();
            from_bytes(&bytes)
        };
        let public = Some((
            read(
                "60fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6",
            ),
            read(
                "7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299",
            ),
        ));
        let signed = (
            read(
                "efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716",
            ),
            read(
                "f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8",
            ),
        );
        let ring = Ring::large();
        let print = from_bytes(&sha256(b"sample"));
        assert!(ring.check(public, &print, signed));
        let other = from_bytes(&sha256(b"samples"));
        assert!(!ring.check(public, &other, signed));
    }
}
