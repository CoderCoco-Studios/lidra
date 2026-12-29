//! What the runtime's C says about its functions, structs and variables, so that LLVM
//! knows them from the runtime itself.

use std::collections::HashMap;

/// What a value looks like in LLVM, with the sign and the name that LLVM leaves out.
#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Void,
    /// One bit as a value, and one byte in memory.
    Bool,
    /// So many bits, and whether it can be below 0. C's own words have none until it is
    /// known for which machine the runtime is built.
    Int(u32, bool),
    Double,
    Single,
    /// The address of one of these.
    At(Box<Ty>),
    /// So many of these in a row.
    Row(Box<Ty>, usize),
    /// Parts one after the other, by the name of the whole.
    Whole(String),
}

impl Ty {
    pub const INT: Ty = Ty::Int(64, true);
    pub const SMALL: Ty = Ty::Int(32, true);
    pub const BYTE: Ty = Ty::Int(8, true);

    pub fn whole(name: impl Into<String>) -> Ty {
        Ty::Whole(name.into())
    }

    pub fn at(self) -> Ty {
        Ty::At(self.into())
    }

    /// The same with C's own words so many bits long.
    fn with(self, word: u32) -> Ty {
        match self {
            Ty::Int(0, signed) => Ty::Int(word, signed),
            Ty::At(of) => of.with(word).at(),
            Ty::Row(of, count) => Ty::Row(of.with(word).into(), count),
            of => of,
        }
    }

    /// The address of something that is not known here.
    pub fn any() -> Ty {
        Ty::Void.at()
    }
}

/// What a function of the runtime gives and takes.
#[derive(Clone, Debug)]
pub struct Head {
    pub gives: Ty,
    pub takes: Vec<Ty>,
    pub never_returns: bool,
    /// Whether each caller gets a copy of its own.
    pub within: bool,
}

/// A variable of the runtime.
#[derive(Clone, Debug)]
pub struct Variable {
    pub of: Ty,
    /// Whether each thread has one of its own.
    pub each_thread: bool,
}

#[derive(Default)]
pub struct Heads {
    functions: HashMap<String, Head>,
    variables: HashMap<String, Variable>,
    numbers: HashMap<String, i64>,
    /// How many bits an address has.
    pub word: u32,
}

/// What C itself has that the program calls. The runtime of a library that other languages
/// call has another `free`, so the program asks the runtime for these too.
pub const OF_C: [&str; 3] = ["free", "abort", "strlen"];

impl Heads {
    pub fn new(word: u32) -> Heads {
        let mut heads = Heads { word, ..Heads::default() };
        heads.read("static void free(void *it) {\nstatic _Noreturn void abort(void) {\nstatic size_t strlen(const char *at) {");
        heads
    }

    /// Notes what some C declares outside any function.
    pub fn read(&mut self, code: &str) {
        // A struct that is written in full where a variable of it is declared.
        let mut opened: Option<(Ty, bool)> = None;
        for line in code.lines() {
            if let Some(names) = line.strip_prefix("} ") {
                if let Some((base, each_thread)) = opened.take() {
                    self.declare(&base, &Words::of(names).0, each_thread, (false, false));
                }
                continue;
            }
            if let Some(names) = line.strip_prefix("enum {").and_then(|rest| rest.split_once('}')) {
                for (name, number) in names.0.split(',').filter_map(|one| one.split_once('=')) {
                    if let Ok(number) = number.trim().parse() {
                        self.numbers.insert(name.trim().into(), number);
                    }
                }
                continue;
            }
            // What says how a call's words fit together is of no use here.
            let line = line.strip_prefix("__attribute__((format(printf, 2, 3))) ").unwrap_or(line);
            let Some(line) = line.strip_prefix("static ") else { continue };
            let words = Words::of(line);
            let mut words = &words.0[..];
            let (mut never_returns, mut each_thread, mut within) = (false, false, false);
            while let Some((first, rest)) = words.split_first() {
                match *first {
                    "_Noreturn" => never_returns = true,
                    "_Thread_local" => each_thread = true,
                    "WITHIN" => within = true,
                    "inline" | "APART" => {}
                    _ => break,
                }
                words = rest;
            }
            let Some((base, rest)) = base(words) else { continue };
            opened = (rest == ["{"]).then(|| (base.clone(), each_thread));
            self.declare(&base, rest, each_thread, (never_returns, within));
        }
        // What a macro makes of its inputs.
        for line in code.lines().filter_map(|line| line.strip_prefix("WHOLE(")) {
            let mut parts = line.split(", ");
            let (Some(name), Some(of)) = (parts.next(), parts.next()) else { continue };
            let of = Ty::Int(64, of != "uint64_t");
            self.functions.insert(name.into(), Head { gives: of.clone(), takes: vec![of.clone(), of, Ty::whole("site").at()], never_returns: false, within: false });
        }
    }

    /// Notes the names that some C gives this type.
    fn declare(&mut self, base: &Ty, mut rest: &[&str], each_thread: bool, (never_returns, within): (bool, bool)) {
        while let Some((name, of, after)) = named(base, rest) {
            match after.first() {
                Some(&"(") => {
                    if let Some((takes, _)) = of_function(after) {
                        self.functions.entry(name).or_insert(Head { gives: of.with(self.word), takes: takes.into_iter().map(|of| of.with(self.word)).collect(), never_returns, within });
                    }
                    break;
                }
                Some(&";") | Some(&"=") | Some(&",") => {
                    self.variables.entry(name).or_insert(Variable { of: of.with(self.word), each_thread });
                    let [",", more @ ..] = after else { break };
                    rest = more;
                }
                _ => break,
            }
        }
    }

    pub fn function(&self, name: &str) -> Option<&Head> {
        self.functions.get(name)
    }

    pub fn variable(&self, name: &str) -> Option<&Variable> {
        self.variables.get(name)
    }

    pub fn number(&self, name: &str) -> Option<i64> {
        self.numbers.get(name).copied()
    }
}

/// The parts of a struct in some C, up to the first that is not plain. That one stands
/// there as something that nothing knows, so that the struct is not taken for shorter.
pub fn parts(code: &str, name: &str, word: u32) -> Option<Vec<(String, Ty)>> {
    let body = body(code, name)?;
    let mut parts = Vec::new();
    // What only some programs have comes last.
    let (body, more) = body.split_once("\n#").unwrap_or((body, ""));
    let unknown = || (String::new(), Ty::whole("unknown"));
    for one in body.split(';') {
        let words = Words::of(one);
        if words.0.is_empty() {
            continue;
        }
        let Some((base, mut rest)) = base(&words.0) else {
            parts.push(unknown());
            return Some(parts);
        };
        while let Some((name, of, after)) = named(&base, rest) {
            parts.push((name, of.with(word)));
            match after.first() {
                Some(&",") => rest = &after[1..],
                None => break,
                _ => {
                    parts.push(unknown());
                    return Some(parts);
                }
            }
        }
    }
    if !more.is_empty() {
        parts.push(unknown());
    }
    Some(parts)
}

/// What stands between the braces of a struct.
fn body<'c>(code: &'c str, name: &str) -> Option<&'c str> {
    if let Some(at) = code.find(&format!("struct {name} {{")) {
        let start = at + name.len() + 9;
        let mut depth = 1;
        let end = code[start..].find(|letter| {
            depth += match letter {
                '{' => 1,
                '}' => -1,
                _ => 0,
            };
            depth == 0
        })?;
        return Some(&code[start..start + end]);
    }
    let end = code.find(&format!("}} {name};"))?;
    let mut depth = 1;
    let start = code[..end].rfind(|letter| {
        depth += match letter {
            '}' => 1,
            '{' => -1,
            _ => 0,
        };
        depth == 0
    })?;
    code[..start].trim_end().ends_with("struct").then(|| &code[start + 1..end]).or_else(|| code[..start].trim_end().rsplit_once(' ').filter(|(before, _)| before.ends_with("struct")).map(|_| &code[start + 1..end]))
}

/// The words and marks of some C, without its remarks.
struct Words<'c>(Vec<&'c str>);

impl<'c> Words<'c> {
    fn of(code: &'c str) -> Words<'c> {
        let mut words = Vec::new();
        let mut rest = code.trim_start();
        while !rest.is_empty() {
            if let Some(remark) = rest.strip_prefix("/*") {
                rest = remark.split_once("*/").map_or("", |(_, after)| after).trim_start();
                continue;
            }
            let size = rest.find(|letter: char| !letter.is_ascii_alphanumeric() && letter != '_').unwrap_or(rest.len());
            let size = if size == 0 { rest.chars().next().map_or(1, char::len_utf8) } else { size };
            words.push(&rest[..size]);
            rest = rest[size..].trim_start();
        }
        Words(words)
    }
}

/// The type that some words start with, before any mark for an address.
fn base<'w, 'c>(words: &'w [&'c str]) -> Option<(Ty, &'w [&'c str])> {
    let mut at = 0;
    let (mut signed, mut long, mut of) = (true, 0, None);
    while let Some(word) = words.get(at) {
        match *word {
            "const" | "volatile" | "struct" => {}
            "_Alignas" => at += 3,
            "unsigned" => signed = false,
            "long" => long += 1,
            "signed" => {}
            _ if of.is_some() || !word.starts_with(|letter: char| letter.is_ascii_alphabetic() || letter == '_') => break,
            // A name follows the type.
            _ if (long > 0 || !signed) && !["char", "int", "__int128", "short"].contains(word) => break,
            word => of = Some(word),
        }
        at += 1;
    }
    let of = match of {
        None if long > 0 => Ty::Int(if long > 1 { 64 } else { 0 }, signed),
        None if !signed => Ty::Int(32, false),
        None => return None,
        Some("int") if long > 0 => Ty::Int(if long > 1 { 64 } else { 0 }, signed),
        Some(of) => match of {
            "void" => Ty::Void,
            "bool" => Ty::Bool,
            "char" => Ty::Int(8, signed),
            "short" => Ty::Int(16, signed),
            "int" => Ty::Int(32, signed),
            "int8_t" => Ty::Int(8, true),
            "int16_t" => Ty::Int(16, true),
            "int32_t" => Ty::Int(32, true),
            "int64_t" => Ty::Int(64, true),
            "intptr_t" | "ssize_t" => Ty::Int(0, true),
            "uint8_t" => Ty::Int(8, false),
            "uint16_t" => Ty::Int(16, false),
            "uint32_t" => Ty::Int(32, false),
            "uint64_t" => Ty::Int(64, false),
            "uintptr_t" | "size_t" => Ty::Int(0, false),
            "__int128" => Ty::Int(128, signed),
            "wide" => Ty::Int(128, false),
            "double" => Ty::Double,
            "float" => Ty::Single,
            of => Ty::whole(of),
        },
    };
    Some((of, &words[at..]))
}

/// A name with the marks around it that change its type, and what comes after it.
fn named<'w, 'c>(base: &Ty, words: &'w [&'c str]) -> Option<(String, Ty, &'w [&'c str])> {
    let (mut of, mut words) = (base.clone(), words);
    while let Some((&("*" | "const"), rest)) = words.split_first() {
        if words[0] == "*" {
            of = of.at();
        }
        words = rest;
    }
    if words.starts_with(&["(", "*"]) {
        // The address of a function.
        let name = words.get(2).filter(|name| **name != ")").copied().unwrap_or_default();
        let after = words.iter().position(|word| *word == ")")? + 1;
        let (_, rest) = of_function(&words[after..])?;
        return Some((name.into(), Ty::any(), rest));
    }
    let mut name = "";
    if let Some((first, rest)) = words.split_first().filter(|(first, _)| first.starts_with(|letter: char| letter.is_ascii_alphabetic() || letter == '_')) {
        name = first;
        words = rest;
    }
    if words.first() == Some(&"[") {
        let count = words.get(1).and_then(|count| count.parse().ok()).unwrap_or(0);
        let end = words.iter().position(|word| *word == "]")? + 1;
        words = &words[end..];
        of = Ty::Row(of.into(), count);
    }
    Some((name.into(), of, words))
}

/// What a function takes, from its opening bracket on, and what comes after that.
fn of_function<'w, 'c>(words: &'w [&'c str]) -> Option<(Vec<Ty>, &'w [&'c str])> {
    let mut rest = words.strip_prefix(&["("])?;
    let mut takes = Vec::new();
    loop {
        if let Some(after) = rest.strip_prefix(&[")"]) {
            return Some((takes, after));
        }
        if rest.first() == Some(&".") {
            rest = &rest[1..];
            continue;
        }
        let (base, after) = base(rest)?;
        let (_, of, after) = named(&base, after)?;
        match of {
            Ty::Void => {}
            // What is written as a row is given by its address.
            Ty::Row(of, _) => takes.push(Ty::At(of)),
            of => takes.push(of),
        }
        rest = after.strip_prefix(&[","]).unwrap_or(after);
    }
}
