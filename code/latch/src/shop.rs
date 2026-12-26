//! The whole door: password, code, backup codes and passkeys.
use crate::backup::{Backup, chance};
use crate::door::{Answer, Door, Patience};
use crate::http::{Reply, Request, html, page};
use crate::passkey::Passkeys;
use crate::password::Password;
use crate::signs::{FOR_PEOPLE, write};
use crate::square::{address, square};
use crate::{hex, now};

struct Account {
    password: Password,
    tries: Patience,
    door: Door,
    /// Has the first code been right?
    ready: bool,
    backup: Backup,
}

#[derive(Default)]
pub struct Shop {
    clara: Option<Account>,
    passkeys: Passkeys,
    /// Visitors who have given the password, but no code yet.
    halfway: Vec<(String, u64)>,
    /// Visitors who are in.
    inside: Vec<(String, u64)>,
}

impl Shop {
    pub fn answer(&mut self, request: Request) -> Reply {
        let now = now();
        self.halfway.retain(|(_, until)| *until > now);
        self.inside.retain(|(_, until)| *until > now);
        let ticket = request.cookie.trim_start_matches("ticket=").to_string();
        let has = |list: &[(String, u64)]| list.iter().any(|t| t.0 == ticket);
        let halfway = has(&self.halfway);
        let inside = has(&self.inside);
        let field = |name| request.fields.get(name).map_or("", |v| v.as_str());

        match request.path.as_str() {
            "GET /" if inside => self.inside_page(),
            "GET /" if self.clara.as_ref().is_some_and(|c| c.ready) => {
                page(html(LOGIN))
            }
            "GET /" => page(html(BEGIN)),
            "POST /begin" => self.begin(field("password"), now),
            "POST /password" => self.password(field("password"), now),
            "POST /code" if halfway => self.code(field("code"), &ticket, now),
            "POST /question" => page(self.passkeys.question(now)),
            "POST /make" if inside => {
                match self.passkeys.make(&request.fields, now) {
                    Ok(()) => page("the shop keeps your passkey"),
                    Err(why) => page(why),
                }
            }
            "POST /use" => match self.passkeys.check(&request.fields, now) {
                Ok(()) => self.let_in("welcome, open the page again", now),
                Err(why) => page(why),
            },
            "POST /out" => {
                self.inside.retain(|(t, _)| *t != ticket);
                page(html(LOGIN))
            }
            _ => page(html("<p>Please <a href='/'>begin again</a>.</p>")),
        }
    }

    fn begin(&mut self, typed: &str, now: u64) -> Reply {
        if self.clara.as_ref().is_some_and(|c| c.ready) {
            return page(html("<p>Clara has a password already.</p>"));
        }
        if typed.chars().count() < 8 {
            return page(html("<p>Please take at least 8 letters.</p>"));
        }
        let secret = chance::<20>();
        let (_, backup) = Backup::new();
        let text = write(&secret, FOR_PEOPLE);
        let body = format!(
            "<p>Scan this with your phone, and type what it shows.</p>{}\
             <p>Or type this into the app: <code>{text}</code></p>{CODE}",
            picture(&address("clara", &text))
        );
        self.clara = Some(Account {
            password: Password::new(typed),
            tries: Patience::default(),
            door: Door::new(&secret),
            ready: false,
            backup,
        });
        ticket(&mut self.halfway, html(&body), now + 600)
    }

    fn password(&mut self, typed: &str, now: u64) -> Reply {
        let Some(clara) = &mut self.clara else {
            return page(html(BEGIN));
        };
        if let Some(left) = clara.tries.wait(now) {
            return page(html(&format!("<p>Please wait {left} seconds.</p>")));
        }
        if !clara.password.fits(typed) {
            clara.tries.wrong(now);
            return page(html(&format!("<p>That was wrong.</p>{LOGIN}")));
        }
        clara.tries.right();
        ticket(&mut self.halfway, html(CODE), now + 300)
    }

    fn code(&mut self, typed: &str, old: &str, now: u64) -> Reply {
        let Some(clara) = &mut self.clara else {
            return page(html(BEGIN));
        };
        let plain = typed.replace(' ', "");
        let good = if plain.len() == 6 {
            match clara.door.knock(plain.parse().unwrap_or(u32::MAX), now) {
                Answer::Wait(left) => {
                    let text = format!("<p>Please wait {left} seconds.</p>");
                    return page(html(&text));
                }
                answer => answer == Answer::Welcome,
            }
        } else {
            clara.ready && clara.backup.spend(typed)
        };
        if !good {
            return page(html(&format!("<p>That was wrong.</p>{CODE}")));
        }
        self.halfway.retain(|(t, _)| t != old);
        if clara.ready {
            return self.let_in(&html(IN), now);
        }
        clara.ready = true;
        let (codes, backup) = Backup::new();
        clara.backup = backup;
        let body = format!(
            "<p>Print these. Each opens the door once.</p><pre>{}</pre>{IN}",
            codes.join("\n")
        );
        self.let_in(&html(&body), now)
    }

    fn let_in(&mut self, text: &str, now: u64) -> Reply {
        ticket(&mut self.inside, text.to_string(), now + 3600)
    }

    fn inside_page(&self) -> Reply {
        let left = self.clara.as_ref().map_or(0, |c| c.backup.left());
        page(html(&format!(
            "<p>Welcome, Clara. You have {left} backup codes left.</p>\
             <button onclick='show(makePasskey)'>Make a passkey</button>\
             <form method=post action=/out><button>Leave</button></form>"
        )))
    }
}

/// A new ticket, written into the list and into the visitor's cookie.
fn ticket(list: &mut Vec<(String, u64)>, text: String, until: u64) -> Reply {
    let ticket = hex(&chance::<16>());
    list.push((ticket.clone(), until));
    Reply {
        page: text,
        cookie: Some(format!("ticket={ticket}")),
    }
}

const BEGIN: &str = "<p>Clara, choose a password.</p>
<form method=post action=/begin><input type=password name=password>
<button>Go on</button></form>";
const LOGIN: &str = "<form method=post action=/password>
<input type=password name=password><button>Go on</button></form>
<button onclick='show(usePasskey)'>Use a passkey</button>";
const CODE: &str = "<form method=post action=/code>
<input name=code autocomplete=one-time-code><button>Go on</button></form>";
const IN: &str = "<p><a href='/'>Go in</a></p>";

fn picture(text: &str) -> String {
    let mut out = String::from(
        "<svg width=270 viewBox='-4 -4 45 45' shape-rendering=crispEdges>",
    );
    for (y, row) in square(text).iter().enumerate() {
        for (x, _) in row.iter().enumerate().filter(|(_, dark)| **dark) {
            out += &format!("<rect x={x} y={y} width=1 height=1 />");
        }
    }
    out + "</svg>"
}
