//! What Kotlin's compiler says about its functions in `kotlin.Metadata`: what their
//! inputs are called, and which of them have a default. The form is that of protocol
//! buffers, as `metadata.proto` in Kotlin's source has it.

use super::classes::Notes;

/// The newest version of Kotlin's notes that Lidra knows the form of.
const NEWEST: usize = 2;
/// What stands before notes that have a byte in each letter.
const BYTES: u16 = 0;

/// A function or, without a name, a constructor.
#[derive(Debug, Clone, PartialEq)]
pub struct Noted {
    pub name: String,
    /// Its types as the machine sees them, where the notes say these.
    pub form: Option<String>,
    /// Whether it is called on something that is its first input for Java.
    pub on: bool,
    /// The name of each input, and whether it has a default.
    pub takes: Vec<(String, bool)>,
}

/// One part of a message: its number, and what it has.
enum Part<'b> {
    Number(usize),
    Bytes(&'b [u8]),
}

fn number(bytes: &mut &[u8]) -> Option<usize> {
    let mut made = 0;
    for at in 0..10 {
        let (first, rest) = bytes.split_first()?;
        *bytes = rest;
        made |= usize::from(first & 0x7F).checked_shl(at * 7).unwrap_or_default();
        if first & 0x80 == 0 {
            return Some(made);
        }
    }
    None
}

fn cut<'b>(bytes: &mut &'b [u8], size: usize) -> Option<&'b [u8]> {
    let (first, rest) = bytes.split_at_checked(size)?;
    *bytes = rest;
    Some(first)
}

/// The parts of a message, or nothing if it is none.
fn parts(mut bytes: &[u8]) -> Option<Vec<(usize, Part<'_>)>> {
    let mut all = Vec::new();
    while !bytes.is_empty() {
        let key = number(&mut bytes)?;
        let part = match key & 7 {
            0 => Part::Number(number(&mut bytes)?),
            1 => Part::Bytes(cut(&mut bytes, 8)?),
            2 => {
                let size = number(&mut bytes)?;
                Part::Bytes(cut(&mut bytes, size)?)
            }
            5 => Part::Bytes(cut(&mut bytes, 4)?),
            _ => return None,
        };
        all.push((key >> 3, part));
    }
    Some(all)
}

/// The texts that notes name by their place.
fn texts(table: &[u8], second: &[Vec<u16>]) -> Option<Vec<String>> {
    let mut all: Vec<String> = Vec::new();
    for (what, record) in parts(table)? {
        let (1, Part::Bytes(record)) = (what, record) else { continue };
        let (mut times, mut text, mut places) = (1, None, Vec::new());
        for (what, part) in parts(record)? {
            match (what, part) {
                (1, Part::Number(count)) => times = count,
                // One of the names that every program has, and none is the name of an input.
                (2, Part::Number(_)) => text = Some(String::new()),
                (6, Part::Bytes(bytes)) => text = Some(String::from_utf8_lossy(bytes).into_owned()),
                (4, Part::Number(place)) => places.push(place),
                (4, Part::Bytes(mut bytes)) => {
                    while !bytes.is_empty() {
                        places.push(number(&mut bytes)?);
                    }
                }
                _ => {}
            }
        }
        for _ in 0..times.min(second.len() + 1) {
            let whole = text.clone().unwrap_or_else(|| second.get(all.len()).map_or(String::new(), |letters| String::from_utf16_lossy(letters)));
            let part = if let [from, end] = places[..] { whole.get(from..end).map(str::to_string) } else { None };
            all.push(part.unwrap_or(whole));
        }
    }
    Some(all)
}

fn noted(bytes: &[u8], takes: usize, name: usize, texts: &[String]) -> Option<Noted> {
    let mut made = Noted { name: String::new(), form: None, on: false, takes: vec![] };
    let text = |at: usize| texts.get(at).cloned();
    for (what, part) in parts(bytes)? {
        match part {
            Part::Number(at) if what == name => made.name = text(at)?,
            Part::Bytes(input) if what == takes => {
                let (mut flags, mut called) = (0, None);
                for (what, part) in parts(input)? {
                    match (what, part) {
                        (1, Part::Number(number)) => flags = number,
                        (2, Part::Number(at)) => called = text(at),
                        _ => {}
                    }
                }
                made.takes.push((called?, flags & 2 != 0));
            }
            // What a function is called on, as a type or as the place of one.
            _ if name != 0 && (what == 5 || what == 8) => made.on = true,
            Part::Bytes(form) if what == 100 => {
                for (what, part) in parts(form)? {
                    match (what, part) {
                        (1, Part::Number(at)) if name != 0 => made.name = text(at)?,
                        (2, Part::Number(at)) => made.form = text(at),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    Some(made)
}

/// The classes that have the functions of a file, where these are split over several.
pub fn split(notes: &Notes) -> Vec<String> {
    if notes.kind == 4 { notes.first.iter().map(|name| String::from_utf16_lossy(name)).collect() } else { vec![] }
}

/// Reads what the notes say of functions and constructors, or nothing if they cannot be read.
// @spec JAVA-023, JAVA-024
pub fn read(notes: &Notes) -> Option<Vec<Noted>> {
    if !(1..=NEWEST).contains(notes.version.first()?) {
        return None;
    }
    // A class, or the functions of a file. What else there is has none that can be called.
    let (functions, makers) = match notes.kind {
        1 => (9, 8),
        2 | 5 => (3, 0),
        _ => return Some(vec![]),
    };
    let letters = notes.first.concat();
    let (&BYTES, letters) = letters.split_first()? else { return None };
    let bytes: Vec<u8> = letters.iter().map(|letter| *letter as u8).collect();
    let mut rest = &bytes[..];
    let size = number(&mut rest)?;
    let texts = texts(cut(&mut rest, size)?, &notes.second)?;
    let mut all = Vec::new();
    for (what, part) in parts(rest)? {
        match part {
            Part::Bytes(one) if what == functions => all.push(noted(one, 6, 2, &texts)?),
            Part::Bytes(one) if what == makers => all.push(noted(one, 2, 0, &texts)?),
            _ => {}
        }
    }
    Some(all)
}
