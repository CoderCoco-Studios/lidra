//! What writes each type as JSON and reads it back.

use super::*;

/// What one of these functions does.
#[derive(Clone, Copy, PartialEq)]
pub enum Json {
    /// Puts a value after a text.
    Put,
    /// Takes a value from the front of a text.
    Take,
    /// A whole value to its text, and back.
    Write,
    Read,
    /// The same for a library in another language.
    Send,
    Receive,
    /// The same for one that has more kinds of value, such as Python with its sets and dates.
    SendRich,
    /// The same for Python, which finds big lists in the program's own memory.
    SendWide,
    /// Whether a type has big lists in it that Python may put where the program sees them.
    Wants,
    ReceiveRich,
    /// The same for the note of an app that is set aside, which any data comes back from.
    Note,
    NoteBack,
}

/// How a value for a library in another language is written, among the ways of `Names`.
/// Bytes, moments and numbers that JSON cannot hold are marked as what they are.
const CROSSING: usize = 3;
/// The same for an engine with more kinds of value, whose names are as Lidra writes them.
const RICH: usize = 4;
/// The same for Python, which can look at the program's big lists where they are.
const WIDE: usize = 5;

/// A field's name as a service may write it: as it is, `likeThis` and `like-this`,
/// and as a library's own code does, in JavaScript and then in Python.
// @spec JSON-020, IMP-010
fn spellings(name: &str) -> [String; 6] {
    let mut camel = String::new();
    for (at, part) in name.split('_').enumerate() {
        let mut letters = part.chars();
        match letters.next().filter(|_| at > 0) {
            Some(first) => camel.extend(first.to_uppercase().chain(letters)),
            None => camel += part,
        }
    }
    [name.to_string(), camel.clone(), name.replace('_', "-"), camel, name.to_string(), name.to_string()]
}

/// A call of a function of the runtime that adds letters to `to`.
fn say(to: impl Into<Code>, words: impl AsRef<[u8]>) -> Code {
    call!("text_say", to.into(), letters(words))
}

/// How the value is written: as for a library, tidied and so on.
fn how(part: &str) -> Code {
    name("how").through(part)
}

fn names_over(most: i32) -> Code {
    how("names").by(By::AtLeast, most)
}

fn add(value: Code) -> Line {
    set("to", value)
}

fn from(part: &str) -> Code {
    name("from").through(part)
}

/// Where the value goes that is read.
fn into() -> Code {
    name("to").there()
}

fn wrong(what: &str) -> Line {
    give(call!("json_wrong", "from", letters(what)))
}

/// Lets go of what was made so far, and fails.
fn unmade() -> Vec<Line> {
    vec![Line::Do(call!("drop", "made")), give(false)]
}

fn open(letter: impl Into<Code>, what: &str) -> Line {
    when(call!("json_open", "from", letter.into(), letters(what)).not(), vec![give(false)])
}

/// One step further into what is read: a field by its name, or an item by its place.
fn step_to(named: Option<&str>, place: impl Into<Code>) -> Vec<Line> {
    let [at, size] = named.map_or([Code::None, 0.into()], |key| ["at", "size"].map(|part| name(key).through(part)));
    vec![let_("step", Of::Native("json_step"), made(Of::Native("json_step"), vec!["above".into(), at, size, place.into()])), set(from("path"), name("step").place())]
}

fn above() -> Line {
    let_("above", Of::Fixed(Of::Native("json_step").into()), from("path"))
}

fn back_up() -> Line {
    set(from("path"), "above")
}

/// Goes on for as long as there is more before a closing letter.
fn each_more(close: char, also: Option<Code>, body: Vec<Line>) -> Line {
    let more = call!("json_more", "from", close, "i").into_place("more").more(0);
    Line::Count { name: "i".into(), from: 0.into(), during: also.map_or(more.clone(), |also| also.and(more)), body }
}

impl Shapes<'_> {
    pub fn json_name(&mut self, what: Json, of: &Type) -> String {
        let start = match what {
            Json::Put => "json_put",
            Json::Take => "json_take",
            Json::Write => "json_write",
            Json::Read => "json_read",
            Json::Send => "far_value",
            Json::SendRich => "far_rich",
            Json::SendWide => "far_python",
            Json::Wants => "far_wants_wide",
            Json::ReceiveRich => "far_take_rich",
            Json::Receive => "far_take",
            Json::Note => "json_note",
            Json::NoteBack => "json_noted",
        };
        let name = format!("{start}_{}", self.apart(of));
        self.jsons.insert(name.clone(), (what, of.clone()));
        name
    }

    pub(super) fn json(&mut self, what: Json, of: &Type) -> Item {
        let own = self.of(of);
        let text = || native("text");
        let at = || (Of::Fixed(Of::Native("site").into()), "at".to_string());
        let writes = |shapes: &mut Self, parts: Vec<Code>| {
            let how = let_("how", Of::Native("json_to"), made(Of::Native("json_to"), parts));
            vec![how, give(call!(shapes.json_name(Json::Put, of), call!("text_room", 64), "it", name("how").place()))]
        };
        Item::Function(match what {
            Json::Write => {
                let body = writes(self, vec!["tidy".into(), "names".into(), 0.into(), "at".into()]);
                Function::new(Some(text()), vec![(own, "it".into()), (Of::Bool, "tidy".into()), (Of::Small, "names".into()), at()], body)
            }
            Json::Send | Json::SendRich | Json::SendWide => {
                let names = match what {
                    Json::Send => CROSSING,
                    Json::SendRich => RICH,
                    _ => WIDE,
                };
                let body = writes(self, vec![false.into(), names.into(), 0.into(), "at".into()]);
                Function::new(Some(text()), vec![(own, "it".into()), at()], body)
            }
            // @spec PY-019
            Json::Wants => {
                let option = self.world.option(of.clone());
                let wants = self.shares() && self.is_wide(of);
                Function::new(Some(Of::Bool), vec![(self.of(&option), "like".into())], vec![give(wants)])
            }
            Json::Receive | Json::ReceiveRich => {
                let names = if what == Json::Receive { CROSSING } else { RICH };
                let read = self.json_name(Json::Read, of);
                let option = self.world.option(of.clone());
                Function::new(Some(self.of(&option)), vec![(text(), "what".into())], vec![give(call!(read, "what", names))])
            }
            Json::Note => {
                let body = writes(self, vec![false.into(), 0.into(), 0.into(), name("nowhere").place(), true.into()]);
                Function::new(Some(text()), vec![(own, "it".into())], body)
            }
            Json::Read | Json::NoteBack => {
                let mut takes = vec![(text(), "what".to_string())];
                let mut parts = vec![name("what").through("at"), name("what").through("at").plus(name("what").through("size")), Code::None, Code::None, Code::None];
                if what == Json::Read {
                    parts.extend(["names".into(), 0.into()]);
                    takes.push((Of::Small, "names".into()));
                } else {
                    parts.extend([0.into(), 0.into(), true.into()]);
                }
                let take = self.json_name(Json::Take, of);
                let option = self.world.option(of.clone());
                let option = self.of(&option);
                let nothing = || Code::Empty(option.clone());
                let body = vec![
                    let_("from", Of::Native("json_from"), made(Of::Native("json_from"), parts)),
                    empty("made", option.clone()),
                    when(call!(take, name("from").place(), name("made").part("value").place()).not(), vec![give(nothing())]),
                    set(name("made").part("has"), call!("json_after", name("from").place())),
                    when(name("made").part("has").not(), vec![Line::Do(call!(format!("drop_{}", self.name(of)), name("made").part("value")))]),
                    give(name("made").part("has").choose("made", nothing())),
                ];
                Function::new(Some(option), takes, body)
            }
            Json::Put => {
                let body = self.json_put(of);
                Function::new(Some(text()), vec![(text(), "to".into()), (own, "it".into()), (native("json_to"), "how".into())], body)
            }
            Json::Take => {
                let body = self.json_take(of);
                self.taker(own, body)
            }
        })
    }

    /// A function that reads one value into `*to`.
    fn taker(&self, own: Of, body: Vec<Line>) -> Function {
        Function::new(Some(Of::Bool), vec![(native("json_from"), "from".into()), (own.at(), "to".into())], body)
    }

    fn has_text_keys(&self, inside: &[Type]) -> bool {
        self.plain(&inside[0]) == Type::Text
    }

    // ---- Writing ----

    /// Writes a value as another type writes it.
    fn put(&mut self, of: &Type, to: Code, value: Code) -> Code {
        call!(self.json_name(Json::Put, of), to, value, "how")
    }

    // @spec JSON-001
    fn json_put(&mut self, of: &Type) -> Vec<Line> {
        let known = self.world.known;
        let it = || name("it");
        if let Some(said) = self.world.said(of) {
            // @spec JS-002
            let (put, mark) = if *of == Type::Made(known.time, vec![]) { ("json_marked", "$time") } else { ("json_rich", said.mark) };
            let said = call!(&self.said_names[&said.say], it());
            return vec![Line::Do(call!(format!("keep_{}", self.name(of)), it())), give(call!(put, "to", "how", letters(mark), said))];
        }
        match of {
            Type::Bool => vec![give(call!("text_say", "to", it().choose(letters("true"), letters("false"))))],
            // @spec PY-002
            Type::Num(Num::Decimal) => {
                let marked = say(call!("text_add_decimal", say("to", "{\"$decimal\":\""), it()), "\"}");
                vec![when(how("names").less(4), vec![give(call!("text_add_decimal", "to", it()))]), give(marked)]
            }
            Type::Num(num) if num.is_float() => vec![give(call!("json_number", "to", it(), *num == Num::Float32, "how"))],
            Type::Num(Num::UInt64) => vec![give(call!("text_add_uint", "to", it()))],
            Type::Num(_) => vec![give(call!("text_add_int", "to", it()))],
            Type::Text => vec![give(call!("json_quote", "to", it()))],
            Type::Made(id, _) if *id == known.json => {
                self.json_parts();
                vec![give(call!("json_written", "to", it(), "how"))]
            }
            Type::Made(id, _) if *id == known.bytes => {
                let mut body = Vec::new();
                if self.shares() {
                    body.push(wide(it().through("size"), "WIDE".into(), call!("far_wide", "to", Code::None, it().through("at"), it().through("size"), 1, letters("b1"))));
                }
                body.push(give(call!("json_marked", "to", "how", letters("$bytes"), call!("bytes_to_base64", it()))));
                body
            }
            Type::Made(id, inside) if *id == known.option => vec![give(it().part("has").choose(self.put(&inside[0], "to".into(), it().part("value")), say("to", "null")))],
            Type::Made(id, inside) if *id == known.list => {
                let mut body = Vec::new();
                // @spec PY-016, PY-019
                if let Some(num) = self.wide_number(&inside[0]) {
                    let size = num.limits().map_or(if num == Num::Float { 8 } else { 4 }, |(least, most)| (128 - (most - least).leading_zeros()) / 8) as usize;
                    let kind = if num.is_float() { 'f' } else if num.limits().is_some_and(|(least, _)| least < 0) { 'i' } else { 'u' };
                    let made = call!("far_wide", "to", it().through("head").place(), it().through("items"), it().through("count"), size, letters(format!("{kind}{size}")));
                    body.push(wide(it().through("count"), name("WIDE").by(By::Divide, size), made));
                }
                let part = call!("json_part", "to", "how", name("any").place());
                let one = add(self.put(&inside[0], part, it().through("items").item("i")));
                body.extend([let_("any", Of::Bool, false), add(call!("json_begin", "to", "how", letters("["))), count("i", it().through("count"), vec![one])]);
                body.push(give(call!("json_finish", "to", "how", letters("]"), "any")));
                body
            }
            Type::Made(id, inside) if *id == known.map || *id == known.set => self.json_put_map(*id == known.set, inside),
            // @spec IMP-023
            Type::Made(id, _) if self.world.is_held(*id) => {
                let held = it().field(self.is_plain(of), "f0");
                vec![let_("held", native("text"), call!("far_held", held)), add(call!("text_add", "to", "held")), Line::Do(call!("drop", "held")), give("to")]
            }
            Type::Made(id, inside) => match &self.world.types[*id].kind {
                // @spec PY-002
                TypeKind::Named(base) if *id == known.duration => {
                    let marked = say(call!("text_add_decimal", say("to", "{\"$duration\":\""), it()), "\"}");
                    vec![when(how("names").less(4), vec![give(self.put(base, "to".into(), it()))]), give(marked)]
                }
                TypeKind::Named(base) => vec![give(self.put(base, "to".into(), it()))],
                TypeKind::Record(fields) => {
                    let fields = self.world.fill_fields(*id, inside, fields);
                    let plain = self.is_plain(of);
                    let mut body = self.json_put_fields(&fields, |at| it().field(plain, format!("f{at}")));
                    body.push(give("to"));
                    body
                }
                TypeKind::Cases(cases) => {
                    let mut arms = Vec::new();
                    for (at, case) in cases.iter().enumerate() {
                        let fields = self.world.case_fields(*id, inside, at);
                        if fields.is_empty() {
                            arms.push((at, vec![give(say("to", format!("\"{}\"", case.name)))]));
                            continue;
                        }
                        let own = whole(self.case(of, at));
                        let begun = call!("json_begin", "to", "how", letters("{"));
                        let mut arm = vec![let_("one", Of::Bool, false), add(call!("json_field", begun, "how", name("one").place(), letters(&case.name)))];
                        arm.extend(self.json_put_fields(&fields, |at| it().cast(own.clone()).through(format!("f{at}"))));
                        arm.push(give(call!("json_finish", "to", "how", letters("}"), true)));
                        arms.push((at, arm));
                    }
                    vec![Line::Switch { on: it().tag(self.is_plain(of)), arms, other: None }, give("to")]
                }
                TypeKind::Native => vec![give("to")],
            },
            _ => vec![give("to")],
        }
    }

    fn json_put_map(&mut self, is_set: bool, inside: &[Type]) -> Vec<Line> {
        let entry = || name("it").through("entries").item("i");
        let part = || call!("json_part", "to", "how", name("any").place());
        let texts = self.has_text_keys(inside);
        let each = match inside.get(1) {
            Some(_) if !texts => {
                let fields = [Field { name: "key".into(), of: inside[0].clone() }, Field { name: "value".into(), of: inside[1].clone() }];
                vec![add(part()), Line::Scope(self.json_put_fields(&fields, |at| entry().part(["key", "value"][at])))]
            }
            value => {
                let mut each = vec![add(self.put(&inside[0], part(), entry().part("key")))];
                if let Some(value) = value {
                    let colon = call!("text_say", "to", how("tidy").choose(letters(": "), letters(":")));
                    each.push(add(self.put(value, colon, entry().part("value"))));
                }
                each
            }
        };
        let is_object = !is_set && texts;
        let (first, last) = if is_object { ("{", "}") } else { ("[", "]") };
        let finished = || call!("json_finish", "to", "how", letters(last), "any");
        let mut body = vec![let_("any", Of::Bool, false)];
        // @spec PY-002
        if !is_object {
            let mark = if is_set { "{\"$set\":" } else { "{\"$map\":" };
            body.push(when(names_over(4), vec![add(say("to", mark))]));
        }
        let lines = [vec![when(entry().part("live").not(), vec![Line::Again])], each].concat();
        body.extend([add(call!("json_begin", "to", "how", letters(first))), count("i", name("it").through("used"), lines)]);
        if !is_object {
            body.push(when(names_over(4), vec![give(say(finished(), "}"))]));
        }
        body.push(give(finished()));
        body
    }

    /// Whether the program has a Python library, and so memory that Python sees.
    // @spec PY-020
    fn shares(&self) -> bool {
        self.world.trees.iter().any(|tree| tree.library.as_ref().is_some_and(|library| library.language == "python"))
    }

    /// Whether a type has a list of numbers or bytes in it, and nothing that could be anything.
    fn is_wide(&self, of: &Type) -> bool {
        let known = self.world.known;
        let (mut seen, mut left, mut wide) = (Vec::new(), vec![of.clone()], false);
        while let Some(of) = left.pop() {
            let Type::Made(id, inside) = self.plain(&of) else { continue };
            if id == known.json || self.world.is_held(id) {
                return false;
            }
            wide |= id == known.bytes || id == known.list && matches!(self.plain(&inside[0]), Type::Num(num) if num != Num::Decimal);
            if !seen.contains(&of) {
                left.extend(inside.iter().cloned().chain(self.parts(&of).into_iter().flatten().map(|field| field.of)));
                seen.push(of);
            }
        }
        wide
    }

    /// What a list holds, where that is numbers that Python may see where they are.
    fn wide_number(&self, inside: &Type) -> Option<Num> {
        match self.plain(inside) {
            Type::Num(num) if num != Num::Decimal && self.shares() => Some(num),
            _ => None,
        }
    }

    /// Reads a list that Python wrote to memory as if it was written out.
    fn json_take_wide(&mut self, of: &Type) -> Vec<Line> {
        if !self.shares() {
            return vec![];
        }
        let take = name(self.json_name(Json::Take, of)).cast(Of::Function);
        let written = call!("far_wide_text", "whole", "wide", "kind");
        let mut lines = found_wide();
        lines.push(when("whole", vec![give(call!("far_unwide", "from", written, take, "to"))]));
        lines
    }

    /// Writes an object with these fields, leaving out each that is `None`.
    fn json_put_fields(&mut self, fields: &[Field], from: impl Fn(usize) -> Code) -> Vec<Line> {
        let mut body = vec![let_("some", Of::Bool, false), add(call!("json_begin", "to", "how", letters("{")))];
        for (at, field) in fields.iter().enumerate() {
            let names = spellings(&field.name);
            let named = if names[0] == names[1] {
                letters(&names[0])
            } else {
                made(Of::Row(Of::Fixed(Of::Byte.into()).into(), names.len()), names.iter().map(letters).collect()).item(how("names"))
            };
            let of = self.optional(&field.of);
            let to = call!("json_field", "to", "how", name("some").place(), named);
            let value = if of.is_some() { from(at).part("value") } else { from(at) };
            let one = add(self.put(of.as_ref().unwrap_or(&field.of), to, value));
            body.push(if of.is_some() { when(from(at).part("has"), vec![one]) } else { one });
        }
        body.push(add(call!("json_finish", "to", "how", letters("}"), "some")));
        body
    }

    /// What an `Option`, or a type made from one, holds.
    fn optional(&self, of: &Type) -> Option<Type> {
        // A type made from an `Option` may have rules, so it reads as itself.
        self.world.inside(&self.plain(of), self.world.known.option).and_then(|inside| inside.first().cloned())
    }

    /// Names what a value of any shape holds, for the runtime, which works on it.
    fn json_parts(&mut self) {
        let json = Type::Made(self.world.known.json, vec![]);
        self.name(&self.world.list(json.clone()));
        self.names(&[Type::Text, json.clone()]);
        self.name(&Type::Made(self.world.known.map, vec![Type::Text, json]));
    }

    // ---- Reading ----

    /// Reads one value of a type into a place.
    fn take(&mut self, of: &Type, to: &str) -> Code {
        call!(self.json_name(Json::Take, of), "from", name(to).place())
    }

    /// Reads one value into `*to`, which stays as it was when that fails.
    // @spec JSON-011, JSON-012
    fn json_take(&mut self, of: &Type) -> Vec<Line> {
        let known = self.world.known;
        self.names(&[Type::Text, Type::Nothing]);
        self.name(&Type::Made(known.set, vec![Type::Text]));
        let done = |value: Code| vec![set(into(), value), give(true)];
        let start = || vec![Line::Do(call!("json_next", "from")), let_("start", Of::Fixed(Of::Byte.into()), from("at")), later("said", native("text"))];
        let read = || when(call!("json_letters", "from", name("said").place()).not(), vec![give(false)]);
        let or_say = |what: &str| when(call!("json_said", "from", "start", "said", name("made").part("has"), letters(what)).not(), vec![give(false)]);
        if let Some(said) = self.world.said(of) {
            let option = self.world.option(of.clone());
            let scanned = let_("made", self.of(&option), call!(&self.said_names[&said.scan], "said"));
            let mut body = start();
            body.push(when(call!("json_next", "from").by(By::Differs, '"'), vec![wrong(said.what)]));
            body.extend([read(), Line::Do(call!("keep", "said")), scanned, or_say(said.what)]);
            body.extend(done(name("made").part("value")));
            return body;
        }
        match of {
            Type::Bool => vec![give(call!("json_bool", "from", "to"))],
            Type::Num(Num::Decimal) => vec![give(call!("json_decimal", "from", "to"))],
            Type::Num(num) if num.is_float() => {
                let read = call!("json_float", "from", name("n").place(), *num == Num::Float32);
                [vec![later("n", Of::Float), when(read.not(), vec![give(false)])], done("n".into())].concat()
            }
            Type::Num(num) => {
                let (least, most) = num.limits().unwrap_or_default();
                let limit = |number: u128| Code::Number(number as i128, Some(Of::UInt));
                let read = call!("json_whole", "from", limit(least.unsigned_abs()), limit(most as u128), name("minus").place(), name("n").place());
                let value = name("minus").choose(Code::Minus(Box::new("n".into())), "n");
                [vec![later("minus", Of::Bool), later("n", Of::UInt), when(read.not(), vec![give(false)])], done(value)].concat()
            }
            Type::Text => vec![give(call!("json_letters", "from", "to"))],
            Type::Made(id, _) if *id == known.json => {
                self.json_parts();
                vec![give(call!("json_any", "from", "to"))]
            }
            Type::Made(id, _) if *id == known.bytes => {
                let option = self.world.option(of.clone());
                let mut body = Vec::new();
                if self.shares() {
                    let is_bytes = || name("kind").there().is('b');
                    let at = name("whole").cast(Of::Byte.at()).plus("WIDE_HEAD");
                    let taken = vec![
                        set(into(), call!("text_of", at, is_bytes().choose("wide", 0))),
                        Line::Do(call!("drop", "whole")),
                        give(is_bytes().or(call!("json_wrong", "from", letters("base64")))),
                    ];
                    body = found_wide();
                    body.push(when("whole", taken));
                }
                body.extend(start());
                body.extend([read(), let_("made", self.of(&option), call!("base64_to_bytes", "said")), or_say("base64")]);
                body.extend(done(name("made").part("value")));
                body
            }
            Type::Made(id, inside) if *id == known.option => {
                let take = call!(self.json_name(Json::Take, &inside[0]), "from", name("made").part("value").place());
                let some = vec![when(take.not(), vec![give(false)]), set(name("made").part("has"), true)];
                [vec![empty("made", self.of(of)), when(call!("json_null", "from").not(), some)], done("made".into())].concat()
            }
            Type::Made(id, inside) if *id == known.list || *id == known.set => {
                let is_list = *id == known.list;
                let none = if is_list { call!(self.native("list_room", inside), 0) } else { call!(self.native("map_empty", inside)) };
                let adds = self.native(if is_list { "list_add" } else { "map_add" }, inside);
                // @spec PY-019
                let mut body = match &inside[0] {
                    Type::Num(num) if is_list && *num != Num::Decimal && self.shares() => {
                        let (wide, own) = (self.native("list_wide", inside), name(self.json_name(Json::Take, of)).cast(Of::Function));
                        vec![
                            later("written", native("text")),
                            when(call!(wide, "from", "to", name("written").place()), vec![give(true)]),
                            when("written", vec![give(call!("far_unwide", "from", "written", own, "to"))]),
                        ]
                    }
                    _ => self.json_take_wide(of),
                };
                let item = vec![later("item", self.of(&inside[0])), set("fine", self.take(&inside[0], "item")), when("fine", vec![set("made", call!(adds, "made", "item"))])];
                body.extend(items(self.of(of), none, item));
                body
            }
            Type::Made(id, inside) if *id == known.map => self.json_take_map(of, inside),
            // @spec IMP-023
            Type::Made(id, _) if self.world.is_held(*id) => {
                let mut body = vec![later("f0", self::of("Held")), when(call!("far_take_held", "from", name("f0").place()).not(), vec![give(false)])];
                body.extend(self.record_of(of, vec!["f0".into()], |made| vec![set(into(), made)]));
                body.push(give(true));
                body
            }
            Type::Made(id, inside) => self.json_take_made(of, *id, inside),
            _ => vec![give(false)],
        }
    }

    fn json_take_map(&mut self, of: &Type, inside: &[Type]) -> Vec<Line> {
        let own = self.of(of);
        let [none, has, put] = ["map_empty", "map_contains", "map_put"].map(|name| self.native(name, inside));
        if self.has_text_keys(inside) {
            let twice = call!("json_say", "from", letters("it is there twice"));
            let take_key = call!(self.json_name(Json::Take, &inside[0]), name("only").place(), name("read").place());
            let value = vec![set("fine", self.take(&inside[1], "value")), Line::If("fine".into(), vec![set("made", call!(put, "made", "read", "value"))], vec![Line::Do(call!("drop", "read"))])];
            let mut body = vec![later("key", native("text")), when(call!("json_key", "from", name("key").place()).not(), unmade())];
            body.extend(step_to(Some("key"), 0));
            body.extend([
                let_("only", Of::Native("json_from"), name("from").there()),
                set(name("only").part("at"), from("key")),
                set(name("only").part("end"), from("key_end")),
                later("read", self.of(&inside[0])),
                later("value", self.of(&inside[1])),
                let_("fine", Of::Bool, call!(has, "made", "key").choose(twice, take_key)),
                when("fine", value),
                back_up(),
                Line::Do(call!("drop", "key")),
                when(name("fine").not(), unmade()),
            ]);
            return vec![open('{', "an object"), let_("made", own, call!(none)), above(), later("more", Of::Small), each_more('}', None, body), when("more", unmade()), set(into(), "made"), give(true)];
        }
        // Each entry is an object, read by a function of its own.
        let entry = self.world.names[0].get("Entry").copied();
        let Some(Meaning::Type(entry)) = entry else { return vec![] };
        let entry = Type::Made(entry, inside.to_vec());
        let plain = self.is_plain(&entry);
        let [key, value] = ["f0", "f1"].map(|part| name("pair").field(plain, part));
        let [key_name, value_name] = [0, 1].map(|at| self.name(&inside[at]));
        let twice = set("fine", call!("json_lost", "from", letters("key"), 3, letters("it is there twice")));
        let puts = vec![Line::Do(call!(format!("keep_{key_name}"), &key)), Line::Do(call!(format!("keep_{value_name}"), &value)), set("made", call!(put, "made", &key, &value))];
        let fine = vec![Line::If(call!(has, "made", &key), vec![twice], puts), Line::Do(call!(format!("drop_{}", self.name(&entry)), "pair"))];
        let item = vec![later("pair", self.of(&entry)), set("fine", self.take(&entry, "pair")), when("fine", fine)];
        items(own, call!(none), item)
    }

    fn json_take_made(&mut self, of: &Type, id: TypeId, inside: &[Type]) -> Vec<Line> {
        match self.world.types[id].kind.clone() {
            TypeKind::Named(base) => {
                let mut body = vec![later("made", self.of(&base)), when(self.take(&base, "made").not(), vec![give(false)])];
                let leave = vec![Line::Do(call!(format!("drop_{}", self.name(&base)), "made")), give(false)];
                body.extend(self.json_rules(id, inside, &[(base, "made".into())], leave));
                body.extend([set(into(), "made"), give(true)]);
                body
            }
            TypeKind::Record(fields) => {
                let fields = self.world.fill_fields(id, inside, &fields);
                let values = numbered("f", fields.len());
                let given: Vec<(Type, Code)> = fields.iter().map(|field| field.of.clone()).zip(values.clone()).collect();
                let mut then = self.json_rules(id, inside, &given, vec![Line::Go("wrong".into())]);
                then.extend(self.record_of(of, values, |made| vec![set(into(), made)]));
                let file = self.world.types[id].file;
                let is_row = file > 0 && self.world.trees[file].library.is_some();
                self.json_take_fields(&fields, self.world.is_app(id).then_some(of), is_row, then)
            }
            TypeKind::Cases(cases) => self.json_take_cases(of, id, inside, &cases),
            TypeKind::Native => vec![give(false)],
        }
    }

    fn json_take_cases(&mut self, of: &Type, id: TypeId, inside: &[Type], cases: &[CaseInfo]) -> Vec<Line> {
        let names: Vec<&str> = cases.iter().map(|case| case.name.as_str()).collect();
        let one = match &names[..] {
            [one] => (*one).to_string(),
            [most @ .., last] => format!("one of {} and {last}", most.join(", ")),
            [] => "anything".into(),
        };
        let own = self.of(of);
        let plain = self.is_plain(of);
        let mut alone = Vec::new();
        let mut holding = Vec::new();
        let let_go = || Line::Do(call!("drop", "name"));
        for (at, case) in cases.iter().enumerate() {
            let (named, fields) = (&case.name, self.world.case_fields(id, inside, at));
            let is_this = call!("json_is", "name", letters(named));
            let own = self.case(of, at);
            if fields.is_empty() {
                let value = if plain { Code::from(at) } else { name(own).place() };
                alone.push(when(is_this.clone(), vec![let_go(), set(into(), value), give(true)]));
                holding.push((is_this, call!("json_say", "from", letters(format!("{named} holds nothing, so it is only its name")))));
                continue;
            }
            alone.push(when(is_this.clone(), vec![let_go(), give(call!("json_say", "from", letters(format!("{named} needs its fields"))))]));
            // Each case is read by a function of its own, so that its fields are its own.
            let part = self.json_case(of, at, &fields);
            holding.push((is_this, call!(part, "from", name("made").place())));
        }
        let restart = || set(from("at"), "start");
        let unknown = vec![back_up(), restart(), set("fine", call!("json_wrong", "from", letters(&one)))];
        let found = holding.into_iter().rev().fold(unknown, |other, (is_this, fine)| vec![Line::If(is_this, vec![set("fine", fine)], other)]);
        let mut text = vec![when(call!("json_letters", "from", name("name").place()).not(), vec![give(false)])];
        text.extend(alone);
        text.extend([let_go(), restart(), wrong(&one)]);
        let mut body = vec![
            Line::Do(call!("json_next", "from")),
            let_("start", Of::Fixed(Of::Byte.into()), from("at")),
            later("name", native("text")),
            when(call!("json_next", "from").is('"'), text),
            when(call!("json_next", "from").by(By::Differs, '{'), vec![wrong(&one)]),
            open('{', "an object"),
            restart_at(),
            when(call!("json_next", "from").is('}'), vec![give(call!("json_say", "from", letters(format!("an object with nothing in it is not {one}"))))]),
            when(call!("json_key", "from", name("name").place()).not(), vec![give(false)]),
            above(),
        ];
        body.extend(step_to(Some("name"), 0));
        body.extend([later("fine", Of::Bool), empty("made", own)]);
        body.extend(found);
        let twice = when(name("more").more(0), vec![Line::Do(call!("json_say", "from", letters("only one case can be there")))]);
        body.extend([
            back_up(),
            let_go(),
            when(name("fine").not(), vec![give(false)]),
            let_("more", Of::Small, call!("json_more", "from", '}', 1)),
            when("more", vec![twice, Line::Do(call!(format!("drop_{}", self.name(of)), "made")), give(false)]),
            set(into(), "made"),
            give(true),
        ]);
        body
    }

    /// The function that reads the fields of one case.
    fn json_case(&mut self, of: &Type, case: usize, fields: &[Field]) -> String {
        let own = self.of(of);
        let name = format!("json_case_{}_{case}", self.apart(of));
        let mut then = self.case_room(of, case);
        then.extend(set_fields("made", numbered("f", fields.len())));
        then.push(set(into(), Code::from("made").cast(own.clone())));
        let body = self.json_take_fields(fields, None, false, then);
        let function = self.taker(own, body);
        self.items.insert(name.clone(), Item::Function(function));
        name
    }

    /// Reads an object into `f0`, `f1` and so on, then does the rest. A state that is
    /// missing starts as the app does.
    // @spec JSON-012, JSON-014, JSON-016
    fn json_take_fields(&mut self, fields: &[Field], app: Option<&Type>, is_row: bool, then: Vec<Line>) -> Vec<Line> {
        let count = fields.len();
        // A tuple of a library has its fields in their order.
        // @spec PY-002
        let is_row = is_row && count > 0;
        let fail = || Line::Go("wrong".into());
        let unless_fine = || when(name("fine").not(), vec![fail()]);
        let has = |at: usize| name("has").item(at);
        let named = || name("names").item(from("names"));
        let mut body = if is_row {
            vec![let_("row", Of::Bool, from("names").by(By::AtLeast, 4).and(call!("json_next", "from").is('['))), open(name("row").choose('[', '{'), "an object")]
        } else {
            vec![open('{', "an object")]
        };
        if count > 0 {
            let names: Vec<[String; 6]> = fields.iter().map(|field| spellings(&field.name)).collect();
            let rows = (0..5).map(|how| names.iter().map(|names| names[how].clone()).collect()).collect();
            body.push(Line::Table { name: "names".into(), rows });
            body.extend(["seen", "has"].map(|marks| empty(marks, Of::Row(Of::Bool.into(), count))));
        }
        for (at, field) in fields.iter().enumerate() {
            body.push(empty(format!("f{at}"), self.of(&field.of)));
        }
        body.extend([let_("others", self::of("Map_Text_Unit"), Code::None), above(), let_("more", Of::Small, 0)]);
        if is_row {
            let mut arms = Vec::new();
            for (at, field) in fields.iter().enumerate() {
                let taken = self.take(&field.of, &format!("f{at}")).into_place(has(at));
                arms.push((at, vec![set("fine", call!("json_null", "from").or(taken))]));
            }
            let other = Some(vec![Line::Do(call!("json_say", "from", letters(format!("it has more than {count} parts"))))]);
            let mut one = step_to(None, "i");
            one.extend([let_("fine", Of::Bool, false), Line::Switch { on: "i".into(), arms, other }, back_up(), unless_fine()]);
            body.push(each_more(']', Some("row".into()), one));
        }
        let mut one = vec![later("key", native("text")), when(call!("json_key", "from", name("key").place()).not(), vec![fail()])];
        let other = when(call!("json_other", "from", "key", name("others").place()).not(), vec![fail()]);
        if count == 0 {
            one.push(other);
        } else {
            let mut arms = Vec::new();
            for (at, field) in fields.iter().enumerate() {
                let taken = self.take(&field.of, &format!("f{at}")).into_place(has(at));
                arms.push((at, vec![set("fine", taken)]));
            }
            let seen = || name("seen").item("at");
            one.extend([let_("at", Of::Small, call!("json_field_at", "key", named(), count)), when(name("at").less(0), vec![other, Line::Again])]);
            one.extend(step_to(Some("key"), 0));
            one.extend([
                let_("fine", Of::Bool, seen().not().or(call!("json_say", "from", letters("it is there twice")))),
                set(seen(), true),
                when(name("fine").and(call!("json_null", "from").not()), vec![Line::Switch { on: "at".into(), arms, other: None }]),
                back_up(),
                Line::Do(call!("drop", "key")),
                unless_fine(),
            ]);
        }
        body.push(each_more('}', is_row.then(|| name("row").not()), one));
        body.push(when("more", vec![fail()]));
        if let Some(app) = app.filter(|_| count > 0) {
            let missing = (1..count).fold(has(0).not(), |missing, at| missing.or(has(at).not()));
            let mut start = vec![let_("start", self.of(app), call!(self.start_name()))];
            for (at, field) in fields.iter().enumerate() {
                let own = || name(format!("f{at}"));
                start.push(when(has(at).not(), vec![set(own(), name("start").through(format!("f{at}"))), Line::Do(call!(format!("keep_{}", self.name(&field.of)), own()))]));
            }
            start.push(Line::Do(call!("drop", "start")));
            body.push(when(missing, start));
        } else if app.is_none() {
            for (at, field) in fields.iter().enumerate() {
                if field.of == Type::Made(self.world.known.json, vec![]) {
                    body.push(when(has(at).not(), vec![set(format!("f{at}"), name("Json__Null").place())]));
                } else if self.optional(&field.of).is_none() {
                    let own = || named().item(at);
                    body.push(when(has(at).not(), vec![Line::Do(call!("json_lost", "from", own(), call!("strlen", own()), letters("it is missing"))), fail()]));
                }
            }
        }
        body.extend(then);
        let let_go = || Line::Do(call!("drop", "others"));
        body.extend([let_go(), give(true), Line::Mark("wrong".into()), let_go()]);
        for (at, field) in fields.iter().enumerate().filter(|(_, field)| !self.is_plain(&field.of)).collect::<Vec<_>>() {
            body.push(Line::Do(call!(format!("drop_{}", self.name(&field.of)), format!("f{at}"))));
        }
        body.push(give(false));
        body
    }

    /// Fails with a rule's words when what was read breaks it.
    // @spec JSON-015
    fn json_rules(&mut self, id: TypeId, inside: &[Type], given: &[(Type, Code)], leave: Vec<Line>) -> Vec<Line> {
        let mut lines = Vec::new();
        for at in 0..self.world.types[id].rules.len() {
            let (_, _, first, count) = self.world.rule_of(id, at);
            let given = &given[first..count.map_or(given.len(), |count| first + count)];
            let error = self.error(self.world.types[id].rules[at].error);
            let words = call!(format!("{error}_words"), name(format!("{error}_only")).place().cast(native("error")));
            let broken = [vec![Line::Do(call!("json_fail", "from", words))], leave.clone()].concat();
            let rule = self.rule(id, at, inside);
            lines.extend(unless_kept(self, rule, given, broken));
        }
        lines
    }
}

fn restart_at() -> Line {
    set("start", from("at"))
}

/// Gives Python a big list where it is, when it is big enough and there is room.
fn wide(size: Code, least: Code, value: Code) -> Line {
    let found = vec![let_("made", native("text"), value), when("made", vec![give("made")])];
    when(how("names").is(5).and(size.by(By::AtLeast, least)), found)
}

/// Finds what Python wrote to memory.
fn found_wide() -> Vec<Line> {
    let taken = call!("far_take_wide", "from", name("wide").place(), "kind");
    vec![later("wide", Of::Int), later("kind", Of::Row(Of::Byte.into(), 3)), let_("whole", native("head"), taken)]
}

/// Reads a list, one item at a time.
fn items(own: Of, none: Code, item: Vec<Line>) -> Vec<Line> {
    let mut one = vec![later("fine", Of::Bool)];
    one.extend(step_to(None, "i"));
    one.extend(item);
    one.extend([back_up(), when(name("fine").not(), unmade())]);
    vec![open('[', "a list"), let_("made", own, none), above(), later("more", Of::Small), each_more(']', None, one), when("more", unmade()), set(into(), "made"), give(true)]
}
