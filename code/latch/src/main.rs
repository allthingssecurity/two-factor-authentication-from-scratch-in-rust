//! `latch`: a small login page with a second lock.
#![allow(dead_code)] // some parts are waiting for a later chapter
mod mark;
mod sha1;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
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
        _ => {
            println!("I don't know this command. The chapters show how");
            println!("each one is written.");
        }
    }
}
