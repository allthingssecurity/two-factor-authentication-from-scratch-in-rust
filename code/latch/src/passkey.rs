//! Passkeys: what the shop asks, keeps and checks.
use crate::backup::chance;
use crate::http::ADDRESS;
use crate::number::from_bytes;
use crate::ring::{Point, Ring, public_key, unpack};
use crate::sha256::sha256;
use crate::signs::write;
use crate::{hex, unhex};
use std::collections::HashMap;

/// 64 signs, as browsers use them in a note.
const FOR_BROWSERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub struct Passkey {
    id: String,
    public: Point,
    used: u32,
}

#[derive(Default)]
pub struct Passkeys {
    questions: Vec<(Vec<u8>, u64)>,
    keys: Vec<Passkey>,
}

type Fields = HashMap<String, String>;
type Checked<T> = Result<T, &'static str>;

impl Passkeys {
    /// 32 bytes that have never been asked before.
    pub fn question(&mut self, now: u64) -> String {
        self.questions.retain(|(_, until)| *until > now);
        let question = chance::<32>().to_vec();
        let text = hex(&question);
        self.questions.push((question, now + 300));
        text
    }

    pub fn make(&mut self, fields: &Fields, now: u64) -> Checked<()> {
        let note = bytes(fields, "note")?;
        let device = bytes(fields, "device")?;
        self.check_note(&note, "webauthn.create", now)?;
        let used = check_device(&device)?;
        let file = bytes(fields, "key")?;
        let public = public_key(&file).ok_or("this is not a P-256 key")?;
        let id = fields.get("id").ok_or("a field is missing")?.clone();
        if self.keys.iter().any(|key| key.id == id) {
            return Err("we have this key already");
        }
        self.keys.push(Passkey { id, public, used });
        Ok(())
    }

    pub fn check(&mut self, fields: &Fields, now: u64) -> Checked<()> {
        let note = bytes(fields, "note")?;
        let device = bytes(fields, "device")?;
        let signature = bytes(fields, "signature")?;
        self.check_note(&note, "webauthn.get", now)?;
        let used = check_device(&device)?;
        let key = self
            .keys
            .iter_mut()
            .find(|key| Some(&key.id) == fields.get("id"))
            .ok_or("we don't know this key")?;
        let signed = [device, sha256(&note)].concat();
        let print = from_bytes(&sha256(&signed));
        let numbers = unpack(&signature).ok_or("this is not a signature")?;
        if !Ring::large().check(key.public, &print, numbers) {
            return Err("the signature doesn't fit");
        }
        if used <= key.used && (used, key.used) != (0, 0) {
            return Err("the key has counted backwards: is there a copy?");
        }
        key.used = used;
        Ok(())
    }

    /// The browser's note must hold our question and our address.
    fn check_note(&mut self, note: &[u8], kind: &str, now: u64) -> Checked<()> {
        let fits = |question: &[u8]| {
            let question = write(question, FOR_BROWSERS);
            let begin = format!(
                "{{\"type\":\"{kind}\",\"challenge\":\"{question}\",\
                 \"origin\":\"{ADDRESS}\""
            );
            let rest = note.strip_prefix(begin.as_bytes());
            rest.is_some_and(|rest| {
                rest == b"}" || rest.starts_with(b",\"crossOrigin\":false")
            })
        };
        let found = self
            .questions
            .iter()
            .position(|(question, until)| *until > now && fits(question))
            .ok_or("the note has a wrong question or a wrong address")?;
        // A question is used up by its answer.
        self.questions.remove(found);
        Ok(())
    }
}

/// Is the key meant for our name, and was Clara there?
fn check_device(device: &[u8]) -> Checked<u32> {
    let [name @ .., flags, a, b, c, d] =
        device.get(..37).ok_or("the device's answer is too short")?
    else {
        unreachable!()
    };
    if name != sha256(b"localhost") {
        return Err("the key was made for another name");
    }
    let (touched, unlocked) = (flags & 1 != 0, flags & 4 != 0);
    if !touched || !unlocked {
        return Err("nobody has unlocked the device");
    }
    Ok(u32::from_be_bytes([*a, *b, *c, *d]))
}

fn bytes(fields: &Fields, name: &str) -> Checked<Vec<u8>> {
    let text = fields.get(name).ok_or("something is missing")?;
    unhex(text).ok_or("something can't be read")
}

#[cfg(test)]
mod tests {
    use super::*;

    // One passkey, made and used once in a browser: question, key, note,
    // device, and then question, note, device, signature.
    const MADE: [&str; 4] = [
        "b8712f8b9a0b5caeda307152178c110bdf12756afe6f2079c308a54297af\
             5d7c",
        "3059301306072a8648ce3d020106082a8648ce3d030107034200044e1864\
             06bcb4273fcfdac4efa6d2604e2d4feaba458a8a62e5ae02913762c76c21\
             c41bbe71a7184e506d9b6b60dc556537d97713946e9e15a6a17727c18c7c\
             21",
        "7b2274797065223a22776562617574686e2e637265617465222c22636861\
             6c6c656e6765223a227548457669356f4c584b37614d4846534634775243\
             3938536457722d627942357777696c51706576585877222c226f72696769\
             6e223a22687474703a2f2f6c6f63616c686f73743a38303137222c226372\
             6f73734f726967696e223a66616c73657d",
        "49960de5880e8c687434170f6476605b8fe4aeb9a28632c7995cf3ba831d\
             97634500000001",
    ];
    const USED: [&str; 4] = [
        "d2bf8765ba67fa0d235e7952e8fca49da33264c4e1ea7b1fdaf90bb33c32\
             12af",
        "7b2274797065223a22776562617574686e2e676574222c226368616c6c65\
             6e6765223a2230722d485a62706e2d67306a586e6c533650796b6e614d79\
             5a4d5468366e736632766b4c737a7779457138222c226f726967696e223a\
             22687474703a2f2f6c6f63616c686f73743a38303137222c2263726f7373\
             4f726967696e223a66616c73657d",
        "49960de5880e8c687434170f6476605b8fe4aeb9a28632c7995cf3ba831d\
             97630500000002",
        "3044022051d603f347417a2f26f827efc480f44916820a5866056eda0c9c\
             b7ef88a4dd6802206be5cd8c5fdeef5c1e0c89ff0979a6080d2db17f8cde\
             d8f2c45b0c0c0f342c7f",
    ];

    fn fields(names: [&str; 3], values: &[&str]) -> Fields {
        let mut out: Fields = names
            .iter()
            .zip(values)
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .collect();
        out.insert("id".into(), "77".into());
        out
    }

    /// A shop that has just asked the second question.
    fn shop() -> Passkeys {
        let mut shop = Passkeys::default();
        shop.questions.push((unhex(MADE[0]).unwrap(), 100));
        let made = fields(["key", "note", "device"], &MADE[1..]);
        shop.make(&made, 1).unwrap();
        shop.questions.push((unhex(USED[0]).unwrap(), 100));
        shop
    }

    fn used() -> Fields {
        fields(["note", "device", "signature"], &USED[1..])
    }

    #[test]
    fn it_opens_once() {
        let mut shop = shop();
        assert_eq!(shop.check(&used(), 1), Ok(()));
        assert!(shop.check(&used(), 1).is_err());
    }

    #[test]
    fn an_old_question_is_no_good() {
        assert!(shop().check(&used(), 100).is_err());
    }

    #[test]
    fn each_change_is_noticed() {
        for name in ["note", "device", "signature", "id"] {
            let mut fields = used();
            let text = fields.get_mut(name).unwrap();
            let last = if text.ends_with('0') { "1" } else { "0" };
            text.replace_range(text.len() - 1.., last);
            assert!(shop().check(&fields, 1).is_err(), "{name}");
        }
    }

    #[test]
    fn a_missing_field_is_refused() {
        for name in ["note", "device", "signature", "id"] {
            let mut fields = used();
            fields.remove(name);
            assert!(shop().check(&fields, 1).is_err(), "{name}");
        }
    }

    #[test]
    fn another_address_is_noticed() {
        let mut fields = used();
        let note = unhex(&fields["note"]).unwrap();
        let note = String::from_utf8(note).unwrap();
        let note = note.replace("localhost:8017", "localhost:8018");
        fields.insert("note".into(), hex(note.as_bytes()));
        let said = shop().check(&fields, 1);
        assert_eq!(
            said,
            Err("the note has a wrong question or a wrong address")
        );
    }
}
