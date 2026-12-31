//! C libraries: finds them, asks what their headers leave open, holds their typings to
//! the headers, and builds the C that calls them.

use crate::languages::c::header::{self, Function, Header, Input, Kind};
use crate::compiler::ast::lex::WORDS;
use crate::languages::imports::packages::{self, Packages};
use crate::compiler::ast::problem::{closest, Problem};
use crate::compiler::ast::reader::typings::clang::{Crossing, Fails, Fixed, Given};
use crate::compiler::ast::reader::typings::ShapeParam;
use crate::compiler::ast::reader::{Shape, Typings};
use crate::shared::fingerprint::fingerprint;
use crate::languages::c::seal;
use crate::languages::c::sources;
use crate::compiler::ast::source::{Files, Span};
use crate::compiler::ast::tree::{Library, Param, TypeRef, TypeRefKind};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod bridge;
mod build;
mod draft;
use bridge::*;
pub use build::*;
pub use draft::*;

const BRIDGE: &str = include_str!("helper/bridge.c");
/// What the functions of the program need there, where the library gets any.
const GIVEN: &str = include_str!("helper/given.c");
/// The program that runs a library.
pub const HELPER_NAME: &str = if cfg!(windows) { "helper.exe" } else { "helper" };
const HELPER: &str = include_str!("helper/helper.c");
/// The same for a library that runs functions of the program.
const GLUED_HELPER: &str = include_str!("helper/helper_glue.c");

/// Whether an import names a file of C, which is beside the program.
pub fn is_file(library: &str) -> bool {
    library.ends_with(".h") || library.ends_with(".c")
}

/// Where a library is, and what Clang has to be told to use it.
pub struct Found {
    /// The lines that bring its functions into some C.
    include: String,
    flags: Vec<String>,
    links: Vec<String>,
    sources: Vec<PathBuf>,
    /// Why it cannot be sealed, where that is clear from the start.
    closed: Option<String>,
    /// What the lock says of a library that comes as source.
    pub locked: Option<sources::Locked>,
    pub header: Header,
}

/// The headers that every C compiler brings, on Windows too.
const EVERYWHERE: [&str; 13] = ["assert", "ctype", "errno", "float", "inttypes", "limits", "locale", "math", "stdint", "stdio", "stdlib", "string", "time"];

/// Whether a library is taken from the system, which Windows has no place for.
pub fn is_of_the_system(name: &str, packages: &Packages) -> bool {
    let sent = packages.packages.iter().any(|package| package.language == "c" && package.name == name && !package.system);
    !is_file(name) && !sent && !EVERYWHERE.contains(&name)
}

// @spec CLIB-020, CLIB-021
pub fn find(library: &Library, packages: &Packages, folder: &Path, header: Option<&str>) -> Result<Found, String> {
    let name = &library.name;
    if is_file(name) {
        let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
        let folder = crate::languages::imports::packages::real_path(folder).map_err(|why| format!("Lidra could not find {}: {why}", folder.display()))?;
        let path = folder.join(name);
        let text = fs::read_to_string(&path).map_err(|why| format!("Lidra could not read {name}: {why}"))?;
        let mut include = String::new();
        let mut sources = Vec::new();
        if name.ends_with(".c") {
            // Its functions are called here, and a main of its own would get in the way.
            include = format!("#define main lidra_their_main\n#include {:?}\n#undef main\n", header::written(&path));
        } else {
            let source = path.with_extension("c");
            if source.exists() {
                sources.push(source);
            } else {
                include = whole_header(&text);
            }
            include += &format!("#include {:?}\n", header::written(&path));
        }
        let flags = vec![format!("-I{}", folder.display())];
        let header = header::read(&include, &flags, &path)?;
        return Ok(Found { include, flags, links: vec!["-lm".into()], sources, closed: None, locked: None, header });
    }
    let wanted = header.map_or(format!("{name}.h"), str::to_string);
    let include = format!("#include <{wanted}>\n");
    let package = packages.packages.iter().find(|package| package.language == "c" && package.name == *name);
    if let Some(package) = package.filter(|package| !package.system) {
        let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
        let source = sources::source(package, folder)?;
        let places: Vec<PathBuf> = [".", "include", "src"].iter().map(|part| if *part == "." { source.folder.clone() } else { source.folder.join(part) }).filter(|place| place.is_dir()).collect();
        let Some(path) = places.iter().map(|place| place.join(&wanted)).find(|path| path.is_file()) else {
            let file = packages::typings_file("c", name);
            return Err(format!("{name} has no {wanted} in {}.\n  try: start {file} with the name of its header: typings for c \"{name}\" header \"other.h\"", source.folder.display()));
        };
        let flags: Vec<String> = places.iter().map(|place| format!("-I{}", place.display())).collect();
        let files = sources::code(&source.folder, &flags);
        let include = if files.is_empty() { whole_header(&String::from_utf8_lossy(&fs::read(&path).unwrap_or_default())) } else { String::new() } + &include;
        let home = if wanted.contains('/') { path.with_file_name("") } else { path };
        let header = header::read(&include, &flags, &home)?;
        let locked = sources::locked(folder, name).map(|old| sources::Locked { print: source.print, ..old });
        return Ok(Found { include, flags, links: vec!["-lm".into()], sources: files, closed: None, locked, header });
    }
    let asked = |what: &str| {
        let done = Command::new("pkg-config").arg(what).arg(name).output().ok().filter(|done| done.status.success())?;
        Some(String::from_utf8_lossy(&done.stdout).split_whitespace().map(str::to_string).collect::<Vec<_>>())
    };
    let flags = asked("--cflags").unwrap_or_default();
    let links = asked("--libs").unwrap_or_else(|| vec![format!("-l{name}")]);
    let Some(path) = header::path_of(&include, &flags, &wanted)? else {
        let file = packages::typings_file("c", name);
        return Err(format!("Lidra found no {wanted} on this machine.\n  try: install {name} with its headers\n  or, if its header has another name, start {file} with: typings for c \"{name}\" header \"other.h\""));
    };
    // The headers of a big library stand together in a folder of their own.
    let home = if wanted.contains('/') { path.with_file_name("") } else { path };
    let header = header::read(&include, &flags, &home)?;
    let closed = Some("it is the system's own and there is no source to seal".into());
    Ok(Found { include, flags, links, sources: vec![], closed, locked: None, header })
}

/// What has a library that is all in its header bring its code along, if it is one.
fn whole_header(text: &str) -> String {
    let asked = text.lines().find_map(|line| line.trim().strip_prefix("#ifdef ").map(str::trim).filter(|name| name.ends_with("_IMPLEMENTATION")));
    asked.map_or(String::new(), |asked| format!("#define {asked}\n"))
}

// ---- Names ----

/// A name without what differs between C's ways of writing it and Lidra's.
fn plain(name: &str) -> String {
    name.replace('_', "").to_lowercase()
}

/// Whether a name in the typings is this one of C's.
fn is_named(ours: &str, theirs: &str) -> bool {
    plain(ours) == plain(theirs) || ours == snake(theirs, 0)
}

/// `ppStmt` as Lidra writes it: `pp_stmt`.
pub fn snake(name: &str, at: usize) -> String {
    let letters: Vec<char> = name.trim_matches('_').chars().collect();
    let mut made = String::new();
    for (at, letter) in letters.iter().enumerate() {
        let starts = letter.is_uppercase() && at > 0 && (!letters[at - 1].is_uppercase() || letters.get(at + 1).is_some_and(|next| next.is_lowercase()));
        if starts && !made.ends_with('_') {
            made.push('_');
        }
        made.extend(letter.to_lowercase());
    }
    match made.as_str() {
        "" => format!("input_{}", at + 1),
        "self" | "room" => format!("c_{made}"),
        word if WORDS.contains(&word) => format!("c_{made}"),
        _ => made,
    }
}

/// The Lidra type for one of C's: `Sqlite3Stmt` for `sqlite3_stmt`.
fn type_name(typings: &Typings, c: &str) -> String {
    let records = typings.types.iter().filter_map(|item| if let crate::compiler::ast::tree::ItemKind::Type(def) = &item.kind { Some(&def.name.text) } else { None });
    if let Some(known) = typings.held.iter().map(|held| &held.name.text).chain(records).find(|name| plain(name) == plain(c)) {
        return known.clone();
    }
    c.split('_').filter(|part| !part.is_empty()).map(|part| part[..1].to_uppercase() + &part[1..]).collect()
}

fn a(what: &str) -> String {
    format!("{} {what}", if what.starts_with(['a', 'e', 'i', 'o', 'A', 'E', 'I', 'O']) || what.starts_with("un") { "an" } else { "a" })
}

// ---- What a header offers ----

// ---- The C that calls the library ----

// ---- Building ----

/// Where a library runs.
pub enum Place {
    /// Inside the program, and apart from it. Has the name of what calls it.
    Sealed(String),
    /// Beside the program, for this reason.
    Helper(PathBuf, String),
    /// Inside the program, with nothing between them. Has the name of what calls it.
    Direct(String),
}

/// A library that is ready for a program.
pub struct Built {
    pub library: Library,
    /// What stands for all that it is made of.
    pub print: String,
    pub place: Place,
    /// What a program that has it inside is built with.
    pub linked: Vec<String>,
    /// Whether it may do several calls at once.
    pub together: bool,
    /// What its import lets it reach.
    pub access: String,
    /// How it is watched for data races, where that was asked for and it could have any.
    pub watch: Option<Watch>,
    /// Whether it can run functions of the program.
    pub glued: bool,
    /// How it is a part of a program that is WebAssembly, or why it cannot be. Not known
    /// where nobody asked.
    pub inside: Option<Result<Inside, String>>,
}

/// A library in a program that is WebAssembly.
pub enum Inside {
    Sealed(seal::Whole),
    /// Has the name of what calls it, and what the program is built with.
    Direct(String, Vec<String>),
}

/// What building a library depends on beside its import.
#[derive(Clone, Copy, Default)]
pub struct For {
    /// Whether big ones are made to run fast, which takes minutes, or to be ready soon.
    pub fast: bool,
    /// Whether the program may be built as WebAssembly.
    pub wasm: bool,
    /// Whether it is built as what its project's file lists, which may be WebAssembly.
    pub listed: bool,
}

/// How a library is watched for data races: by a helper that is started in place of its own.
pub enum Watch {
    /// Built with what its compiler has for that. What it finds is right.
    Detector(PathBuf),
    /// Run by Valgrind, which can be wrong.
    Valgrind(PathBuf),
    /// Not at all, for this reason.
    No(String),
}

impl Watch {
    pub fn helper(&self) -> Option<&Path> {
        match self {
            Watch::Detector(helper) | Watch::Valgrind(helper) => Some(helper),
            Watch::No(_) => None,
        }
    }
}
