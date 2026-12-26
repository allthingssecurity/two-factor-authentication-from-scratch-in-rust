//! A QR code in one size: 37 by 37 fields, for up to 106 letters.

const SIZE: usize = 37;
const DATA: usize = 108;
const SPARE: usize = 26;

/// `None` is a field that nobody has filled yet.
type Fields = Vec<Vec<Option<bool>>>;

pub fn square(text: &str) -> Vec<Vec<bool>> {
    assert!(text.len() <= 106, "this text is too long for our square");
    let mut fields = vec![vec![None; SIZE]; SIZE];
    signposts(&mut fields);
    let mut bytes = packed(text);
    bytes.extend(spares(&bytes));
    snake(&mut fields, &bytes);
    let dark = |field: Option<bool>| field.unwrap_or(false);
    fields
        .into_iter()
        .map(|row| row.into_iter().map(dark).collect())
        .collect()
}

/// The text with its length in front, filled up to 108 bytes.
fn packed(text: &str) -> Vec<u8> {
    // 0100 means "plain bytes follow". Then comes the length.
    let mut bits = format!("0100{:08b}", text.len());
    for byte in text.bytes() {
        bits += &format!("{byte:08b}");
    }
    bits += "0000";
    let mut bytes: Vec<u8> = bits
        .as_bytes()
        .chunks(8)
        .map(|eight| eight.iter().fold(0, |n, b| n * 2 + (b - b'0')))
        .collect();
    for filler in [0xec, 0x11].into_iter().cycle() {
        if bytes.len() == DATA {
            break;
        }
        bytes.push(filler);
    }
    bytes
}

/// Times, in the arithmetic of QR codes: every answer fits into one byte.
fn times(a: u8, b: u8) -> u8 {
    let (mut a, mut out) = (a as u16, 0);
    for bit in 0..8 {
        if b >> bit & 1 == 1 {
            out ^= a;
        }
        a *= 2;
        if a > 255 {
            a ^= 0x11d;
        }
    }
    out as u8
}

/// 26 bytes that are worked out from the others, for the dirty spots.
fn spares(data: &[u8]) -> Vec<u8> {
    let mut rule = vec![1];
    let mut root = 1;
    for _ in 0..SPARE {
        let mut next = vec![0; rule.len() + 1];
        for (i, part) in rule.iter().enumerate() {
            next[i] ^= part;
            next[i + 1] ^= times(*part, root);
        }
        rule = next;
        root = times(root, 2);
    }
    let mut rest = data.to_vec();
    rest.resize(data.len() + SPARE, 0);
    for i in 0..data.len() {
        let first = rest[i];
        for (j, part) in rule.iter().enumerate() {
            rest[i + j] ^= times(*part, first);
        }
    }
    rest.split_off(data.len())
}

/// Everything that is the same in all our squares.
fn signposts(fields: &mut Fields) {
    // Three large eyes in the corners, each with a white border.
    for (top, left) in [(0, 0), (0, 30), (30, 0)] {
        for row in 0..9 {
            for column in 0..9 {
                let (y, x) = (top + row, left + column);
                if (1..=SIZE).contains(&y) && (1..=SIZE).contains(&x) {
                    let ring = row.abs_diff(4).max(column.abs_diff(4));
                    fields[y - 1][x - 1] = Some(ring != 2 && ring != 4);
                }
            }
        }
    }
    // One small eye near the fourth corner.
    for row in 0..5_usize {
        for column in 0..5_usize {
            let ring = row.abs_diff(2).max(column.abs_diff(2));
            fields[28 + row][28 + column] = Some(ring != 1);
        }
    }
    // Two dotted lines to count along.
    for i in 8..29 {
        fields[6][i] = Some(i % 2 == 0);
        fields[i][6] = Some(i % 2 == 0);
    }
    // A label, twice: few spares, and pattern number 0.
    let label = "111011111000100".bytes().map(|b| b == b'1');
    for (i, dark) in label.enumerate() {
        let (row, column) = match i {
            0..=5 => (8, i),
            6 => (8, 7),
            7 => (8, 8),
            8 => (7, 8),
            _ => (14 - i, 8),
        };
        fields[row][column] = Some(dark);
        if i < 7 {
            fields[36 - i][8] = Some(dark);
        } else {
            fields[8][22 + i] = Some(dark);
        }
    }
    fields[29][8] = Some(true);
}

/// Lays the bits into the free fields, two columns at a time, up and down.
fn snake(fields: &mut Fields, bytes: &[u8]) {
    let mut bits = bytes
        .iter()
        .flat_map(|byte| (0..8).rev().map(move |i| byte >> i & 1 == 1));
    let mut up = true;
    for right in [
        36, 34, 32, 30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 5, 3, 1,
    ] {
        for step in 0..SIZE {
            let row = if up { SIZE - 1 - step } else { step };
            for column in [right, right - 1] {
                if fields[row][column].is_none() {
                    let bit = bits.next().unwrap_or(false);
                    // The pattern: turn every second field over.
                    let turn = (row + column) % 2 == 0;
                    fields[row][column] = Some(bit != turn);
                }
            }
        }
        up = !up;
    }
}

/// For the terminal: two rows of fields in one line of text.
pub fn draw(square: &[Vec<bool>]) -> String {
    let dark = |row: usize, column: usize| {
        (4..41).contains(&row)
            && (4..41).contains(&column)
            && square[row - 4][column - 4]
    };
    let mut out = String::new();
    for row in (0..45).step_by(2) {
        // Black ink on white paper, whatever colours the terminal has.
        out += "\x1b[38;2;0;0;0;48;2;255;255;255m";
        for column in 0..45 {
            out.push(match (dark(row, column), dark(row + 1, column)) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        out += "\x1b[0m\n";
    }
    out
}

/// What the square says about a secret.
pub fn address(name: &str, secret: &str) -> String {
    format!("otpauth://totp/Seeds:{name}?secret={secret}&issuer=Seeds")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_stays_in_a_byte() {
        assert_eq!(times(3, 5), 15);
        assert_eq!(times(128, 2), 29);
    }

    #[test]
    fn dark_and_light_are_in_balance() {
        let square = square(&address("clara", "GEZDGNBVGY3TQOJQ"));
        let dark = square.iter().flatten().filter(|d| **d).count();
        assert!((500..870).contains(&dark), "{dark} of 1369");
    }
}
