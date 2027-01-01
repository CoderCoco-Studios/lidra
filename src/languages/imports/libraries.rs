//! The libraries in other languages that a program imports: finds their typings and
//! packages, and says what they need when the program runs.

use crate::compiler::check::typed::FunctionId;
use crate::compiler::check::checker::Checked;
use crate::languages::c::clang::{self, For, Inside, Place, Watch};
use crate::languages::c::seal;
use crate::languages::c::sources;
use crate::languages::imports::packages::{self, Packages, LIDRA};
use crate::languages::imports::lidra::packs::{self, Packs};
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::reader;
use crate::shared::fingerprint::fingerprint;
use crate::shared::remember::Memory;
use crate::compiler::ast::source::{File, Files, Span};
use crate::compiler::ast::tree::{self, From, Library, SaysKind};
use crate::compiler::check::typed::Type;
use crate::languages::imports::typer::{self, Home, Page, Work};
use crate::compiler::output::wasm::Target;
use crate::compiler::ast::reader::typings::PAGE;
use crate::languages::js::webjs::{self, Script, Scripts};
use crate::compiler::check::world::Promise;
use crate::languages::rust::crates;
use crate::languages::java;
use crate::languages::go::modules;
use crate::languages::python;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

mod compare;
mod complete;
mod needs;
mod packing;
mod reach;
mod setup;
use compare::*;
pub use complete::*;

/// What the C that calls libraries is for.
#[derive(Clone, Copy, PartialEq)]
pub enum Host {
    /// A program for this machine.
    Program,
    /// A program or a package that is WebAssembly.
    Wasm,
    /// A package that a program in another language loads or links in.
    Package,
}

/// What a program's libraries need when it runs.
#[derive(Default)]
pub struct Libraries {
    /// The packages of the program, and those that its Lidra packages bring.
    packages: Packages,
    /// The packages of the program alone.
    own: Packages,
    /// The library, and the file that holds its typings.
    all: Vec<(Library, usize)>,
    /// The folder of the packages of each language that has an engine.
    homes: BTreeMap<&'static str, PathBuf>,
    /// What each of these languages may reach.
    access: Vec<(String, String)>,
    /// The Python module that each library's functions are in.
    modules: Vec<(Library, String)>,
    /// The names in the typings of each Java library, each with its class.
    classes: Vec<(Library, Vec<(String, String)>)>,
    /// The classes of each Java library whose notes by Kotlin cannot be read.
    unread: Vec<(String, Vec<String>)>,
    /// The Python and Java libraries that may run several calls at once.
    together: Vec<Library>,
    /// The libraries that are compiled, ready to be called.
    built: Vec<clang::Built>,
    /// How they are built.
    how: For,
    /// Whether to look for data races in them.
    race: bool,
    /// The JavaScript libraries that run on the page, and the page's half of calling them.
    on_page: Vec<Library>,
    browser: Option<webjs::OnPage>,
    /// The Go packages whose bridge waits for the types of a program's calls.
    waiting: Option<Waiting>,
}

/// Go packages with generic functions that the program calls, before their bridge is built.
struct Waiting {
    found: modules::Found,
    /// The functions that are called with one of the program's, by package and name.
    called: BTreeSet<(String, String)>,
    imports: Vec<Reached>,
}

/// A Go package, and how it is imported.
struct Reached {
    library: Library,
    direct: bool,
    together: bool,
    /// What those that run in the same place may reach, by the name of each.
    reach: Vec<(String, String)>,
}

/// The languages whose libraries run in a program of their own.
const ENGINES: [Engine; 4] = [
    Engine { language: "js", title: "Node", install: "nodejs.org", commands: &["node"], helper: packages::HELPER_FILE },
    Engine { language: "python", title: "Python", install: "python.org", commands: &["python3", "python"], helper: python::HELPER_FILE },
    Engine { language: "java", title: "Java", install: "adoptium.net", commands: &["java"], helper: java::HELPER_FILE },
    // @spec WEBJS-030
    Engine { language: PAGE, title: "the browser", install: "", commands: &[], helper: "" },
];

/// What an import says whose library runs on the page.
const BROWSER: &str = "Browser";

struct Engine {
    language: &'static str,
    title: &'static str,
    install: &'static str,
    commands: &'static [&'static str],
    helper: &'static str,
}

/// An import of a library, and where it stands.
struct Import<'t> {
    span: Span,
    library: &'t Library,
    names: &'t [(tree::Name, Option<tree::Name>)],
    language: Span,
    /// The module or app that imports it.
    by: &'t str,
    says: &'t [tree::Says],
    /// The Lidra package that it is in.
    package: usize,
}

fn imports(trees: &[tree::File]) -> Vec<Import<'_>> {
    let all = trees.iter().flat_map(|tree| tree.imports.iter().map(move |import| (tree, import)));
    all.filter_map(|(tree, import)| match &import.from {
        From::Library { library, language, says, .. } => {
            let by = tree.module.as_ref().map_or("", |module| module.name.text.as_str());
            Some(Import { span: import.span, library, names: &import.names, language: *language, by, says, package: tree.package })
        }
        _ => None,
    })
    .collect()
}

/// Reads the typings of every library that the program imports, and fetches its package.
// @spec IMP-012, IMP-041, PKG-002, PKG-008
#[allow(clippy::too_many_arguments)]
pub fn load(path: &str, packs: &Packs, files: &mut Files, trees: &mut Vec<tree::File>, lay_out: bool, race: bool, how: For, problems: &mut Vec<Problem>) -> Result<Libraries, String> {
    let folder = Path::new(path).with_file_name("");
    let mut libraries = Libraries { race, how, ..Libraries::default() };
    let has_file = folder.join(packages::FILE).exists();
    if imports(trees).is_empty() && !has_file {
        return Ok(libraries);
    }

    let text = fs::read_to_string(folder.join(packages::FILE)).unwrap_or_default();
    let at = files.0.len();
    files.0.push(File::new(packages::FILE.into(), text));
    trees.push(tree::File::default());
    if has_file {
        let (read, problem) = packages::read(&files.0[at].text, at);
        libraries.packages = read;
        if let Some(problem) = problem {
            problems.push(problem);
            return Ok(libraries);
        }
        let laid = packages::written(&libraries.packages);
        if lay_out && laid != files.0[at].text {
            fs::write(folder.join(packages::FILE), &laid).map_err(|why| format!("Lidra could not write {}: {why}", packages::FILE))?;
            crate::say(&format!("Put {} in Lidra's layout.", packages::FILE));
            libraries.packages = packages::read(&laid, at).0;
            files.0[at] = File::new(packages::FILE.into(), laid);
        }
    }
    libraries.own = libraries.packages.clone();
    let shared: Vec<&str> = trees.iter().filter(|tree| tree.package == 0).flat_map(|tree| &tree.imports).filter_map(|import| if let From::Package { name, .. } = &import.from { Some(name.as_str()) } else { None }).collect();
    let program = trees[1].module.as_ref().map(|module| module.name.text.as_str());
    if program == Some(libraries.packages.program.as_str()) {
        problems.extend(libraries.own.packages.iter().filter(|package| package.language == LIDRA && !shared.contains(&package.name.as_str())).map(nobody_imports));
    }
    problems.extend(packs.scripts_not_allowed(&libraries.own));
    libraries.packages = packs.merged(&libraries.own)?;
    check_imports(&folder, &imports(trees), &libraries.packages, problems);
    let in_a_view = |package: &packages::Package| package.language == "js" && crate::languages::js::brought::names_package(files, trees, &package.name);
    for package in unused(&folder, &imports(trees), &libraries.own, program).into_iter().filter(|package| !in_a_view(package)) {
        // Whether another finds it by itself is known once it is fetched.
        if package.language != "java" || !imports(trees).iter().any(|import| import.library.language == "java") {
            problems.push(nobody_imports(package));
        }
    }
    if !problems.is_empty() {
        return Ok(libraries);
    }
    if libraries.packages.publishes.is_some() {
        problems.extend(packs::problems_of_folder(&folder, &libraries.packages));
        if !problems.is_empty() {
            return Ok(libraries);
        }
    }

    let found: Vec<Library> = imports(trees).iter().map(|import| import.library.clone()).collect();
    for import in imports(trees).iter().filter(|import| ENGINES.iter().any(|engine| engine.language == import.library.language)) {
        let language = &import.library.language;
        if is_on_page(trees, import.library) {
            continue;
        }
        for says in import.says {
            match &says.kind {
                SaysKind::Access(kinds) => libraries.access.extend(kinds.iter().map(|kind| (language.clone(), kind.text.clone()))),
                SaysKind::AccessEverything(_) => libraries.access.push((language.clone(), "everything".into())),
                _ => {}
            }
        }
    }
    for library in found {
        if libraries.all.iter().any(|(known, _)| *known == library) {
            continue;
        }
        let name = packages::typings_file(&library.language, &library.name);
        // One that is not there is written once the program is read.
        let own = fs::read_to_string(folder.join(&name)).unwrap_or_default();
        let (name, text) = with_brought(packs, trees, &library, name, &own);
        if text != own && name.starts_with(OWN) && lay_out {
            let place = folder.join(&name);
            fs::create_dir_all(place.with_file_name("")).and_then(|()| fs::write(&place, &text)).map_err(|why| format!("Lidra could not write {}: {why}", place.display()))?;
        }
        let at = files.0.len();
        let (mut typings, problem) = if text.is_empty() { Default::default() } else { reader::typings(&text, at, &library) };
        (typings.mocked, typings.on_page) = (is_mocked(trees, &library), is_on_page(trees, &library));
        if typings.on_page {
            libraries.on_page.push(library.clone());
        }
        typings.direct = self::how(trees, &library).0;
        files.0.push(File::new(name, text));
        // @spec IMP-018
        let other = typings.library.as_ref().filter(|(known, _)| *known != library);
        let other = other.map(|(known, span)| Problem::new(*span, format!("these are typings for {}, so this file's name should be {}", known.name, packages::typings_file(&known.language, &known.name))));
        let (tree, wrong) = typings.tree(&library, None);
        trees.push(tree);
        problems.extend(other.or(problem));
        problems.extend(wrong);
        libraries.all.push((library, at));
    }
    let here = if folder.as_os_str().is_empty() { Path::new(".") } else { &folder };
    // @spec BRING-004
    let in_a_view = libraries.packages.packages.iter().any(|package| package.language == "js" && crate::languages::js::brought::names_package(files, trees, &package.name));
    if problems.is_empty() && (libraries.has("js") || in_a_view) {
        let files: Vec<&str> = libraries.all.iter().filter(|(library, _)| library.language == "js").map(|(library, _)| library.name.as_str()).collect();
        libraries.homes.insert("js", packages::with_files(packages::fetch(&libraries.packages, here)?, here, &files)?);
    }
    for language in ["python", "java"] {
        if problems.is_empty() && libraries.has(language) {
            let files: Vec<&str> = libraries.all.iter().filter(|(library, _)| library.language == language).map(|(library, _)| library.name.as_str()).collect();
            let fetch = if language == "java" { java::fetch } else { python::fetch };
            let home = fetch(&libraries.packages, here, &files)?;
            libraries.homes.insert(language, home);
        }
    }
    if let Some(home) = libraries.homes.get("java") {
        let program = trees[1].module.as_ref().map(|module| module.name.text.as_str());
        let alone = unused(here, &imports(trees), &libraries.own, program).into_iter().filter(|package| package.language == "java" && !java::is_found_by_others(home, &package.name));
        problems.extend(alone.map(nobody_imports));
    }
    Ok(libraries)
}

/// Where the program's typings are, beside it.
const OWN: &str = "typings/";

/// Whether an import has this library run on the page.
fn is_on_page(trees: &[tree::File], library: &Library) -> bool {
    library.language == "js" && how(trees, library).2.split(' ').any(|kind| kind == BROWSER)
}

/// Whether some test has a mock of this library.
fn is_mocked(trees: &[tree::File], library: &Library) -> bool {
    trees.iter().flat_map(|tree| &tree.items).any(|item| matches!(&item.kind, tree::ItemKind::Mock(tree::Mock { of: tree::Mocks::Library { library: of, .. }, .. }) if of == library))
}

/// Whether a program is built with this file, and not with something of the system's.
fn is_file(part: &str) -> bool {
    part.ends_with(".o") || part.ends_with(".a")
}

/// Puts a text in the place of a library's typings, and gives how many problems it has.
fn put(files: &mut Files, trees: &mut [tree::File], library: &Library, at: usize, text: &str) -> usize {
    let mut file = File::new(files.0[at].name.clone(), text.into());
    file.folder = std::mem::take(&mut files.0[at].folder);
    files.0[at] = file;
    let (mut typings, problem) = if text.is_empty() { Default::default() } else { reader::typings(text, at, library) };
    (typings.mocked, typings.on_page) = (is_mocked(trees, library), is_on_page(trees, library));
    typings.direct = how(trees, library).0;
    let (tree, wrong) = typings.tree(library, None);
    trees[at] = tree;
    wrong.len() + usize::from(problem.is_some())
}

/// How many problems the program has with this text for a library's typings.
fn troubles(files: &mut Files, trees: &mut Vec<tree::File>, libraries: &Libraries, library: &Library, at: usize, text: &str) -> usize {
    let mut problems = Vec::new();
    // One that cannot even be read is worse than any other.
    let count = 1000 * put(files, trees, library, at, text);
    let all = trees.len();
    rename_errors(files, trees, libraries, &mut problems);
    let count = count + crate::compiler::check::checker::check(files, trees).1.len();
    files.0.truncate(all);
    trees.truncate(all);
    count
}

/// How the name of a library's helper ends, beside a built program.
fn beside(library: &Library) -> String {
    let name = packages::file_name(&library.name);
    match library.language.as_str() {
        "c" => name,
        // One helper has all of them.
        "go" => "go-packages".into(),
        language => format!("{name}.{language}"),
    }
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        // The commands that packages bring are links, and no program here runs them.
        if entry.file_name() == ".bin" {
            continue;
        }
        let there = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &there)?;
        } else {
            fs::copy(entry.path(), there)?;
        }
    }
    Ok(())
}

