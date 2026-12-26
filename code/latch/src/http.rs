//! Just enough of a web server for one computer.
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

pub const ADDRESS: &str = "http://localhost:8017";

pub struct Request {
    pub path: String,
    pub fields: HashMap<String, String>,
    pub cookie: String,
}

pub struct Reply {
    pub page: String,
    pub cookie: Option<String>,
}

pub fn page(text: impl Into<String>) -> Reply {
    Reply {
        page: text.into(),
        cookie: None,
    }
}

/// A whole page around a piece of text.
pub fn html(body: &str) -> String {
    let script = include_str!("page.js");
    format!(
        "<!doctype html><meta charset=utf-8><title>Seeds</title>\
         <style>body {{ font: 20px serif; margin: 3em }}</style>\
         <h1>Clara's seeds</h1>{body}<p id=answer></p>\
         <script>{script}</script>"
    )
}

/// Answers one visitor after the other, for ever.
pub fn serve(mut answer: impl FnMut(Request) -> Reply) -> std::io::Result<()> {
    let door = TcpListener::bind("127.0.0.1:8017")?;
    println!("open {ADDRESS} in your browser, and stop with Ctrl and C");
    for visitor in door.incoming().flatten() {
        visitor.set_read_timeout(Some(Duration::from_secs(2)))?;
        // A visitor who goes away in the middle must not stop the shop.
        let _ = one_visit(visitor, &mut answer);
    }
    Ok(())
}

fn one_visit(
    mut visitor: TcpStream,
    answer: &mut impl FnMut(Request) -> Reply,
) -> std::io::Result<()> {
    let mut from = BufReader::new(visitor.try_clone()?.take(100_000));
    let mut line = String::new();
    from.read_line(&mut line)?;
    let path = line.split(' ').take(2).collect::<Vec<_>>().join(" ");
    let (mut length, mut cookie) = (0, String::new());
    loop {
        let mut line = String::new();
        from.read_line(&mut line)?;
        let Some((name, value)) = line.trim().split_once(": ") else {
            break;
        };
        match name.to_lowercase().as_str() {
            "content-length" => length = value.parse().unwrap_or(0),
            "cookie" => cookie = value.to_string(),
            _ => {}
        }
    }
    let mut body = vec![0; length.min(100_000)];
    from.read_exact(&mut body)?;
    let fields = read_fields(&String::from_utf8_lossy(&body));
    let reply = answer(Request {
        path,
        fields,
        cookie,
    });
    let cookie = reply.cookie.map_or(String::new(), |c| {
        format!("Set-Cookie: {c}; HttpOnly; SameSite=Strict; Path=/\r\n")
    });
    write!(
        visitor,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\
         Cache-Control: no-store\r\nContent-Length: {}\r\n{cookie}\
         Connection: close\r\n\r\n{}",
        reply.page.len(),
        reply.page
    )
}

/// `code=123&word=a+b%21` becomes two fields.
fn read_fields(body: &str) -> HashMap<String, String> {
    body.split('&')
        .filter_map(|field| field.split_once('='))
        .map(|(name, value)| (plain(name), plain(value)))
        .collect()
}

fn plain(text: &str) -> String {
    let bytes = text.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        let code = text
            .get(i + 1..i + 3)
            .and_then(|two| u8::from_str_radix(two, 16).ok());
        match (bytes[i], code) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 2;
            }
            (b'+', _) => out.push(b' '),
            (other, _) => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_read() {
        let fields = read_fields("code=123&word=a+b%21&empty=");
        assert_eq!(fields["code"], "123");
        assert_eq!(fields["word"], "a b!");
        assert_eq!(fields["empty"], "");
        assert_eq!(plain("100%"), "100%");
    }
}
