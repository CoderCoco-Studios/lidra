//! JSON as the tool itself reads and writes it, for programs that speak it.

/// A value in JSON. A number stays as it was written, and fields keep their order.
#[derive(Debug, Clone, PartialEq)]
pub enum Data {
    Null,
    Flag(bool),
    Number(String),
    Words(String),
    Items(Vec<Data>),
    Fields(Vec<(String, Data)>),
}

/// How deep values may be inside each other.
const DEEPEST: usize = 200;

impl Data {
    pub fn words(text: impl Into<String>) -> Data {
        Data::Words(text.into())
    }

    pub fn fields<const N: usize>(fields: [(&str, Data); N]) -> Data {
        Data::Fields(fields.into_iter().map(|(name, value)| (name.to_string(), value)).collect())
    }

    /// The field of this name, if there is one.
    pub fn get(&self, name: &str) -> Option<&Data> {
        let Data::Fields(fields) = self else { return None };
        fields.iter().rev().find(|(known, _)| known == name).map(|(_, value)| value)
    }

    pub fn text(&self) -> Option<&str> {
        if let Data::Words(text) = self { Some(text) } else { None }
    }

    /// The value on one line.
    pub fn write(&self) -> String {
        let mut to = String::new();
        self.put(&mut to);
        to
    }

    fn put(&self, to: &mut String) {
        match self {
            Data::Null => *to += "null",
            Data::Flag(on) => *to += if *on { "true" } else { "false" },
            Data::Number(digits) => *to += digits,
            Data::Words(text) => quote(text, to),
            Data::Items(items) => {
                to.push('[');
                for (at, item) in items.iter().enumerate() {
                    *to += if at > 0 { "," } else { "" };
                    item.put(to);
                }
                to.push(']');
            }
            Data::Fields(fields) => {
                to.push('{');
                for (at, (name, value)) in fields.iter().enumerate() {
                    *to += if at > 0 { "," } else { "" };
                    quote(name, to);
                    to.push(':');
                    value.put(to);
                }
                to.push('}');
            }
        }
    }

    /// Reads one value, and nothing if the text is anything else.
    pub fn read(text: &str) -> Option<Data> {
        let mut reader = Reader { text, at: 0 };
        let value = reader.value(0)?;
        reader.space();
        (reader.at == text.len()).then_some(value)
    }
}

fn quote(text: &str, to: &mut String) {
    to.push('"');
    for letter in text.chars() {
        match letter {
            '"' => *to += "\\\"",
            '\\' => *to += "\\\\",
            '\n' => *to += "\\n",
            '\r' => *to += "\\r",
            '\t' => *to += "\\t",
            letter if letter < ' ' => *to += &format!("\\u{:04x}", letter as u32),
            letter => to.push(letter),
        }
    }
    to.push('"');
}

struct Reader<'t> {
    text: &'t str,
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
    }

    fn eat(&mut self, sign: &str) -> bool {
        self.space();
        let there = self.text[self.at..].starts_with(sign);
        self.at += if there { sign.len() } else { 0 };
        there
    }

    fn value(&mut self, deep: usize) -> Option<Data> {
        if deep > DEEPEST {
            return None;
        }
        self.space();
        match self.peek()? {
            b'"' => self.quoted().map(Data::Words),
            b'{' => {
                self.at += 1;
                let mut fields = Vec::new();
                while !self.eat("}") {
                    if !fields.is_empty() && !self.eat(",") {
                        return None;
                    }
                    self.space();
                    let name = self.quoted()?;
                    if !self.eat(":") {
                        return None;
                    }
                    fields.push((name, self.value(deep + 1)?));
                }
                Some(Data::Fields(fields))
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                while !self.eat("]") {
                    if !items.is_empty() && !self.eat(",") {
                        return None;
                    }
                    items.push(self.value(deep + 1)?);
                }
                Some(Data::Items(items))
            }
            b'-' | b'0'..=b'9' => self.number(),
            _ if self.eat("null") => Some(Data::Null),
            _ if self.eat("true") => Some(Data::Flag(true)),
            _ if self.eat("false") => Some(Data::Flag(false)),
            _ => None,
        }
    }

    fn digits(&mut self) -> Option<()> {
        let start = self.at;
        while self.peek().is_some_and(|digit| digit.is_ascii_digit()) {
            self.at += 1;
        }
        (self.at > start).then_some(())
    }

    fn number(&mut self) -> Option<Data> {
        let start = self.at;
        self.at += usize::from(self.peek() == Some(b'-'));
        let first = self.at;
        self.digits()?;
        if self.peek().is_some() && self.text.as_bytes()[first] == b'0' && self.at > first + 1 {
            return None;
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            self.at += usize::from(matches!(self.peek(), Some(b'+' | b'-')));
            self.digits()?;
        }
        Some(Data::Number(self.text[start..self.at].into()))
    }

    fn four(&mut self) -> Option<u32> {
        let digits = self.text.get(self.at..self.at + 4).filter(|digits| digits.bytes().all(|digit| digit.is_ascii_hexdigit()))?;
        self.at += 4;
        u32::from_str_radix(digits, 16).ok()
    }

    fn quoted(&mut self) -> Option<String> {
        if self.peek() != Some(b'"') {
            return None;
        }
        self.at += 1;
        let mut said = String::new();
        loop {
            let letter = self.text[self.at..].chars().next().filter(|letter| *letter >= ' ')?;
            self.at += letter.len_utf8();
            if letter == '"' {
                return Some(said);
            }
            if letter != '\\' {
                said.push(letter);
                continue;
            }
            let sign = self.peek()?;
            self.at += 1;
            said.push(match sign {
                b'"' | b'\\' | b'/' => sign as char,
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                b'b' => '\u{8}',
                b'f' => '\u{c}',
                b'u' => {
                    let first = self.four()?;
                    // Letters past the first 65,536 are written as two halves.
                    if (0xd800..0xdc00).contains(&first) && self.text[self.at..].starts_with("\\u") {
                        let start = self.at;
                        self.at += 2;
                        let second = self.four()?;
                        if (0xdc00..0xe000).contains(&second) {
                            char::from_u32(0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00))?
                        } else {
                            self.at = start;
                            char::REPLACEMENT_CHARACTER
                        }
                    } else {
                        char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER)
                    }
                }
                _ => return None,
            });
        }
    }
}
