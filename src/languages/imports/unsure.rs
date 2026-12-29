//! `lidra typings`: what the typings files are not sure about, and what may settle it.

use crate::languages::imports::packages::{self, ENDING};
use crate::compiler::ast::problem::show;
use crate::languages::c::header::written;
use crate::compiler::ast::reader::{self, Mark, Shape, Typings};
use crate::compiler::ast::source::{File, Files};
use crate::compiler::ast::tree::{Library, TypeRef, TypeRefKind};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// How many places in a library's code, and in its docs, are worth reading.
const PLACES: usize = 5;
/// A line longer than this was written by a tool, for no one to read.
const READABLE: usize = 400;

/// What came back in tests: how often, by library, function and kind.
type Saw = BTreeMap<(String, String), BTreeMap<String, usize>>;

fn has_any(kind: &TypeRef) -> bool {
    match &kind.kind {
        TypeRefKind::Named { name, inside } => name == "Any" || inside.iter().any(has_any),
        TypeRefKind::Shared(kind) => has_any(kind),
        TypeRefKind::Function(function) => function.params.iter().map(|(_, kind)| kind).chain(function.result.as_deref()).any(has_any),
    }
}

fn gives_any(shape: &Shape) -> bool {
    shape.result.as_ref().is_some_and(has_any)
}

fn is_unsure(shape: &Shape) -> bool {
    shape.mark == Mark::Guess || gives_any(shape)
}

/// How many lines of each kind a typings file has, in words, or nothing if all come
/// from the library's own types.
// @spec TYPING-034
pub fn counted(typings: &Typings) -> String {
    let marked = |mark: Mark| typings.shapes.iter().filter(|shape| shape.mark == mark).count();
    let lines = |count: usize, what: &str| if count == 1 { format!("1 line {what}") } else { format!("{count} lines {what}") };
    let any = typings.shapes.iter().filter(|shape| gives_any(shape)).count();
    let parts = [
        (marked(Mark::Guess), lines(marked(Mark::Guess), "guessed")),
        (marked(Mark::Ai), lines(marked(Mark::Ai), "from an AI")),
        (marked(Mark::Own), lines(marked(Mark::Own), "against the library's own types")),
        (any, if any == 1 { "1 gives Any".into() } else { format!("{any} give Any") }),
    ];
    parts.into_iter().filter(|(count, _)| *count > 0).map(|(_, says)| says).collect::<Vec<_>>().join(", ")
}

/// The typings file of this folder at a path, read.
fn open(path: &Path) -> Result<(Files, Typings, Library), String> {
    let text = fs::read_to_string(path).map_err(|why| format!("Lidra could not read {}: {why}", written(path)))?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let language = name.trim_end_matches(ENDING).rsplit('.').next().unwrap_or_default().to_string();
    let (typings, problem) = reader::typings(&text, 0, &Library { language: language.clone(), name: String::new() });
    let files = Files(vec![File::new(written(path), text)]);
    if let Some(problem) = problem {
        return Err(show(&files, vec![problem], &[None]).trim_end().into());
    }
    let library = typings.library.as_ref().map(|(library, _)| library.clone()).unwrap_or(Library { language, name: String::new() });
    Ok((files, typings, library))
}

/// Every typings file of this folder that is not sure about something.
// @spec TYPING-031
pub fn all() -> Result<String, String> {
    let mut paths: Vec<PathBuf> = fs::read_dir("typings").into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    paths.retain(|path| path.to_string_lossy().ends_with(ENDING));
    paths.sort();
    let mut says = Vec::new();
    for path in paths {
        let (_, typings, library) = open(&path)?;
        let count = typings.shapes.iter().filter(|shape| is_unsure(shape)).count();
        if count > 0 {
            let lines = if count == 1 { "1 line is".into() } else { format!("{count} lines are") };
            says.push(format!("{}: {lines} not sure\n  try: lidra typings {} {}", written(&path), library.language, library.name));
        }
    }
    Ok(if says.is_empty() { "Every line in typings is sure.".into() } else { says.join("\n") })
}

/// The unsure lines of one library, with what may settle each.
// @spec TYPING-031
pub fn one(language: &str, name: &str) -> Result<String, String> {
    if !packages::is_language(language) {
        return Err(packages::no_language(language));
    }
    let path = PathBuf::from(packages::typings_file(language, name));
    if !path.exists() {
        return Err(format!("There is no {}. lidra check writes it when a program uses {name}.", written(&path)));
    }
    let (files, typings, _) = open(&path)?;
    let unsure: Vec<&Shape> = typings.shapes.iter().filter(|shape| is_unsure(shape)).collect();
    if unsure.is_empty() {
        return Ok(format!("Every line in {} is sure.", written(&path)));
    }
    let home = home_of(language, name)?;
    let mut read = Vec::new();
    if let Some(home) = &home {
        if home.is_file() {
            read.extend(fs::read_to_string(home).ok().map(|text| (home.clone(), text, false)));
        }
        texts(home, &mut read);
    }
    let saw = seen(Path::new(""));
    let mut says = written(&path);
    for shape in unsure {
        let known = shape.on.as_ref().map_or(String::new(), |on| format!("{}.", on.text)) + &shape.name.text;
        says.extend(files.0[0].text[shape.span.start as usize..shape.mark_span.unwrap_or(shape.span).end as usize].lines().map(|line| format!("\n  {line}")));
        let kinds = saw.get(&(name.to_string(), known));
        let kinds = kinds.map_or("nothing yet".into(), |kinds| {
            kinds.iter().map(|(kind, count)| format!("{kind}, {count} time{}", if *count == 1 { "" } else { "s" })).collect::<Vec<_>>().join("; ")
        });
        says += &format!("\n    tests saw: {kinds}");
        let theirs = shape.theirs.clone().unwrap_or_else(|| if language == "python" { shape.name.text.clone() } else { reader::camel(&shape.name.text) });
        for (what, is_docs) in [("code", false), ("docs", true)] {
            let places = read.iter().filter(|(_, _, docs)| *docs == is_docs).flat_map(|(path, text, _)| {
                text.lines().enumerate().filter(|(_, line)| line.len() < READABLE && names(line, &theirs)).map(move |(at, _)| format!("{}:{}", written(&path), at + 1))
            });
            let places: Vec<String> = places.take(PLACES).collect();
            if !places.is_empty() {
                says += &format!("\n    {what}: {}", places.join("\n          "));
            }
        }
    }
    Ok(says)
}

/// Whether a line has a name as a word of its own.
fn names(line: &str, name: &str) -> bool {
    line.split(|letter: char| !letter.is_alphanumeric() && letter != '_' && letter != '$').any(|word| word == name)
}

/// The code and the docs of a library, without the libraries that it needs itself.
fn texts(folder: &Path, read: &mut Vec<(PathBuf, String, bool)>) {
    let mut paths: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    paths.sort_by_key(|path| (path.is_dir(), path.clone()));
    for path in paths {
        if path.is_dir() {
            if !path.ends_with("node_modules") {
                texts(&path, read);
            }
            continue;
        }
        let ending = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let is_docs = ["md", "markdown", "rst"].contains(&ending.as_str());
        if is_docs || ["js", "mjs", "cjs", "ts", "py", "pyi"].contains(&ending.as_str()) {
            if let Ok(text) = fs::read_to_string(&path) {
                read.push((path, text, is_docs));
            }
        }
    }
}

// ---- What tests saw ----

fn notes(folder: &Path) -> PathBuf {
    folder.join(".lidra").join("saw")
}

fn seen(folder: &Path) -> Saw {
    let mut saw = Saw::new();
    for line in fs::read_to_string(notes(folder)).unwrap_or_default().lines() {
        if let [count, library, name, kind] = line.split('\t').collect::<Vec<_>>()[..] {
            saw.entry((library.into(), name.into())).or_default().insert(kind.into(), count.parse().unwrap_or(1));
        }
    }
    saw
}

/// Adds what one run of the tests saw to what earlier ones did. The file only helps
/// whoever settles the types, so one that cannot be written is no trouble.
// @spec TYPING-030
pub fn note(folder: &Path, file: &Path) {
    let Ok(text) = fs::read_to_string(file) else { return };
    let mut now = Saw::new();
    for line in text.lines() {
        if let [library, name, kind] = line.split('\t').collect::<Vec<_>>()[..] {
            *now.entry((library.into(), name.into())).or_default().entry(kind.into()).or_default() += 1;
        }
    }
    let mut saw = seen(folder);
    for (of, kinds) in now {
        let known = saw.entry(of).or_default();
        for (kind, count) in kinds {
            let most = known.entry(kind).or_default();
            *most = count.max(*most);
        }
    }
    let lines: String = saw.iter().flat_map(|((library, name), kinds)| kinds.iter().map(move |(kind, count)| format!("{count}\t{library}\t{name}\t{kind}\n"))).collect();
    let _ = fs::create_dir_all(folder.join(".lidra")).and_then(|()| fs::write(notes(folder), lines));
}

/// Where the code of a library is, if it is a package of its own.
fn home_of(language: &str, name: &str) -> Result<Option<PathBuf>, String> {
    // Java's come as compiled classes, which nobody reads.
    if packages::is_standard(language, name) || language == "java" {
        return Ok(None);
    }
    let here = Path::new(".");
    if language == "python" {
        return crate::languages::python::home_of(&crate::languages::python::fetch(&packages::open(here)?, here, &[])?, name).map(Some);
    }
    let home = packages::fetch(&packages::open(here)?, here)?;
    Ok(Some(home.join("node_modules").join(packages::package_of(name))))
}
