# Two-Factor Authentication and Passkeys from Scratch in Rust: the code

This is the code for the book **Two-Factor Authentication and Passkeys from Scratch in Rust: Build the six-digit codes, the QR square, and the key that a fake page can't use**, by Shashank Mohan Jain.

The program is called **latch**. It is a login page with a second lock, for one small seed shop. It makes the six digits that authenticator apps show, draws the QR square, checks the codes and slows down guessing, hands out backup codes, and lets a browser log in with a passkey. The arithmetic for all of this is in the code.

latch uses only the Rust standard library. **It is for learning. Please don't guard a real page with it.** For that, take a library that many people have checked.

## Try it

You need git and Rust from [rustup](https://rustup.rs). The program was tested on macOS on an Apple M-series Mac, and the passkey pages with Chromium and its built-in test device.

```
git clone https://github.com/allthingssecurity/two-factor-authentication-from-scratch-in-rust.git
cd two-factor-authentication-from-scratch-in-rust/code
cargo run -q -- code GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ at 0
```

| Command | What you see |
|---|---|
| `mark "two tomatoes" with tomato` | a fingerprint with a secret in it |
| `code SECRET` | the six digits of this moment |
| `square SECRET` | a square for your authenticator app |
| `secret` | a new secret, picked by chance |
| `door` | an evening at a door that counts the wrong tries |
| `backup` | eight codes for the drawer |
| `answer 7391 seeds.example` | an answer that belongs to one address |
| `ring` | the nineteen places of a small ring |
| `ring sign 7 10 5` | a signature that you can work out by hand |
| `letter letter.txt` | has Clara signed this letter? |
| `passkey` | a page with two buttons, at `http://localhost:8017` |
| `shop` | the whole door, at `http://localhost:8017` |

`SECRET` is a word like `GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ`. That one is from the published examples, so use it only for trying things out.

## One tag for each chapter

`git checkout ch05` gives the code as it stands at the end of chapter 5.

| Tag | Chapter | What is new |
|---|---|---|
| `ch01` | Somebody knows the password | the program can say its name |
| `ch02` | A fingerprint with a secret | SHA-1 and the mark (HMAC) |
| `ch03` | Six digits and a clock | the codes (HOTP and TOTP) |
| `ch04` | A square that your phone can read | the QR square |
| `ch05` | Is the code good? | the door: once only, a small window, longer and longer waits |
| `ch06` | The lost phone | SHA-256 and backup codes |
| `ch07` | The page that only looks right | an answer with the address in it |
| `ch08` | A key with two halves | checking signatures (ECDSA on P-256) |
| `ch09` | The passkey | a tiny web server, and the checks for a passkey |
| `ch10` | The whole door | the slow password, the tickets and the shop |

The code has the MIT licence, see `LICENSE`.
