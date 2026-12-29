//! Reads what rustdoc says of a crate: which functions and types it offers, and how each
//! is written in Lidra and in the Rust that calls it.

use crate::shared::data::Data;
use crate::compiler::ast::lex::WORDS;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

mod functions;
mod given;
mod paths;
mod results;
mod types;

/// The forms of rustdoc's JSON that are read here, and the Rust that writes them.
const OLDEST: u32 = 56;
/// The newest form that Lidra was tried with. A newer one mostly adds what Lidra has no use for, so it is read too.
const TRIED: u32 = 61;
const RUST: &str = "1.93";

/// The name that the crate has in the Rust that calls it.
pub const ROOT: &str = "lib";

#[derive(Debug, Default)]
pub struct Crate {
    pub types: Vec<Made>,
    pub functions: Vec<Function>,
    /// What it has and Lidra cannot call: its type, its name, and why.
    pub closed: Vec<(String, String, String)>,
}

/// A type of the crate.
#[derive(Debug)]
pub struct Made {
    pub name: String,
    /// The type as Rust writes it, where all it borrows lives long enough.
    pub rust: String,
    pub path: String,
    pub body: Body,
    pub copies: bool,
}

#[derive(Debug, Clone)]
pub enum Body {
    Held,
    Record(Vec<Field>),
    /// Each case, with the name that Rust has for it.
    Cases(Vec<(String, String, Vec<Field>)>),
    /// An iterator, which is read to its end, and the Rust that says what went wrong
    /// where each item may be an error `e`.
    Items(Option<String>),
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    /// Its name in Rust, or its place.
    pub theirs: String,
    pub kind: String,
}

#[derive(Debug)]
pub struct Function {
    pub on: String,
    /// Whether it belongs to the type itself, and is not called on a value of it.
    pub of: bool,
    pub name: String,
    pub theirs: String,
    pub inputs: Vec<Input>,
    pub gives: Option<String>,
    /// Whether something that stays in the library crosses.
    pub holds: bool,
    /// Whether what it gives may point into what it is given.
    pub borrows: bool,
    /// Whether the value it is called on may come to point into the other inputs.
    pub attaches: bool,
    /// Whether the library may keep what it is given for good.
    pub leaks: bool,
    /// The call, with each input as `a0` and so on.
    pub call: String,
    /// The Rust that says what went wrong, for an error `e`.
    pub fault: Option<String>,
    /// Whether the result is to be read to its end, and the same for each item of it.
    pub reads: bool,
    pub item_fault: Option<String>,
    /// The types of the crate that it names.
    pub uses: BTreeSet<String>,
    /// Whether it runs a function of the program, and whether it is waited for.
    pub asks: bool,
    pub waits: bool,
}

impl Function {
    pub fn needs_glue(&self) -> bool {
        self.asks || self.waits
    }
}

#[derive(Debug)]
pub struct Input {
    pub name: String,
    pub kind: String,
    /// The Rust that takes it out of a message.
    pub take: String,
    /// Whether it is what the library writes to.
    pub out: bool,
}

/// How a type is written.
#[derive(Debug, Clone, Default)]
struct Shown {
    rust: String,
    kind: String,
    borrows: bool,
    /// Whether it needs to be read to its end, and how an item says what went wrong.
    reads: bool,
    item_fault: Option<String>,
    uses: BTreeSet<String>,
    /// How it is taken and given on, where that is more than its type says.
    take: Option<String>,
    pass: Option<String>,
    writes: bool,
    streams: bool,
    /// Whether it is a function of the program, and whether that stands for a trait.
    asks: bool,
    stands: bool,
}

type Way = Result<Shown, String>;

/// How a function fails: with an error of the system, or with this type.
#[derive(Clone, Copy)]
enum Fails<'d> {
    System,
    With(Option<&'d Data>),
}

struct Reader<'d> {
    index: HashMap<&'d str, &'d Data>,
    paths: HashMap<&'d str, &'d Data>,
    /// The path by which others reach each thing.
    public: BTreeMap<String, String>,
    names: HashMap<String, String>,
    /// The types that turned out not to work.
    dropped: &'d BTreeMap<String, String>,
    /// Records that are made for a few values together.
    grouped: RefCell<BTreeMap<String, Vec<Field>>>,
}

/// What stands for the generic names where a type is read.
#[derive(Clone, Default)]
struct Place<'d> {
    own: Option<Shown>,
    generics: Vec<(&'d str, Vec<&'d Data>)>,
    /// What the items of a generic iterator are bound by.
    items: Vec<(&'d str, Vec<&'d Data>)>,
    /// Types that an alias was given.
    given: Vec<(&'d str, &'d Data)>,
    /// The name for a few values together.
    group: String,
    deep: usize,
    gives: bool,
    /// Whether it is what a function of the program is given.
    lends: bool,
    /// Whether a function of the program is to stand for a trait of the crate.
    stands: bool,
}

fn list(data: Option<&Data>) -> &[Data] {
    if let Some(Data::Items(items)) = data { items } else { &[] }
}
fn one(data: &Data) -> (&str, &Data) {
    match data {
        Data::Fields(fields) if !fields.is_empty() => (&fields[0].0, &fields[0].1),
        Data::Words(word) => (word, &Data::Null),
        _ => ("", &Data::Null),
    }
}
fn text<'d>(data: &'d Data, name: &str) -> &'d str {
    data.get(name).and_then(Data::text).unwrap_or_default()
}
fn is(data: &Data, name: &str) -> bool {
    data.get(name) == Some(&Data::Flag(true))
}
fn id(data: Option<&Data>) -> &str {
    match data {
        Some(Data::Number(id) | Data::Words(id)) => id,
        _ => "",
    }
}
fn last(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}
/// The types between the angles of a path, without the lifetimes.
fn inside(path: &Data) -> Vec<&Data> {
    let args = path.get("args").and_then(|args| args.get("angle_bracketed")).and_then(|args| args.get("args"));
    list(args).iter().filter_map(|arg| arg.get("type")).collect()
}
fn generics(of: &Data) -> &[Data] {
    list(of.get("generics").and_then(|generics| generics.get("params")))
}
fn is_lifetime(param: &Data) -> bool {
    param.get("kind").is_some_and(|kind| kind.get("lifetime").is_some())
}

pub fn camel(name: &str) -> String {
    name.split('_').map(|part| part[..part.len().min(1)].to_uppercase() + part.get(1..).unwrap_or_default()).collect()
}

/// A name as Lidra may have it.
fn own(name: &str) -> String {
    let name = name.trim_start_matches('_');
    let mut made = String::new();
    for (at, letter) in name.chars().enumerate() {
        if letter.is_ascii_uppercase() {
            if at > 0 && !made.ends_with('_') && !name.chars().nth(at - 1).is_some_and(|before| before.is_ascii_uppercase()) {
                made.push('_');
            }
            made.push(letter.to_ascii_lowercase());
        } else {
            made.push(letter);
        }
    }
    if WORDS.contains(&made.as_str()) || made == "self" { format!("{made}_") } else { made }
}

const PLACES: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];

/// Every type and case that Lidra has itself.
fn known(name: &str) -> bool {
    let types = crate::LIBRARY.lines().filter_map(|line| line.trim_start_matches("export ").strip_prefix("type ").or(line.trim_start_matches("export ").strip_prefix("error ")));
    let mut names = types.filter_map(|rest| rest.split(|letter: char| !letter.is_alphanumeric()).next());
    ["None", "Some", "Text", "Bool", "Int", "Float", "Decimal", "Any", "Action", "Nothing"].contains(&name) || name.starts_with("Int") || name.starts_with("UInt") || name.starts_with("Float") || names.any(|known| known == name)
}

/// Reads a crate, leaving out the types and functions that were dropped.
// @spec RUST-001, RUST-002
pub fn read(data: &Data, library: &str, dropped: &BTreeMap<String, String>) -> Result<Crate, String> {
    let form = id(data.get("format_version")).parse::<u32>().unwrap_or_default();
    if form < OLDEST {
        return Err(format!("This Rust is too old for Lidra, which needs Rust {RUST} or newer.\n  try: rustup update"));
    }
    let table = |name: &str| match data.get(name) {
        Some(Data::Fields(fields)) => fields.iter().map(|(id, item)| (id.as_str(), item)).collect(),
        _ => HashMap::new(),
    };
    let mut reader = Reader { index: table("index"), paths: table("paths"), public: BTreeMap::new(), names: HashMap::new(), dropped, grouped: RefCell::default() };
    let mut found = Vec::new();
    reader.walk(id(data.get("root")), ROOT, &mut found, 0);
    // The one nearest to the crate's root has a name to itself.
    let mut types: Vec<(String, String)> = reader.public.iter().filter(|(id, _)| reader.is_type(id)).map(|(id, path)| (id.clone(), path.clone())).collect();
    types.sort_by_key(|(_, path)| (path.matches("::").count(), path.clone()));
    let mut taken = BTreeSet::new();
    for (id, path) in types {
        let parts: Vec<&str> = path.split("::").collect();
        let plain = camel(parts[parts.len() - 1]);
        let folder = if parts.len() > 2 { camel(parts[parts.len() - 2]) } else { camel(&library.replace(['-', '.'], "_")) };
        let mut name = plain.clone();
        while known(&name) || taken.contains(&name) {
            // `rust_decimal` has a `Decimal`: RustDecimal says it all.
            name = if name == plain && folder != plain && folder.ends_with(&plain) { folder.clone() } else { format!("{folder}{name}") };
        }
        taken.insert(name.clone());
        reader.names.insert(id, name);
    }
    let all = reader.all(found);
    if form > TRIED && all.types.is_empty() && all.functions.is_empty() {
        return Err("This Rust describes a crate in a new way that Lidra cannot read yet. Rust 1.100 is the newest it was tried with.\n  try: rustup default 1.100".into());
    }
    Ok(all)
}

impl<'d> Reader<'d> {
    fn item(&self, id: &str) -> Option<(&'d Data, &'d str, &'d Data)> {
        let item = *self.index.get(id)?;
        let (kind, inner) = one(item.get("inner")?);
        Some((item, kind, inner))
    }

    fn is_type(&self, id: &str) -> bool {
        match self.item(id) {
            Some((_, kind, _)) => matches!(kind, "struct" | "enum" | "union"),
            None => self.paths.get(id).is_some_and(|path| matches!(text(path, "kind"), "struct" | "enum" | "union")),
        }
    }

    /// Finds the shortest public way to everything, and the functions that stand alone.
    fn walk(&mut self, at: &str, path: &str, found: &mut Vec<String>, deep: usize) {
        if deep > 12 {
            return;
        }
        let Some((_, kind, inner)) = self.item(at) else { return };
        let shorter = self.public.get(at).is_none_or(|old| path.matches("::").count() < old.matches("::").count());
        if !shorter {
            return;
        }
        self.public.insert(at.to_string(), path.to_string());
        if kind == "function" && !found.iter().any(|known| known == at) {
            found.push(at.to_string());
        }
        if kind != "module" {
            return;
        }
        for child in list(inner.get("items")) {
            let child = id(Some(child));
            let Some((item, kind, inner)) = self.item(child) else { continue };
            if item.get("visibility").and_then(Data::text) != Some("public") {
                continue;
            }
            if kind != "use" {
                self.walk(child, &format!("{path}::{}", text(item, "name")), found, deep + 1);
                continue;
            }
            let of = id(inner.get("id"));
            let name = text(inner, "name");
            if !is(inner, "is_glob") {
                if self.item(of).is_none() && self.is_type(of) {
                    self.public.entry(of.to_string()).or_insert(format!("{path}::{name}"));
                }
                self.walk(of, &format!("{path}::{name}"), found, deep + 1);
            } else if let Some((_, "module", inner)) = self.item(of) {
                // What it holds is there under this path too.
                for item in list(inner.get("items")) {
                    let item = id(Some(item));
                    let Some((of, kind, _)) = self.item(item) else { continue };
                    if kind != "use" && of.get("visibility").and_then(Data::text) == Some("public") {
                        self.walk(item, &format!("{path}::{}", text(of, "name")), found, deep + 1);
                    }
                }
            }
        }
    }

    fn all(&self, found: Vec<String>) -> Crate {
        let mut made = Crate::default();
        let mut ids: Vec<(&String, &String)> = self.names.iter().collect();
        ids.sort_by_key(|(_, name)| name.as_str());
        for (id, name) in ids {
            if let Some(why) = self.dropped.get(name) {
                made.closed.push((String::new(), name.clone(), why.clone()));
                continue;
            }
            let path = self.public[id].clone();
            let Some((_, kind, inner)) = self.item(id) else {
                made.types.push(Made { name: name.clone(), rust: path.clone(), path, body: Body::Held, copies: false });
                continue;
            };
            if let Some(param) = generics(inner).iter().find(|param| !is_lifetime(param)) {
                made.closed.push((String::new(), name.clone(), format!("each use of it would have to name {}, a type of its own", text(param, "name"))));
                continue;
            }
            let rust = self.whole(&path, inner);
            let body = self.body(id, name, kind, inner, 0);
            self.functions_of(id, name, &rust, &path, inner, &body, &mut made);
            made.types.push(Made { name: name.clone(), copies: self.has(id, "Clone"), rust, path, body });
        }
        for id in found {
            let Some((item, _, inner)) = self.item(&id) else { continue };
            self.add(item, inner, None, &self.public[&id].clone(), &mut made);
        }
        self.on_others(&mut made);
        for (name, fields) in self.grouped.borrow().iter() {
            made.types.push(Made { name: name.clone(), rust: String::new(), path: String::new(), body: Body::Record(fields.clone()), copies: true });
        }
        made.functions.retain(|function| {
            let why = function.uses.iter().find_map(|name| self.dropped.get(name)).or(self.dropped.get(&key(function)));
            if let Some(why) = why {
                made.closed.push((function.on.clone(), function.name.clone(), why.clone()));
            }
            why.is_none()
        });
        let mut seen = BTreeSet::new();
        made.functions.retain(|function| seen.insert(key(function)));
        made
    }

    /// What the crate's traits add to types that are not its own, as functions that take
    /// the value first, and its constants, as functions that take nothing.
    // @spec RUST-015
    fn on_others(&self, made: &mut Crate) {
        for (id, path) in &self.public {
            let Some((item, kind, inner)) = self.item(id) else { continue };
            if kind == "constant" || kind == "static" {
                let theirs = text(item, "name");
                let name = own(&theirs.to_lowercase());
                let place = Place { gives: true, group: camel(&name), ..Place::default() };
                if let Ok(of) = self.kind(inner.get("type").unwrap_or(&Data::Null), &place) {
                    if !of.reads && !of.kind.is_empty() {
                        let call = if kind == "static" { format!("&{path}") } else { path.clone() };
                        made.functions.push(Function { on: String::new(), of: false, name, theirs: theirs.into(), inputs: vec![], gives: Some(of.kind), holds: !of.uses.is_empty(), borrows: of.borrows || kind == "static", attaches: false, leaks: false, call, fault: None, reads: false, item_fault: None, uses: of.uses, asks: false, waits: false });
                    }
                }
            }
            if kind != "trait" || list(inner.get("generics").and_then(|of| of.get("params"))).iter().any(|param| !is_lifetime(param)) {
                continue;
            }
            for of in list(inner.get("implementations")).iter().filter_map(|of| self.item(self::id(Some(of)))).map(|(_, _, of)| of) {
                let Some((what, at)) = of.get("for").map(one) else { continue };
                let place = Place::default();
                let text_like = what == "primitive" && at.text() == Some("str");
                let Ok(shown) = (if text_like { Ok(Shown { rust: "str".into(), kind: "Text".into(), ..Shown::default() }) } else { self.kind(of.get("for").unwrap_or(&Data::Null), &place) }) else { continue };
                // The crate's own types have them already.
                if !shown.uses.is_empty() || shown.kind.is_empty() || !generics(of).iter().all(is_lifetime) {
                    continue;
                }
                for item in list(inner.get("items")).iter().filter_map(|item| self.item(self::id(Some(item)))).filter(|(_, kind, _)| *kind == "function") {
                    let (item, _, of) = item;
                    let theirs = text(item, "name");
                    let Ok(mut function) = self.function(theirs, of, Some((&shown, &[])), &format!("<{} as {path}>::{theirs}", shown.rust), false) else { continue };
                    function.on = String::new();
                    function.of = false;
                    if let Some(first) = function.inputs.iter_mut().find(|input| input.name == "self") {
                        first.name = "value".into();
                    }
                    if !made.functions.iter().any(|known| known.on.is_empty() && known.name == function.name) {
                        made.functions.push(function);
                    }
                }
            }
        }
    }

    // ---- Functions ----
}

fn is_iterator(traits: &[&Data]) -> bool {
    traits.iter().filter_map(|of| of.get("trait")).any(|of| last(text(of, "path")).ends_with("Iterator") && last(text(of, "path")) != "IntoIterator")
}

/// Whether a type names one of these lifetimes.
fn names_one(of: &Data, lifetimes: &[&str]) -> bool {
    match of {
        Data::Fields(fields) => fields.iter().any(|(name, of)| name == "lifetime" && of.text().is_some_and(|of| lifetimes.contains(&of)) || names_one(of, lifetimes)),
        Data::Items(items) => items.iter().any(|of| names_one(of, lifetimes)),
        _ => false,
    }
}

/// What a function is called, for the bridge and for the program.
pub fn key(function: &Function) -> String {
    if function.on.is_empty() { function.name.clone() } else { format!("{}.{}", function.on, function.name) }
}

/// A type as Rust writes it, for a reader.
fn said(of: &Data) -> String {
    let (what, inner) = one(of);
    let many = |of: &[Data]| of.iter().map(said).collect::<Vec<_>>().join(", ");
    let bounds = |of: &[Data]| of.iter().filter_map(|bound| bound.get("trait_bound").unwrap_or(bound).get("trait")).map(path_said).collect::<Vec<_>>().join(" + ");
    match what {
        "primitive" | "generic" => inner.text().unwrap_or_default().into(),
        "tuple" => format!("({})", many(list(Some(inner)))),
        "slice" => format!("[{}]", said(inner)),
        "array" => format!("[{}; {}]", said(inner.get("type").unwrap_or(&Data::Null)), text(inner, "len")),
        "borrowed_ref" => format!("&{}{}", if is(inner, "is_mutable") { "mut " } else { "" }, said(inner.get("type").unwrap_or(&Data::Null))),
        "impl_trait" => format!("impl {}", bounds(list(Some(inner)))),
        "dyn_trait" => format!("dyn {}", bounds(list(inner.get("traits")))),
        "resolved_path" => path_said(inner),
        "qualified_path" => format!("{}::{}", said(inner.get("self_type").unwrap_or(&Data::Null)), text(inner, "name")),
        "function_pointer" => "a function".into(),
        "raw_pointer" => "a pointer".into(),
        _ => what.into(),
    }
}

fn path_said(path: &Data) -> String {
    let args: Vec<String> = inside(path).into_iter().map(said).collect();
    let name = last(text(path, "path"));
    if args.is_empty() { name.into() } else { format!("{name}<{}>", args.join(", ")) }
}
