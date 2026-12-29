//! Writes the typings of libraries from their own types: asks what a library offers,
//! and picks what the program's calls use of it.

use crate::compiler::ast::lex::{lex, Kind, Piece, WORDS};
use crate::languages::imports::packages;
use crate::compiler::ast::reader::{self, Mark, Shape, Typings};
use crate::compiler::ast::source::{Files, Span};
use crate::compiler::ast::tree::{Form, ItemKind, Library};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod ask;
mod differs;
mod page;
mod shapes;
pub use ask::*;
pub use differs::*;
pub use page::*;
pub use shapes::*;

/// What asks TypeScript.
const TYPER: &str = include_str!("../js/helper/typer.cjs");
/// The last TypeScript whose types a program can ask for: from 7 on, only its own can.
const TYPESCRIPT: [&str; 2] = ["typescript@6.0.3", "@types/node@22.20.8"];

// ---- What a library offers ----

#[derive(Default, Debug)]
pub struct Offer {
    /// Whether it was worked out from the library's code.
    pub guessed: bool,
    pub types: Vec<(String, Body)>,
    /// The types that another package has, with its name.
    pub from: Vec<(String, String)>,
    pub shapes: Vec<Offered>,
    /// The names it does not have, each with those it has.
    pub lacks: Vec<(String, Vec<String>)>,
    /// The package that the types come from, where that is not the library's own.
    pub by: Option<String>,
    /// What it has and Lidra cannot call: its type, its name, and why.
    pub closed: Vec<(String, String, String)>,
    /// The module of a Python package that all this is in, where its name does not say it.
    pub module: Option<String>,
    /// The names that several modules have, each with those modules.
    pub several: Vec<(String, Vec<String>)>,
    /// The modules to choose from, where the package itself offers nothing.
    pub modules: Vec<String>,
    /// The types whose own name would not do, each with the library's whole name for it.
    pub whole: Vec<(String, String)>,
    /// The types that something is called on when their last holder lets go.
    pub freed: Vec<(String, String)>,
}

/// What a type of a library is.
#[derive(Debug, PartialEq)]
pub enum Body {
    /// It stays in the library.
    Held,
    /// Each field, and its type.
    Record(Vec<(String, String)>),
    Cases(Vec<(String, Vec<(String, String)>)>),
}

impl Offer {
    /// A type as a typings file has it.
    fn text(&self, name: &str, body: &Body) -> String {
        let mut text = body.text(name);
        // @spec JAVA-006
        if let Some((_, whole)) = self.whole.iter().find(|(known, _)| known == name) {
            text = text.replacen(name, &format!("{name} \"{whole}\""), 1);
        }
        if let Some((_, by)) = self.freed.iter().find(|(known, _)| known == name) {
            text += &format!(" freed by {by}");
        }
        match self.from.iter().find(|(known, _)| known == name) {
            Some((_, from)) => text.replacen(name, &format!("{name} from \"{from}\""), 1),
            None => text,
        }
    }
}

impl Body {
    fn fields(&self) -> Vec<&(String, String)> {
        match self {
            Body::Held => vec![],
            Body::Record(fields) => fields.iter().collect(),
            Body::Cases(cases) => cases.iter().flat_map(|(_, fields)| fields).collect(),
        }
    }

    /// The type as a typings file has it.
    fn text(&self, name: &str) -> String {
        match self {
            Body::Held => format!("type {name}"),
            Body::Record(fields) => format!("type {name} {{\n{}}}", fields.iter().map(|(field, kind)| format!("  {field}: {kind}\n")).collect::<String>()),
            Body::Cases(cases) => {
                let one = |(case, fields): &(String, Vec<(String, String)>)| {
                    let fields: Vec<String> = fields.iter().map(|(field, kind)| format!("{field}: {kind}")).collect();
                    if fields.is_empty() { case.clone() } else { format!("{case}({})", fields.join(", ")) }
                };
                let all: Vec<String> = cases.iter().map(one).collect();
                let flat = format!("type {name} = {}", all.join(" | "));
                if flat.chars().count() <= 100 { flat } else { format!("type {name} =\n  | {}", all.join("\n  | ")) }
            }
        }
    }
}

/// One way to call a function of a library.
#[derive(Debug)]
pub struct Offered {
    pub guessed: bool,
    /// The types that each call says anew.
    pub generics: Vec<String>,
    pub on: String,
    /// Whether it belongs to the type itself, and is not called on a value of it.
    pub of: bool,
    pub name: String,
    pub theirs: String,
    pub inputs: Vec<Input>,
    pub gives: Option<String>,
}

#[derive(Debug)]
pub struct Input {
    pub name: String,
    pub theirs: String,
    pub how: How,
    /// The kinds of value that it takes, the likeliest first.
    pub kinds: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum How {
    Needed,
    /// It is needed too, and the library takes it by its name.
    Named,
    /// The library writes to it, and that is the call's result.
    Out,
    /// It can be left out.
    Open,
    /// It can be left out, and a call that gives it may leave its name out too.
    Either,
    /// The library takes any number of them, one by one.
    Each,
    /// The same, and none will do too.
    Some,
    Option,
}

/// Where a library was found.
pub enum Home {
    /// The folder of the JavaScript packages.
    JavaScript(PathBuf),
    /// The same for Python, with the program's own files.
    Python(PathBuf),
    /// The same for Java, with the types that the program has from any library of it.
    Java(PathBuf, Vec<String>),
    Rust(crate::languages::rust::crates::Found),
    Go(crate::languages::go::modules::Found),
}

impl Home {
    /// What stands for this version of the library.
    pub fn print(&self) -> String {
        match self {
            Home::JavaScript(folder) | Home::Python(folder) | Home::Java(folder, _) => folder.display().to_string(),
            Home::Rust(found) => found.print.clone(),
            Home::Go(found) => found.print.clone(),
        }
    }

    /// What a library has and Lidra cannot call: its type, its name, and why.
    pub fn closed(&self, library: &Library) -> Result<Vec<(String, String, String)>, String> {
        Ok(match self {
            Home::JavaScript(_) | Home::Python(_) | Home::Java(..) => vec![],
            Home::Rust(found) => found.offer(&[]).closed,
            Home::Go(found) => found.offer(&library.name, &[])?.closed,
        })
    }
}

// ---- What a program uses of a library ----

/// What a program wants of a library and its typings cannot have. With neither, the
/// library has no types.
#[derive(Default)]
pub struct Lacks {
    /// The names it does not have, each with those it has.
    pub names: Vec<(String, Vec<String>)>,
    /// The names that are not in one module with the others, each with the modules.
    pub several: Vec<(String, Vec<String>)>,
}

/// Says in which modules of a package a name is, or which classes of Java have it, and how to say which is meant.
// @spec PY-003
pub fn in_modules(library: &Library, name: &str, modules: &[String]) -> (String, String) {
    // @spec JAVA-006
    if library.language == "java" {
        let head = format!("typings for java \"{}\"", library.name);
        return (format!("{} has several classes called {name}: {}", library.name, modules.join(", ")), format!("say which in {}, under its line {head}: type {name} \"{}\"", packages::typings_file("java", &library.name), modules[0]));
    }
    let says = match modules {
        [one] => format!("{name} is in {one}, and another name of this import is not"),
        _ => format!("several modules of {} have {name}: {}", library.name, modules.join(", ")),
    };
    (says, format!("try: from python \"{}\" module \"{}\"", library.name, modules[0]))
}

/// Everything about one library that is needed to write its typings.
pub struct Work<'w> {
    pub library: &'w Library,
    /// The names that imports want and the file does not have.
    pub wanted: Vec<String>,
    pub page: Page,
    /// The program's own files.
    pub texts: Vec<&'w str>,
    /// The names that imports give the library's names.
    pub renamed: Vec<(String, String)>,
}

impl Work<'_> {
    fn calls(&self) -> Vec<Call> {
        let mut calls = Vec::new();
        self.texts.iter().for_each(|text| calls_in(text, 0, 0, text.len(), &mut calls));
        for call in &mut calls {
            if let Some((theirs, _)) = self.renamed.iter().find(|(_, ours)| *ours == call.name) {
                call.name = theirs.clone();
            }
            if reader::is_native(&self.library.language) && !call.on && (self.page.holds(&call.name) || self.wanted.contains(&call.name)) && call.name.starts_with(char::is_uppercase) {
                call.makes = Some(std::mem::replace(&mut call.name, "new".into()));
                call.on = true;
            }
        }
        calls
    }

    /// The calls on a value whose function the library has, and Lidra cannot call. `own`
    /// gives the files of the program that `texts` came from.
    // @spec RUST-008
    pub fn shut(&self, own: &[usize], shared: &[String], closed: &[(String, String, String)]) -> Vec<(Span, String)> {
        // What the program calls on a type of another package is that one's to answer for.
        let types: Vec<String> = self.page.types().into_iter().filter(|name| !shared.contains(name)).collect();
        let mut found = Vec::new();
        for (text, file) in self.texts.iter().zip(own) {
            let mut calls = Vec::new();
            calls_in(text, *file, 0, text.len(), &mut calls);
            for call in calls.iter().filter(|call| call.on && !self.page.shapes.iter().any(|shape| shape.name == call.name) && !self.knows(&call.name)) {
                if let Some((on, _, why)) = closed.iter().find(|(on, name, _)| types.contains(on) && *name == call.name) {
                    found.push((call.span, closed_on(self.library, on, &call.name, why)));
                }
            }
        }
        found
    }

    /// Whether Lidra or the program has a function of this name on some type.
    fn knows(&self, name: &str) -> bool {
        let end = format!(".{name}");
        let has = |text: &str| text.lines().any(|line| line.split(['(', '<', ' ']).any(|word| word.ends_with(&end)) && line.contains("fn "));
        has(crate::LIBRARY) || self.texts.iter().any(|text| has(text))
    }

    /// Whether the program may use something of the library that its typings do not have.
    /// Lidra's own functions count too, since a type of the library can have one of the
    /// same name.
    pub fn is_needed(&self) -> bool {
        !self.wanted.is_empty()
            || self.calls().iter().any(|call| {
                if let Some(made) = &call.makes {
                    return self.page.holds(made) && !self.page.shapes.iter().any(|shape| shape.on == *made && shape.name == "new");
                }
                let mut of_it = self.page.shapes.iter().filter(|shape| shape.name == call.name && shape.on.is_empty() != call.on).peekable();
                match of_it.peek() {
                    Some(_) => of_it.any(|shape| call.named.iter().any(|name| !shape.params.iter().any(|param| param.name == *name))),
                    None => if call.on { !self.page.types().is_empty() } else { self.library.language == "java" && self.page.has_type(&call.name) },
                }
            })
    }

    /// Takes out the lines that were guessed, so that they are written anew. Gives whether
    /// the library has better to offer, or another version.
    // @spec TYPING-006
    pub fn renew(&mut self, home: &Home) -> Result<bool, String> {
        let guessed: Vec<Line> = self.page.shapes.iter().filter(|line| line.mark == "guess").cloned().collect();
        if guessed.is_empty() {
            return Ok(false);
        }
        self.wanted.extend(guessed.iter().filter(|line| line.on.is_empty()).map(|line| line.name.clone()));
        let names = self.wanted.clone();
        let offer = offer_or_guess(home, self.library, &names, &BTreeSet::new())?;
        // What it no longer has stays, for the checker to speak of.
        if offer.is_none_or(|offer| !offer.lacks.is_empty()) {
            return Ok(false);
        }
        self.page.shapes.retain(|line| line.mark != "guess");
        Ok(true)
    }

    /// Lets each guessed input take what the program's calls give, where the guess
    /// stands in their way. Says which these are.
    // @spec TYPING-010
    pub fn loosened(&self, mut troubles: impl FnMut(&str) -> usize) -> Option<(Page, Vec<(usize, String)>)> {
        let mut page = self.page.clone();
        let mut least = troubles(&page.text());
        let mut said = Vec::new();
        for at in 0..page.shapes.len() {
            if page.shapes[at].mark != "guess" {
                continue;
            }
            for place in 0..page.shapes[at].params.len() {
                let param = &mut page.shapes[at].params[place];
                let (name, kind) = (param.name.clone(), std::mem::replace(&mut param.kind, "Any".into()));
                let count = if least == 0 || kind == "Any" { usize::MAX } else { troubles(&page.text()) };
                if count < least {
                    least = count;
                    let line = &page.shapes[at];
                    said.push((at, format!("{}'s {name} was a guess, {kind}, and a call gives something else, so its line now says Any", line.name)));
                } else {
                    page.shapes[at].params[place].kind = kind;
                }
            }
        }
        (!said.is_empty()).then_some((page, said))
    }

    /// The library's typings with what the program uses. `troubles` says how many
    /// problems the program has with a text for them.
    // @spec IMP-001, IMP-002, IMP-003, JS-003
    pub fn written(self, home: &Home, mut troubles: impl FnMut(&str) -> usize) -> Result<Result<String, Lacks>, String> {
        let calls = self.calls();
        let called: BTreeSet<String> = calls.iter().filter(|call| call.on).map(|call| call.name.clone()).collect();
        let mut names = self.wanted.clone();
        names.extend(self.page.shapes.iter().filter(|shape| shape.on.is_empty()).map(|shape| shape.name.clone()));
        names.extend(self.page.asked());
        names.sort();
        names.dedup();
        let Some(offer) = offer_or_guess(home, self.library, &names, &called)? else { return Ok(Err(Lacks::default())) };
        if !offer.several.is_empty() {
            return Ok(Err(Lacks { names: vec![], several: offer.several }));
        }
        let lacks: Vec<(String, Vec<String>)> = offer.lacks.iter().filter(|(name, _)| self.wanted.contains(name)).cloned().collect();
        if !lacks.is_empty() {
            return Ok(Err(Lacks { names: lacks, several: vec![] }));
        }
        let mut page = self.page;
        if page.head.is_empty() {
            page.head = Page::new(self.library, offer.by.as_deref(), offer.module.as_deref()).head;
        }
        add_inputs(&mut page, &offer, &calls);

        // Each function that is wanted, and then those of the types that these name.
        let mut best = usize::MAX;
        let mut free: Vec<String> = self.wanted.iter().filter(|name| offer.shapes.iter().any(|shape| shape.on.is_empty() && shape.name == **name)).cloned().collect();
        // Nearly every class of Java can be made, and few are.
        if self.library.language == "java" {
            free = offer.shapes.iter().filter(|shape| shape.on.is_empty() && calls.iter().any(|call| !call.on && call.name == shape.name) && !page.shapes.iter().any(|line| line.on.is_empty() && line.name == shape.name)).map(|shape| shape.name.clone()).collect();
            free.dedup();
        }
        for name in &free {
            best = pick(&mut page, &offer, &calls, "", name, &self.wanted, &mut troubles);
        }
        page.add_types(&offer, &self.wanted);
        let mut at = 0;
        while let Some(of) = page.types().into_iter().nth(at) {
            at += 1;
            let mut done: Vec<String> = page.shapes.iter().filter(|shape| shape.on == of).map(|shape| shape.name.clone()).collect();
            for shape in offer.shapes.iter().filter(|shape| shape.on == of) {
                if called.contains(&shape.name) && !done.contains(&shape.name) {
                    done.push(shape.name.clone());
                    best = pick(&mut page, &offer, &calls, &of, &shape.name, &self.wanted, &mut troubles);
                    page.add_types(&offer, &[]);
                }
            }
        }
        // A name after a dot may belong to something else altogether.
        for at in (0..page.shapes.len()).rev() {
            if page.shapes[at].on.is_empty() || page.shapes.iter().filter(|shape| shape.name == page.shapes[at].name).count() < 2 && best > 0 {
                continue;
            }
            let line = page.shapes.remove(at);
            if troubles(&page.text()) > best || !matches!(line.mark.as_str(), "" | "guess") {
                page.shapes.insert(at, line);
            }
        }
        Ok(Ok(page.text()))
    }
}
