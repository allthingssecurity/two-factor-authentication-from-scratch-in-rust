//! `latch`: a small login page with a second lock.
#![allow(dead_code)] // some parts are waiting for a later chapter
mod answer;
mod backup;
mod code;
mod door;
mod mark;
mod sha1;
mod sha256;
mod signs;
mod square;

use door::{Answer, Door};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Seconds since the first of January 1970.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    match words[..] {
        [] => println!("latch {}", env!("CARGO_PKG_VERSION")),
        ["mark", text] => println!("{}", hex(&sha1::sha1(text.as_bytes()))),
        ["mark", text, "with", secret] => {
            let mark =
                mark::mark(sha1::sha1, secret.as_bytes(), text.as_bytes());
            println!("{}", hex(&mark));
        }
        ["code", secret] => show_code(secret, now()),
        ["code", secret, "at", time] => show_code(secret, number(time)),
        ["square", secret] => {
            let text = square::address("clara", secret);
            print!("{}", square::draw(&square::square(&text)));
            println!("{text}");
        }
        ["secret"] => {
            let secret = backup::chance::<20>();
            println!("{}", signs::write(&secret, signs::FOR_PEOPLE));
        }
        ["door"] => evening(),
        ["backup"] => {
            let (codes, mut backup) = backup::Backup::new();
            println!("{}", codes.join("\n"));
            for _ in 0..2 {
                let good = backup.spend(&codes[2]);
                println!("the third: {}", if good { "good" } else { "no" });
            }
            println!("{} are left", backup.left());
        }
        ["answer", question, address] => {
            println!("{}", answer::answer(b"tomato", question, address));
        }
        _ => {
            println!("I don't know this command. The chapters show how");
            println!("each one is written.");
        }
    }
}

fn number(word: &str) -> u64 {
    word.parse().unwrap_or_else(|_| {
        eprintln!("{word} is not a number");
        std::process::exit(1)
    })
}

fn secret_from(text: &str) -> Vec<u8> {
    signs::read(text).unwrap_or_else(|| {
        eprintln!("a secret has only the letters A to Z and 2 to 7");
        std::process::exit(1)
    })
}

fn show_code(secret: &str, time: u64) {
    let code = code::code(&secret_from(secret), time / code::STEP);
    let left = code::STEP - time % code::STEP;
    println!("{code:06}, good for {left} more seconds");
}

/// An evening at Clara's door, with a clock that we turn ourselves.
fn evening() {
    let secret = b"12345678901234567890";
    let eight = 1_800_000_000;
    let code_at = |time: u64| code::code(secret, time / code::STEP);
    let mut door = Door::new(secret);
    let early = code_at(eight - 90);
    let good = code_at(eight);
    let slow = code_at(eight + 60);
    let mut knock = |after: u64, who: &str, typed: u32| {
        let said = match door.knock(typed, eight + after) {
            Answer::Welcome => "welcome".to_string(),
            Answer::Wrong => "wrong".to_string(),
            Answer::Wait(left) => format!("wait {left} seconds"),
        };
        println!("{after:4}  {who:27}{typed:06}  {said}");
    };
    println!("time  what is typed              code    answer");
    knock(0, "a code from long ago", early);
    knock(5, "the right one", good);
    knock(9, "the same one again", good);
    knock(95, "from a phone that is slow", slow);
    for i in 0..5 {
        knock(100 + i, "somebody guesses", 111_111 * (i as u32 + 1));
    }
    knock(110, "and guesses again", 777_777);
    knock(135, "and again", 888_888);
    knock(140, "and again", 999_999);
}
