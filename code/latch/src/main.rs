//! `latch`: a small login page with a second lock.
#![allow(dead_code)] // some parts are waiting for a later chapter
mod backup;
mod code;
mod mark;
mod sha1;
mod signs;
mod square;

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
