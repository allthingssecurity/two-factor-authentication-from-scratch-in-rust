//! `latch`: a small login page with a second lock.
mod answer;
mod backup;
mod code;
mod door;
mod http;
mod mark;
mod number;
mod passkey;
mod password;
mod ring;
mod sha1;
mod sha256;
mod shop;
mod signs;
mod square;

use door::{Answer, Door};
use number::{from_bytes, small};
use ring::Ring;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    let two = |i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok();
    (0..text.len()).step_by(2).map(two).collect()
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
        ["ring"] => places(),
        ["ring", "sign", secret, once, print] => {
            sign(number(secret), number(once), number(print));
        }
        ["letter", file] => letter(file),
        ["passkey"] => passkey_page(),
        ["shop"] => {
            let mut shop = shop::Shop::default();
            stop_on(http::serve(|request| shop.answer(request)));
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

fn stop_on(result: std::io::Result<()>) {
    if let Err(error) = result {
        eprintln!("this didn't work: {error}");
        std::process::exit(1);
    }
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

fn show(point: ring::Point) -> String {
    point.map_or("the beginning".to_string(), |(x, y)| {
        format!("({}, {})", x[0], y[0])
    })
}

fn places() {
    let ring = Ring::small();
    for steps in 1..=19 {
        let place = ring.walk(&small(steps), ring.step);
        println!("{steps:2} steps: {}", show(place));
    }
}

fn sign(secret: u64, once: u64, print: u64) {
    let ring = Ring::small();
    let public = ring.walk(&small(secret), ring.step);
    let signed = ring.sign(secret, once, print);
    println!("public key: {}", show(public));
    println!("signature:  {} and {}", signed.0[0], signed.1[0]);
    for other in [print, print + 1, print + 2] {
        let fits = ring.check(public, &small(other), signed);
        println!("fingerprint {other}: {}", if fits { "fits" } else { "no" });
    }
}

fn letter(file: &str) {
    let read = |name: &str| {
        std::fs::read(format!("letter/{name}")).unwrap_or_else(|error| {
            eprintln!("letter/{name}: {error}");
            std::process::exit(1)
        })
    };
    let print = from_bytes(&sha256::sha256(&read(file)));
    let public = ring::public_key(&read("clara.pub")).flatten();
    let signed = ring::unpack(&read("letter.sig"));
    let fits = signed.is_some_and(|s| Ring::large().check(public, &print, s));
    println!("{}", if fits { "Clara signed this" } else { "no" });
}

/// Chapter 9: two buttons and nothing else.
fn passkey_page() {
    let mut passkeys = passkey::Passkeys::default();
    stop_on(http::serve(|request| {
        let now = now();
        let answer = match request.path.as_str() {
            "GET /" => return http::page(http::html(BUTTONS)),
            "POST /question" => return http::page(passkeys.question(now)),
            "POST /make" => passkeys.make(&request.fields, now),
            "POST /use" => passkeys.check(&request.fields, now),
            _ => Err("there is no such page"),
        };
        let said = answer.map_or_else(|why| why, |()| "good");
        println!("{}: {said}", request.path);
        http::page(said)
    }));
}

const BUTTONS: &str = "<button onclick='show(makePasskey)'>Make a passkey\
</button> <button onclick='show(usePasskey)'>Use it</button>";
