//! `lidra guide`: the pages of the agent kit, the library's own words, and examples.
//! Its design is in docs/intent/kit.

use crate::compiler::ast::problem::closest;
use crate::compiler::ast::tree::{self, ItemKind, TypeDefKind};
use crate::compiler::check::world::ACCESS;
use crate::LIBRARY;

const GUIDE: &str = include_str!("../../kit/guide.md");
const SCREENS: &str = include_str!("../../kit/screens.md");
/// What is in `system`.
const SYSTEM: &str = include_str!("../../kit/system.md");
const TESTS: &str = include_str!("../../kit/tests.md");
const LIBRARIES: &str = include_str!("../../kit/libraries.md");
const PACKAGES: &str = include_str!("../../kit/packages.md");
/// The steps for settling what a library's types are, for any model or person.
const TYPINGS: &str = include_str!("../../kit/typings-agent.md");

/// What Lidra itself makes, what a declaration does not say, and the words of the
/// language, each under its name in brackets.
const NOTES: &str = include_str!("../../kit/notes.txt");

const EXAMPLES: [(&str, &str); 17] = [
    ("hello", include_str!("../../examples/hello.lid")),
    ("calculator", include_str!("../../examples/calculator.lid")),
    ("word_count", include_str!("../../examples/word_count.lid")),
    ("numbered", include_str!("../../examples/numbered.lid")),
    ("sums", include_str!("../../examples/sums.lid")),
    ("todo", include_str!("../../examples/todo.lid")),
    ("links", include_str!("../../examples/links.lid")),
    ("calculator_screen", include_str!("../../examples/calculator_screen.lid")),
    ("todo_screen", include_str!("../../examples/todo_screen.lid")),
    ("journal", include_str!("../../examples/journal.lid")),
    ("headlines", include_str!("../../examples/headlines.lid")),
    ("pinboard", include_str!("../../examples/pinboard.lid")),
    ("rainfall", include_str!("../../examples/rainfall.lid")),
    ("catch", include_str!("../../examples/catch.lid")),
    ("stations", include_str!("../../examples/stations.lid")),
    ("invoices", include_str!("../../examples/invoices.lid")),
    ("reading_list", include_str!("../../examples/reading_list.lid")),
];

/// The guide, or what it says about one word. An error when there is no such word.
// @spec KIT-001, KIT-004, KIT-005, KIT-010, KIT-011, KIT-012, KIT-013, KIT-014, KIT-015, KIT-016
pub fn guide(word: Option<&str>) -> Result<String, String> {
    let Some(word) = word else { return Ok(GUIDE.into()) };
    if word == "screens" {
        return Ok(SCREENS.into());
    }
    // @spec ACCESS-005
    if word == "system" {
        return Ok(SYSTEM.into());
    }
    // @spec KIT-006
    if word == "tests" {
        return Ok(TESTS.into());
    }
    // @spec TYPING-033
    if word == "libraries" {
        return Ok(LIBRARIES.into());
    }
    // @spec KIT-007
    if word == "packages" {
        return Ok(PACKAGES.into());
    }
    if word == "typings" {
        return Ok(TYPINGS.into());
    }
    if let Some((_, code)) = EXAMPLES.iter().find(|(name, _)| *name == word) {
        return Ok((*code).into());
    }
    let library = Library::read();
    library.about(word.strip_prefix("system.").unwrap_or(word)).ok_or_else(|| library.nothing_called(word))
}

/// One declaration of the library, without what is inside a function.
struct Declared {
    /// `type`, `view`, `error`, `fn` and so on.
    kind: &'static str,
    /// The type that a function is on, if it is on one.
    on: Option<String>,
    name: String,
    exported: bool,
    /// As a program would see it.
    shown: String,
    /// The same with the type it is on.
    whole: String,
}

struct Library(Vec<Declared>);

impl Library {
    fn read() -> Library {
        let mut items: Vec<String> = vec![];
        for line in LIBRARY.lines().filter(|line| !line.is_empty()) {
            match items.last_mut() {
                Some(item) if line.starts_with([' ', '}', ')']) => *item += &format!("\n{line}"),
                _ => items.push(line.into()),
            }
        }
        let as_written = |it: Declared| Declared { shown: with_system(&it.shown), whole: with_system(&it.whole), ..it };
        Library(items.iter().filter_map(|item| declared(item)).map(as_written).collect())
    }

    /// The names a program can use, of one kind.
    fn names<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a str> {
        self.0.iter().filter(move |it| it.kind == kind && it.exported && it.on.is_none()).map(|it| it.name.as_str())
    }

    /// The types that Lidra has without declaring them.
    fn basic(&self) -> Vec<&str> {
        let mut basic: Vec<&str> = vec![];
        for on in self.0.iter().filter_map(|it| it.on.as_deref()) {
            if !basic.contains(&on) && !self.0.iter().any(|it| it.kind == "type" && it.name == on) {
                basic.push(on);
            }
        }
        basic
    }

    /// A type, another name, a function by itself, or a word of the language.
    fn about(&self, word: &str) -> Option<String> {
        let (on, member) = word.split_once('.').map_or((None, word), |(on, member)| (Some(on), member));
        let member = member.trim_end_matches("()");
        let declared = if on.is_none() { self.declared(word) } else { None };
        let mut told = declared.unwrap_or_default();
        if told.is_empty() {
            let types: Vec<&str> = self.basic().into_iter().chain(self.names("type")).collect();
            let fits = |of: &str| types.contains(&of) && on.is_none_or(|on| on == of);
            for it in self.0.iter().filter(|it| it.name == member && it.on.as_deref().is_some_and(fits)) {
                told += &format!("{}\n", it.whole);
            }
        }
        told += &note(member);
        Some(told).filter(|told| !told.is_empty())
    }

    /// A name that the library exports, or a basic type, and all that is on it.
    fn declared(&self, word: &str) -> Option<String> {
        let start = match self.0.iter().find(|it| it.exported && it.on.is_none() && it.name == word) {
            // What a pool and a Ref hold is their own business.
            Some(_) if word == "Pool" => "export type Pool<T>\n  .count -> Int".into(),
            Some(_) if word == "Ref" => "export type Ref<T>".into(),
            Some(_) if word == "Rank" => "export type Rank<T>".into(),
            Some(it) => it.shown.clone(),
            None if self.basic().contains(&word) => format!("type {word}"),
            None => return None,
        };
        // Some are written once for each kind of item. The general one says most, and then
        // the one for whole numbers.
        let mut here: Vec<&Declared> = vec![];
        for it in self.0.iter().filter(|it| it.on.as_deref() == Some(word)) {
            let rank = |it: &Declared| if it.shown.starts_with('.') { 0 } else { 1 + u8::from(!it.shown.contains("<Int>.")) };
            match here.iter_mut().find(|other| other.name == it.name) {
                Some(other) if rank(it) < rank(other) => *other = it,
                Some(_) => {}
                None => here.push(it),
            }
        }
        Some(here.iter().fold(start + "\n", |lines, it| lines + "  " + &it.shown + "\n"))
    }

    fn nothing_called(&self, word: &str) -> String {
        let types: Vec<&str> = self.basic().into_iter().chain(self.names("type")).collect();
        let elements: Vec<&str> = self.names("view").collect();
        let errors: Vec<&str> = self.names("error").collect();
        let others: Vec<&str> = self.names("fn").collect();
        let examples: Vec<&str> = EXAMPLES.iter().map(|(name, _)| *name).collect();
        let known = [&types, &elements, &errors, &others, &examples].into_iter().flatten().copied();
        let near = closest(word, known).map_or(String::new(), |name| format!("  try: lidra guide {name}\n"));
        format!(
            "Lidra has nothing called {word}.\n{near}Pages: system screens tests libraries typings\nTypes: {}\nElements: {}\nErrors: {}\nFunctions: {}\nExamples: {}",
            types.join(" "), elements.join(" "), errors.join(" "), others.join(" "), examples.join(" "),
        )
    }
}

/// What the notes say about a name, or nothing.
fn note(name: &str) -> String {
    let start = format!("[{name}]\n");
    let lines = NOTES.split_inclusive('\n').skip_while(|line| *line != start).skip(1);
    lines.take_while(|line| !(line.starts_with('[') && line.ends_with("]\n") && !line.contains(' '))).collect()
}

/// Reads one declaration. The library is ours, so its lines always have this form.
fn declared(item: &str) -> Option<Declared> {
    let exported = item.starts_with("export ");
    let rest = item.strip_prefix("export ").unwrap_or(item);
    let rest = rest.strip_prefix("recursive ").unwrap_or(rest);
    let kind = ["type", "error", "view", "fn"].into_iter().find(|kind| rest.starts_with(&format!("{kind} ")))?;
    let after = &rest[kind.len() + 1..];
    if kind == "type" || kind == "error" {
        let shown = item.strip_suffix(" native").unwrap_or(item).to_string();
        return Some(Declared { kind, on: None, name: first_name(after), exported, whole: shown.clone(), shown });
    }
    // Only what stands before the body, on one line.
    let end = item.find(" native \"").or(item.find(" {")).unwrap_or(item.len());
    let mut shown: String = item[..end].lines().map(str::trim).collect::<Vec<_>>().join(" ");
    if kind == "fn" {
        let after = &shown[shown.find("fn ")? + 3..];
        let name = first_name(after);
        // A mock access is written `mock_files` here, and `Files.mock` in a program.
        if name.starts_with("mock_") && !after.contains("self: ") {
            let of = first_name(after.rsplit(" -> ").next()?);
            shown = format!("{of}.mock{}", &after[name.len()..]);
            return Some(Declared { kind, on: Some(of), name: "mock".into(), exported, whole: shown.clone(), shown });
        }
        if let Some(dot) = after.find('.').filter(|dot| after[..*dot].starts_with(char::is_uppercase) && !after[..*dot].contains('(')) {
            let on = first_name(after);
            let made = after[dot..].strip_prefix("..");
            let name = first_name(made.unwrap_or(&after[dot + 1..]));
            let general = matches!(&after[on.len()..dot], "" | "<T>" | "<K, V>");
            let shown = match made {
                Some(made) => format!("{on}.{made}"),
                None if general => after[dot..].into(),
                None => after.into(),
            };
            let whole = made.map_or(after.into(), |made| format!("{on}.{made}"));
            return Some(Declared { kind, on: Some(on), name, exported, shown, whole });
        }
    }
    Some(Declared { kind, on: None, name: first_name(shown.split(&format!("{kind} ")).nth(1)?), exported, whole: shown.clone(), shown })
}

/// Puts `system.` before each kind of access, as a program writes it.
// @spec ACCESS-001
fn with_system(shown: &str) -> String {
    let mut made = String::new();
    for part in shown.split_inclusive(|letter: char| !letter.is_alphanumeric() && letter != '_') {
        let word = part.trim_end_matches(|letter: char| !letter.is_alphanumeric() && letter != '_');
        if ACCESS.contains(&word) {
            made += "system.";
        }
        made += part;
    }
    made
}

fn first_name(text: &str) -> String {
    text.chars().take_while(|letter| letter.is_alphanumeric() || *letter == '_').collect()
}

/// What the guide says of a word, and what the program in this folder has under it.
// @spec REUSE-021
pub fn told(word: Option<&str>) -> Result<String, String> {
    let told = guide(word);
    let offered = word.filter(|word| word.starts_with(|first: char| first.is_uppercase())).map(offered).unwrap_or_default();
    match told {
        Ok(told) if offered.is_empty() => Ok(told),
        Ok(told) => Ok(format!("{}\n\n{offered}", told.trim_end())),
        Err(_) if !offered.is_empty() => Ok(offered),
        Err(why) => Err(why),
    }
}

/// The records of this name in this folder's files, and what works on whatever
/// includes them.
fn offered(word: &str) -> String {
    let mut names: Vec<_> = std::fs::read_dir(".").into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|end| end == "lid")).collect();
    names.sort();
    let files: Vec<(String, tree::File)> = names.iter().filter_map(|path| std::fs::read_to_string(path).ok()).map(|code| {
        let tree = crate::compiler::ast::reader::read(&code, 0, false).0;
        (code, tree)
    }).collect();
    let items = || files.iter().flat_map(|(code, tree)| tree.items.iter().map(move |item| (code.as_str(), &item.kind)));
    let types = |name: &str| items().filter_map(|(code, kind)| if let ItemKind::Type(def) = kind { Some((code, def)) } else { None }).find(|(_, def)| def.name.text == name && matches!(def.kind, TypeDefKind::Record(_)));
    // The type, and then each that it includes.
    let mut wanted = vec![word.to_string()];
    let mut told = String::new();
    let mut at = 0;
    while let Some(name) = wanted.get(at).cloned() {
        at += 1;
        let Some((code, def)) = types(&name) else { continue };
        told += &format!("{}\n", crate::compiler::ast::layout::type_shown(code, def));
        for (_, part) in &def.includes {
            if !wanted.contains(&part.text) {
                wanted.push(part.text.clone());
            }
        }
    }
    let mut works = String::new();
    let mut within = Vec::new();
    for (code, kind) in items() {
        match kind {
            ItemKind::Function(function) if function.generics.iter().any(|generic| generic.promises.iter().any(|promise| promise.text == word)) => works += &format!("{}\n", crate::compiler::ast::layout::heading(code, function)),
            ItemKind::Type(def) if def.includes.iter().any(|(_, part)| part.text == word) => within.push(def.name.text.as_str()),
            _ => {}
        }
    }
    if !works.is_empty() {
        told += &format!("\n{works}");
    }
    if !within.is_empty() {
        told += &format!("\nIncluded by {}\n", within.join(", "));
    }
    told
}
