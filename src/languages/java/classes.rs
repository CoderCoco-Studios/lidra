//! Class files, and where Java keeps them: in jars, in folders, and in one big file for
//! Java's own.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

fn little(bytes: &[u8], at: usize, size: usize) -> usize {
    (0..size).rev().fold(0, |sum, place| sum << 8 | bytes.get(at + place).copied().unwrap_or_default() as usize)
}

fn part(file: &Mutex<File>, at: u64, size: usize) -> std::io::Result<Vec<u8>> {
    let mut file = file.lock().unwrap_or_else(|broken| broken.into_inner());
    let mut bytes = vec![0; size];
    file.seek(SeekFrom::Start(at))?;
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

// ---- Jars ----

/// A jar, which is a zip file.
pub struct Zip {
    path: PathBuf,
    file: Mutex<File>,
    /// The place of each file in it, how it is packed, and its size there.
    all: HashMap<String, (u64, usize, usize)>,
}

impl Zip {
    pub fn open(path: &Path) -> Result<Zip, String> {
        let cannot = |why: std::io::Error| format!("Lidra could not read {}: {why}", path.display());
        let broken = || format!("{} is no jar", path.display());
        let mut file = File::open(path).map_err(cannot)?;
        let size = file.seek(SeekFrom::End(0)).map_err(cannot)?;
        let file = Mutex::new(file);
        // The list of what is inside stands at the end, before a note of any length.
        let last = part(&file, size.saturating_sub(66000), size.min(66000) as usize).map_err(cannot)?;
        let end = (0..last.len().saturating_sub(21)).rev().find(|at| last[*at..].starts_with(b"PK\x05\x06")).ok_or_else(broken)?;
        let list = part(&file, little(&last, end + 16, 4) as u64, little(&last, end + 12, 4)).map_err(|_| broken())?;
        let (mut at, mut all) = (0, HashMap::new());
        while list.get(at..at + 46).is_some_and(|entry| entry.starts_with(b"PK\x01\x02")) {
            let name = little(&list, at + 28, 2);
            let text = String::from_utf8_lossy(list.get(at + 46..at + 46 + name).ok_or_else(broken)?).into_owned();
            all.insert(text, (little(&list, at + 42, 4) as u64, little(&list, at + 10, 2), little(&list, at + 20, 4)));
            at += 46 + name + little(&list, at + 30, 2) + little(&list, at + 32, 2);
        }
        Ok(Zip { path: path.into(), file, all })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.all.keys().map(String::as_str)
    }

    pub fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let broken = || format!("Lidra could not read {name} in {}", self.path.display());
        let (from, how, size) = *self.all.get(name).ok_or_else(broken)?;
        let head = part(&self.file, from, 30).map_err(|_| broken())?;
        let packed = part(&self.file, from + 30 + little(&head, 26, 2) as u64 + little(&head, 28, 2) as u64, size).map_err(|_| broken())?;
        match how {
            0 => Ok(packed),
            8 => unpacked(&packed).ok_or_else(broken),
            _ => Err(broken()),
        }
    }
}

/// Reads bits, the lowest of each byte first.
struct Bits<'b> {
    bytes: &'b [u8],
    at: usize,
}

impl Bits<'_> {
    fn one(&mut self) -> Option<usize> {
        let bit = self.bytes.get(self.at / 8)? >> (self.at % 8) & 1;
        self.at += 1;
        Some(bit.into())
    }

    fn many(&mut self, count: usize) -> Option<usize> {
        (0..count).try_fold(0, |sum, place| Some(sum | self.one()? << place))
    }

    fn code(&mut self, codes: &Codes) -> Option<usize> {
        let (mut code, mut first, mut at) = (0, 0, 0);
        for count in &codes.counts[1..] {
            code |= self.one()?;
            if code < first + count {
                return codes.signs.get(at + code - first).copied();
            }
            at += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

/// Codes of up to 15 bits: how many there are of each length, and what they stand for in
/// their order.
struct Codes {
    counts: [usize; 16],
    signs: Vec<usize>,
}

fn codes(lengths: &[usize]) -> Codes {
    let mut counts = [0; 16];
    lengths.iter().for_each(|length| counts[*length] += 1);
    counts[0] = 0;
    let signs = (1..16).flat_map(|wanted| lengths.iter().enumerate().filter(move |(_, length)| **length == wanted).map(|(sign, _)| sign)).collect();
    Codes { counts, signs }
}

/// Unpacks what a zip file has, as RFC 1951 says.
fn unpacked(bytes: &[u8]) -> Option<Vec<u8>> {
    const LENGTHS: [usize; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    const BACKS: [usize; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let mut bits = Bits { bytes, at: 0 };
    let mut made = Vec::with_capacity(bytes.len() * 3);
    loop {
        let last = bits.one()? == 1;
        let (letters, backs) = match bits.many(2)? {
            0 => {
                let at = bits.at.div_ceil(8);
                let size = little(bytes, at, 2);
                made.extend(bytes.get(at + 4..at + 4 + size)?);
                bits.at = (at + 4 + size) * 8;
                if last {
                    return Some(made);
                }
                continue;
            }
            1 => (codes(&[[8; 144].as_slice(), &[9; 112], &[7; 24], &[8; 8]].concat()), codes(&[5; 30])),
            2 => {
                let (letters, backs, count) = (bits.many(5)? + 257, bits.many(5)? + 1, bits.many(4)? + 4);
                let mut lengths = [0; 19];
                for place in &ORDER[..count] {
                    lengths[*place] = bits.many(3)?;
                }
                let how = codes(&lengths);
                let mut lengths: Vec<usize> = Vec::new();
                while lengths.len() < letters + backs {
                    let (length, times) = match bits.code(&how)? {
                        16 => (*lengths.last()?, bits.many(2)? + 3),
                        17 => (0, bits.many(3)? + 3),
                        18 => (0, bits.many(7)? + 11),
                        length => (length, 1),
                    };
                    lengths.extend(std::iter::repeat_n(length, times));
                }
                (codes(&lengths[..letters]), codes(&lengths[letters..]))
            }
            _ => return None,
        };
        loop {
            match bits.code(&letters)? {
                letter @ 0..=255 => made.push(letter as u8),
                256 => break,
                sign => {
                    let sign = sign - 257;
                    let more = if (8..28).contains(&sign) { (sign - 4) / 4 } else { 0 };
                    let size = LENGTHS.get(sign)? + bits.many(more)?;
                    let back = bits.code(&backs)?;
                    let back = BACKS.get(back)? + bits.many((back / 2).saturating_sub(1))?;
                    let from = made.len().checked_sub(back)?;
                    (from..from + size).for_each(|at| made.push(made[at]));
                }
            }
        }
        if last {
            return Some(made);
        }
    }
}

// ---- Java's own classes ----

/// The file `lib/modules`, where a JDK has all its classes.
pub struct Modules {
    file: Mutex<File>,
    /// The module of each package, and the place and size of each class.
    pub packages: HashMap<String, String>,
    all: HashMap<String, (u64, usize)>,
}

impl Modules {
    pub fn open(home: &Path) -> Result<Modules, String> {
        let path = home.join("lib").join("modules");
        let broken = |_| format!("Lidra could not read Java's own classes in {}", path.display());
        let file = Mutex::new(File::open(&path).map_err(broken)?);
        let head = part(&file, 0, 28).map_err(broken)?;
        if little(&head, 0, 4) != 0xCAFE_DADA {
            return Err(format!("{} has a form that Lidra does not know", path.display()));
        }
        // Two lists of whole numbers come first, then the places, and then the names.
        let (length, places, names) = (little(&head, 16, 4), little(&head, 20, 4), little(&head, 24, 4));
        let start = 28 + length * 8;
        let list = part(&file, 28 + length as u64 * 4, length * 4 + places + names).map_err(broken)?;
        let (offsets, rest) = list.split_at(length * 4);
        let (places, names) = rest.split_at(places);
        let word = |at: usize| String::from_utf8_lossy(names.get(at..).unwrap_or_default().split(|byte| *byte == 0).next().unwrap_or_default()).into_owned();
        let (mut all, mut packages) = (HashMap::new(), HashMap::new());
        for at in 0..length {
            // Each fact about a file is its kind and its length in a byte, and then a number.
            let (mut facts, mut place) = ([0; 8], little(offsets, at * 4, 4));
            while let Some(what) = places.get(place).copied().filter(|what| what >> 3 != 0) {
                let size = usize::from(what & 7) + 1;
                let number = places.get(place + 1..place + 1 + size).unwrap_or_default().iter().fold(0, |sum, byte| sum << 8 | usize::from(*byte));
                facts[usize::from(what >> 3) & 7] = number;
                place += 1 + size;
            }
            let [_, module, parent, base, end, offset, packed, size] = facts;
            if word(end) != "class" || packed != 0 {
                continue;
            }
            let (module, parent) = (word(module), word(parent));
            all.insert(format!("{parent}/{}", word(base)), ((start + rest.len() + offset) as u64, size));
            packages.insert(parent.replace('/', "."), module);
        }
        Ok(Modules { file, packages, all })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.all.keys().map(String::as_str)
    }

    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        let (at, size) = *self.all.get(name)?;
        part(&self.file, at, size).ok()
    }
}

// ---- Class files ----

/// A type as a class file has it.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// One of the letters that stand for `int`, `boolean` and so on.
    Plain(char),
    /// A class by its whole name, such as `java/util/Map$Entry`, and what it is of.
    Class(String, Vec<Kind>),
    /// A letter that stands for a type.
    Letter(String),
    Many(Box<Kind>),
}

#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub flags: u16,
    pub takes: Vec<Kind>,
    pub gives: Kind,
    /// The letters that each call says anew, each with what it has to be.
    pub letters: Vec<(String, Kind)>,
    /// The names of what it takes, where the file has them.
    pub names: Vec<String>,
    /// The marks on what it gives, by their last names.
    pub marks: Vec<String>,
    /// What it takes as the machine sees it, which tells it from others of its name.
    pub form: String,
}

#[derive(Debug, Clone, Default)]
pub struct Class {
    pub name: String,
    pub flags: u16,
    /// What it comes from, first the class and then the interfaces.
    pub above: Vec<Kind>,
    pub letters: Vec<(String, Kind)>,
    pub fields: Vec<Member>,
    pub functions: Vec<Member>,
    /// The parts of a Java `record`.
    pub parts: Option<Vec<(String, Kind)>>,
    /// The flags of the classes inside others, as those others have them.
    pub inside: Vec<(String, u16)>,
    /// What Kotlin's compiler wrote down about it, if it made the class.
    pub notes: Option<Notes>,
}

pub const PUBLIC: u16 = 1;
pub const STILL: u16 = 8;
pub const SPREADS: u16 = 0x80;
pub const MADE_UP: u16 = 0x1000;
pub const INTERFACE: u16 = 0x200;
pub const OPEN: u16 = 0x400;
pub const ENUM: u16 = 0x4000;

/// Kotlin's own notes about a class, as they are: see `kotlin.rs`.
#[derive(Debug, Clone, Default)]
pub struct Notes {
    /// What the class stands for, and the version of the notes.
    pub kind: usize,
    pub version: Vec<usize>,
    /// The notes themselves, a byte in each letter, and the texts that they name.
    pub first: Vec<Vec<u16>>,
    pub second: Vec<Vec<u16>>,
}

struct Reading<'b> {
    bytes: &'b [u8],
    at: usize,
    /// Where each thing in the list of constants starts.
    pool: Vec<usize>,
}

fn big(bytes: &[u8], at: usize, size: usize) -> usize {
    (0..size).fold(0, |sum, place| sum << 8 | bytes.get(at + place).copied().unwrap_or_default() as usize)
}

impl<'b> Reading<'b> {
    fn next(&mut self, size: usize) -> usize {
        self.at += size;
        big(self.bytes, self.at - size, size)
    }

    fn word(&self, number: usize) -> String {
        let Some(at) = self.pool.get(number).copied().filter(|at| *at > 0) else { return String::new() };
        String::from_utf8_lossy(self.bytes.get(at + 3..at + 3 + big(self.bytes, at + 1, 2)).unwrap_or_default()).into_owned()
    }

    /// A text in the list of constants, letter by letter, which can be any numbers.
    fn letters(&self, number: usize) -> Vec<u16> {
        let Some(at) = self.pool.get(number).copied().filter(|at| *at > 0) else { return vec![] };
        let bytes = self.bytes.get(at + 3..at + 3 + big(self.bytes, at + 1, 2)).unwrap_or_default();
        let (mut at, mut made) = (0, Vec::with_capacity(bytes.len()));
        while let Some(first) = bytes.get(at).copied().map(u16::from) {
            let more = |place: usize| u16::from(bytes.get(at + place).copied().unwrap_or_default() & 0x3F);
            let (size, letter) = match first {
                0..=0x7F => (1, first),
                0x80..=0xDF => (2, (first & 0x1F) << 6 | more(1)),
                _ => (3, (first & 0xF) << 12 | more(1) << 6 | more(2)),
            };
            made.push(letter);
            at += size;
        }
        made
    }

    /// The name of a class in the list of constants.
    fn class(&self, number: usize) -> String {
        self.pool.get(number).map_or(String::new(), |at| self.word(big(self.bytes, at + 1, 2)))
    }

    /// The facts that stand after a thing, by their names, each a part of the file.
    fn facts(&mut self) -> Vec<(String, Reading<'b>)> {
        let count = self.next(2);
        (0..count)
            .map(|_| {
                let (number, size) = (self.next(2), self.next(4));
                let inside = Reading { bytes: self.bytes, at: self.at, pool: self.pool.clone() };
                self.at += size;
                (self.word(number), inside)
            })
            .collect()
    }

    /// Steps over one mark, and gives its name.
    fn mark(&mut self) -> String {
        let number = self.next(2);
        for _ in 0..self.next(2) {
            self.at += 2;
            self.mark_value();
        }
        let whole = self.word(number);
        whole.trim_end_matches(';').rsplit(['/', '$']).next().unwrap_or_default().into()
    }

    /// Reads the marks on a class for the one with Kotlin's notes.
    fn notes(&mut self) -> Option<Notes> {
        for _ in 0..self.next(2) {
            let from = self.at;
            let number = self.next(2);
            if self.word(number) != "Lkotlin/Metadata;" {
                self.at = from;
                self.mark();
                continue;
            }
            let mut notes = Notes::default();
            for _ in 0..self.next(2) {
                let name = self.next(2);
                let name = self.word(name);
                let from = self.at;
                self.mark_value();
                let end = std::mem::replace(&mut self.at, from);
                let count = if self.next(1) as u8 == b'[' { self.next(2) } else { 0 };
                // Each value in a list has its kind before it.
                let all: Vec<usize> = if count == 0 { vec![self.next(2)] } else { (0..count).map(|_| self.next(3) & 0xFFFF).collect() };
                let whole = |number: &usize| self.pool.get(*number).map_or(0, |at| big(self.bytes, at + 1, 4));
                match name.as_str() {
                    "k" => notes.kind = whole(&all[0]),
                    "mv" => notes.version = all.iter().map(whole).collect(),
                    "d1" => notes.first = all.iter().map(|number| self.letters(*number)).collect(),
                    "d2" => notes.second = all.iter().map(|number| self.letters(*number)).collect(),
                    _ => {}
                }
                self.at = end;
            }
            return Some(notes);
        }
        None
    }

    fn mark_value(&mut self) {
        match self.next(1) as u8 {
            b'e' => self.at += 4,
            b'@' => drop(self.mark()),
            b'[' => (0..self.next(2)).for_each(|_| self.mark_value()),
            _ => self.at += 2,
        }
    }

    /// Steps over one mark on a type. Gives its name if it is on the whole result.
    fn type_mark(&mut self) -> Option<String> {
        let on = self.next(1);
        match on {
            0x00 | 0x01 | 0x16 => self.at += 1,
            0x10 | 0x11 | 0x12 | 0x17 => self.at += 2,
            _ => {}
        }
        let deep = self.next(1);
        self.at += deep * 2;
        let name = self.mark();
        ((on == 0x13 || on == 0x14) && deep == 0).then_some(name)
    }

    fn member(&mut self) -> Member {
        let (flags, name, form) = (self.next(2) as u16, self.next(2), self.next(2));
        let (name, form) = (self.word(name), self.word(form));
        let mut whole = form.clone();
        let (mut names, mut marks) = (Vec::new(), Vec::new());
        for (fact, mut inside) in self.facts() {
            match fact.as_str() {
                "Signature" => {
                    let number = inside.next(2);
                    whole = inside.word(number);
                }
                "MethodParameters" => {
                    let count = inside.next(1);
                    names = (0..count).filter_map(|_| {
                        let (number, flags) = (inside.next(2), inside.next(2));
                        // What the compiler adds is nobody's to give.
                        (flags & 0x9000 == 0).then(|| inside.word(number))
                    }).collect();
                }
                "Code" if names.is_empty() => names = inside.names_in_code(flags & STILL != 0, &form),
                "RuntimeVisibleAnnotations" | "RuntimeInvisibleAnnotations" => {
                    let count = inside.next(2);
                    marks.extend((0..count).map(|_| inside.mark()));
                }
                "RuntimeVisibleTypeAnnotations" | "RuntimeInvisibleTypeAnnotations" => {
                    let count = inside.next(2);
                    marks.extend((0..count).filter_map(|_| inside.type_mark()));
                }
                _ => {}
            }
        }
        if names.iter().any(String::is_empty) {
            names.clear();
        }
        let mut read = Words { text: whole.as_bytes(), at: 0 };
        let letters = read.letters();
        let (takes, gives) = if read.eat(b'(') {
            let mut takes = Vec::new();
            while !read.eat(b')') {
                takes.push(read.kind());
            }
            (takes, read.kind())
        } else {
            (vec![], read.kind())
        };
        Member { name, flags, takes, gives, letters, names, marks, form }
    }

    /// The names of the parameters, which the code has where it was compiled to be looked
    /// into: each stands in the place where the machine keeps it.
    fn names_in_code(&mut self, still: bool, form: &str) -> Vec<String> {
        self.at += 4;
        let size = self.next(4);
        self.at += size;
        let caught = self.next(2);
        self.at += caught * 8;
        let mut places: HashMap<usize, String> = HashMap::new();
        for (fact, mut inside) in self.facts() {
            if fact != "LocalVariableTable" {
                continue;
            }
            for _ in 0..inside.next(2) {
                let (start, _, name, _, place) = (inside.next(2), inside.next(2), inside.next(2), inside.next(2), inside.next(2));
                if start == 0 {
                    places.insert(place, inside.word(name));
                }
            }
        }
        let mut read = Words { text: form.as_bytes(), at: 1 };
        let (mut place, mut names) = (usize::from(!still), Vec::new());
        while !read.eat(b')') {
            let kind = read.kind();
            names.push(places.get(&place).cloned().unwrap_or_default());
            place += if matches!(kind, Kind::Plain('J' | 'D')) { 2 } else { 1 };
        }
        names
    }
}

/// Reads the types in a text such as `(ILjava/lang/String;)V`.
struct Words<'t> {
    text: &'t [u8],
    at: usize,
}

impl Words<'_> {
    fn eat(&mut self, sign: u8) -> bool {
        // An end where none should be ends everything.
        let found = self.text.get(self.at).is_none_or(|known| *known == sign);
        self.at += usize::from(found);
        found
    }

    fn until(&mut self, ends: &[u8]) -> String {
        let from = self.at.min(self.text.len());
        while self.text.get(self.at).is_some_and(|letter| !ends.contains(letter)) {
            self.at += 1;
        }
        String::from_utf8_lossy(&self.text[from..self.at.min(self.text.len())]).into_owned()
    }

    fn letters(&mut self) -> Vec<(String, Kind)> {
        let mut all = Vec::new();
        if self.text.get(self.at) != Some(&b'<') {
            return all;
        }
        self.at += 1;
        while !self.eat(b'>') {
            let name = self.until(b":");
            let mut above = None;
            while self.text.get(self.at) == Some(&b':') {
                self.at += 1;
                if !matches!(self.text.get(self.at), Some(b':' | b'>')) {
                    let kind = self.kind();
                    above = above.or(Some(kind));
                }
            }
            all.push((name, above.unwrap_or(Kind::Class("java/lang/Object".into(), vec![]))));
        }
        all
    }

    fn kind(&mut self) -> Kind {
        let sign = self.text.get(self.at).copied().unwrap_or(b'V');
        self.at += 1;
        match sign {
            b'[' => Kind::Many(self.kind().into()),
            b'T' => {
                let name = self.until(b";");
                self.at += 1;
                Kind::Letter(name)
            }
            b'L' => {
                let (mut name, mut inside) = (self.until(b"<;."), Vec::new());
                loop {
                    if self.text.get(self.at) == Some(&b'<') {
                        self.at += 1;
                        inside.clear();
                        while !self.eat(b'>') {
                            inside.push(match self.text.get(self.at) {
                                Some(b'*') => {
                                    self.at += 1;
                                    Kind::Class("java/lang/Object".into(), vec![])
                                }
                                Some(b'+' | b'-') => {
                                    self.at += 1;
                                    self.kind()
                                }
                                _ => self.kind(),
                            });
                        }
                    }
                    if self.text.get(self.at) != Some(&b'.') {
                        break;
                    }
                    self.at += 1;
                    inside.clear();
                    name = format!("{name}${}", self.until(b"<;."));
                }
                self.at += 1;
                Kind::Class(name, inside)
            }
            plain => Kind::Plain(plain.into()),
        }
    }
}

/// Reads a class file, or nothing if it is none.
// @spec JAVA-001
pub fn class(bytes: &[u8]) -> Option<Class> {
    if !bytes.starts_with(&[0xCA, 0xFE, 0xBA, 0xBE]) {
        return None;
    }
    let mut read = Reading { bytes, at: 8, pool: vec![0] };
    let count = read.next(2);
    while read.pool.len() < count {
        read.pool.push(read.at);
        let kind = *bytes.get(read.at)?;
        read.at += match kind {
            1 => 3 + big(bytes, read.at + 1, 2),
            7 | 8 | 16 | 19 | 20 => 3,
            15 => 4,
            5 | 6 => {
                read.pool.push(0);
                9
            }
            _ => 5,
        };
    }
    let mut made = Class { flags: read.next(2) as u16, ..Class::default() };
    let own = read.next(2);
    made.name = read.class(own);
    let above = read.next(2);
    let mut names = vec![read.class(above)];
    for _ in 0..read.next(2) {
        let number = read.next(2);
        names.push(read.class(number));
    }
    made.above = names.into_iter().filter(|name| !name.is_empty()).map(|name| Kind::Class(name, vec![])).collect();
    made.fields = (0..read.next(2)).map(|_| read.member()).collect();
    made.functions = (0..read.next(2)).map(|_| read.member()).collect();
    for (fact, mut inside) in read.facts() {
        match fact.as_str() {
            "Signature" => {
                let number = inside.next(2);
                let text = inside.word(number);
                let mut words = Words { text: text.as_bytes(), at: 0 };
                made.letters = words.letters();
                made.above = std::iter::from_fn(|| (words.at < words.text.len()).then(|| words.kind())).collect();
            }
            "RuntimeVisibleAnnotations" => made.notes = inside.notes(),
            "Record" => {
                let count = inside.next(2);
                made.parts = Some((0..count).map(|_| {
                    let (name, form) = (inside.next(2), inside.next(2));
                    let (name, mut form) = (inside.word(name), inside.word(form));
                    for (fact, mut more) in inside.facts() {
                        if fact == "Signature" {
                            let number = more.next(2);
                            form = more.word(number);
                        }
                    }
                    (name, Words { text: form.as_bytes(), at: 0 }.kind())
                }).collect());
            }
            "InnerClasses" => {
                let count = inside.next(2);
                made.inside = (0..count).map(|_| {
                    let (name, _, _, flags) = (inside.next(2), inside.next(2), inside.next(2), inside.next(2));
                    (inside.class(name), flags as u16)
                }).collect();
            }
            _ => {}
        }
    }
    Some(made)
}

/// The class files in a folder, by their names.
pub fn in_folder(folder: &Path) -> Vec<(String, PathBuf)> {
    let (mut found, mut left) = (Vec::new(), vec![folder.to_path_buf()]);
    while let Some(place) = left.pop() {
        for path in fs::read_dir(place).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                left.push(path);
            } else if path.extension().is_some_and(|end| end == "class") {
                let name = path.with_extension("").strip_prefix(folder).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                found.push((name, path));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec JAVA-001
    #[test]
    fn types_are_read_as_java_writes_them() {
        let mut words = Words { text: b"<T:Ljava/lang/Object;>(I[TT;Ljava/util/Map<Ljava/lang/String;+La/B$C;>.Entry<*>;)V", at: 0 };
        assert_eq!(words.letters(), [("T".to_string(), Kind::Class("java/lang/Object".into(), vec![]))]);
        assert!(words.eat(b'('));
        assert_eq!(words.kind(), Kind::Plain('I'));
        assert_eq!(words.kind(), Kind::Many(Kind::Letter("T".into()).into()));
        assert_eq!(words.kind(), Kind::Class("java/util/Map$Entry".into(), vec![Kind::Class("java/lang/Object".into(), vec![])]));
        assert!(words.eat(b')'));
        assert_eq!(words.kind(), Kind::Plain('V'));
    }

    // @spec JAVA-001
    #[test]
    fn what_is_packed_is_unpacked() {
        // Python's zlib made these, with codes of its own and with the common ones.
        assert_eq!(unpacked(&[0x4b, 0x4c, 0x4a, 0x4e, 0x84, 0x21, 0x00]).as_deref(), Some(&b"abcabcabcabc"[..]));
        assert_eq!(unpacked(&[1, 3, 0, 252, 255, b'a', b'b', b'c']).as_deref(), Some(&b"abc"[..]));
        assert_eq!(unpacked(&[0x4b]), None);
    }
}
