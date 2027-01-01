//! Packages written in Lidra: finds the ones that a program uses, in which versions, and
//! what each offers. Its design is in docs/intent/publishing.

use crate::languages::imports::packages::{self, Packages, Version, FILE, LIDRA};
use crate::compiler::ast::problem::{show, Problem};
use crate::compiler::ast::source::{File, Files};
pub use crate::compiler::ast::tree::{brought, reached};
use crate::compiler::ast::tree::{self, ItemKind};
use crate::compiler::check::typed::{Fail, Fails, Type};
use crate::compiler::check::world::{TypeKind, World};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A package in one version, or the program itself.
pub struct Pack {
    /// As messages show it: with its version where the program has two.
    pub label: String,
    pub name: String,
    pub version: Version,
    pub folder: PathBuf,
    pub packages: Packages,
    /// What stands for its files, where it was fetched.
    print: Option<String>,
    /// The place of each package that this one uses.
    uses: BTreeMap<String, usize>,
}

impl Pack {
    /// The modules that it offers, its first one first.
    // @spec PUB-002
    pub fn offers(&self) -> Vec<&str> {
        offered(&self.packages)
    }

    /// The path of the file with a module of it.
    pub fn file(&self, module: &str) -> PathBuf {
        self.folder.join(file_of(module))
    }
}

pub fn offered(packages: &Packages) -> Vec<&str> {
    std::iter::once(packages.program.as_str()).chain(packages.publishes.iter().flat_map(|publishes| &publishes.modules).map(|(module, _)| module.as_str())).collect()
}

pub fn file_of(module: &str) -> String {
    format!("{}.lid", crate::compiler::check::checker::file_for(module))
}

/// The program, and then every package that it uses, directly or through others.
pub struct Packs {
    pub all: Vec<Pack>,
    /// Whether the program's own project file cannot be read.
    pub unread: bool,
}

/// One package that something asks for.
#[derive(Clone)]
struct Asked {
    version: Version,
    /// What asks for this version.
    by: String,
    /// The folder or address that its line names.
    from: Option<Place>,
}

#[derive(Clone, PartialEq)]
enum Place {
    /// A folder, and how its line writes it.
    Folder(PathBuf, String),
    Address(String),
}

type Key = (String, (u32, u32));

impl Packs {
    /// Finds and fetches the packages of the program in a folder.
    // @spec PUB-034, PUB-050, PUB-057
    pub fn of(folder: &Path) -> Result<Packs, String> {
        let text = fs::read_to_string(folder.join(FILE)).unwrap_or_default();
        // What is wrong with the file is told where its other lines are read.
        let (packages, problem) = if text.is_empty() { Default::default() } else { packages::read(&text, 0) };
        Ok(Packs { unread: problem.is_some(), ..Packs::with(folder, if problem.is_some() { Packages::default() } else { packages })? })
    }

    pub fn with(folder: &Path, packages: Packages) -> Result<Packs, String> {
        let locked = crate::languages::imports::lidra::gits::locked(folder);
        let program = Pack { label: String::new(), name: String::new(), version: Version([0, 0, 0]), folder: folder.into(), packages, print: None, uses: BTreeMap::new() };
        if !program.packages.packages.iter().any(|package| package.language == LIDRA) {
            if !locked.is_empty() {
                crate::languages::imports::lidra::gits::lock(folder, &[])?;
            }
            return Ok(Packs { all: vec![program], unread: false });
        }
        let mut chosen: BTreeMap<Key, Asked> = BTreeMap::new();
        let mut read: BTreeMap<(String, Version), Pack> = BTreeMap::new();
        let reached = loop {
            let mut changed = false;
            let mut reached: BTreeSet<Key> = BTreeSet::new();
            let mut waiting = std::collections::VecDeque::from(asks(&program));
            while let Some((name, ask)) = waiting.pop_front() {
                let key = (name.clone(), ask.version.line());
                match chosen.get_mut(&key) {
                    None => drop(chosen.insert(key.clone(), ask)),
                    Some(known) if ask.version > known.version => {
                        if let Some(Place::Folder(_, from)) = &known.from {
                            return Err(format!("{} needs {name} {}, and the folder {from} holds {}.", ask.by, ask.version, known.version));
                        }
                        changed = true;
                        *known = ask;
                    }
                    Some(_) => {}
                }
                if !reached.insert(key.clone()) {
                    continue;
                }
                let ask = &chosen[&key];
                let at = (name.clone(), ask.version);
                if !read.contains_key(&at) {
                    read.insert(at.clone(), opened(&name, ask, &locked)?);
                }
                waiting.extend(asks(&read[&at]));
            }
            if !changed {
                break reached;
            }
        };
        for (name, ask) in asks(&program) {
            let known = &chosen[&(name.clone(), ask.version.line())];
            if known.version > ask.version {
                return Err(format!("{} needs {name} {}, and {FILE} lists {}.\n  try: write {} there", known.by, known.version, ask.version, known.version));
            }
        }
        let keys: Vec<Key> = reached.into_iter().collect();
        let mut all = vec![program];
        for key in &keys {
            let mut pack = read.remove(&(key.0.clone(), chosen[key].version)).expect("what is reached was read");
            if keys.iter().filter(|other| other.0 == key.0).count() > 1 {
                pack.label = format!("{}@{}", pack.name, pack.version);
            }
            all.push(pack);
        }
        for pack in &mut all {
            pack.uses = asks(pack).into_iter().map(|(name, ask)| (name.clone(), 1 + keys.iter().position(|key| *key == (name.clone(), ask.version.line())).expect("what is asked for was reached"))).collect();
        }
        let fetched: Vec<_> = all.iter().filter_map(|pack| Some((pack.name.clone(), pack.version, pack.print.clone()?))).collect();
        crate::languages::imports::lidra::gits::lock(folder, &fetched)?;
        Ok(Packs { all, unread: false })
    }

    /// The packages of other languages that the program and its packages use, each once,
    /// and the runtimes that they need.
    // @spec PUB-035
    pub fn merged(&self, own: &Packages) -> Result<Packages, String> {
        let program = &self.all[0];
        let mut all = own.clone();
        let who = |pack: &Pack| if pack.name.is_empty() { "The program".to_string() } else { format!("{} {}", pack.name, pack.version) };
        let numbers = |version: &str| -> Vec<u32> { version.split(|letter: char| !letter.is_ascii_digit()).map(|part| part.parse().unwrap_or_default()).collect() };
        let line = |version: &[u32]| if version.first() == Some(&0) { version.iter().copied().take(2).collect() } else { version.iter().copied().take(1).collect::<Vec<_>>() };
        let mut asked: Vec<String> = all.packages.iter().map(|_| who(program)).collect();
        for pack in &self.all[1..] {
            for package in pack.packages.packages.iter().filter(|package| package.language != LIDRA) {
                let mut package = package.clone();
                package.from = package.from.map(|from| if from.contains("://") { from } else { pack.folder.join(from).to_string_lossy().into_owned() });
                let Some(at) = all.packages.iter().position(|known| known.language == package.language && known.name == package.name) else {
                    all.packages.push(package);
                    asked.push(who(pack));
                    continue;
                };
                let known = &mut all.packages[at];
                let (theirs, ours) = (numbers(&package.version), numbers(&known.version));
                if line(&theirs) != line(&ours) {
                    return Err(format!("{} needs {} {}, and {} needs {} {}. Only one of them can be there.", asked[at], known.name, known.version, who(pack), package.name, package.version));
                }
                known.features.extend(package.features.into_iter().filter(|feature| !known.features.contains(feature)).collect::<Vec<_>>());
                known.scripts = known.scripts.take().or(package.scripts);
                if theirs > ours {
                    known.version = package.version;
                    known.from = package.from;
                    asked[at] = who(pack);
                }
            }
            for need in &pack.packages.needs {
                match all.needs.iter_mut().find(|known| known.runtime == need.runtime) {
                    None => all.needs.push(need.clone()),
                    Some(known) if known.exactly => {}
                    Some(known) if need.exactly || numbers(&need.version) > numbers(&known.version) => *known = need.clone(),
                    Some(_) => {}
                }
            }
        }
        for package in &own.packages {
            let known = all.packages.iter().zip(&asked).find(|(known, _)| known.language == package.language && known.name == package.name);
            if let Some((known, by)) = known.filter(|(known, _)| known.version != package.version) {
                return Err(format!("{by} needs {} {}, and {FILE} lists {}.\n  try: write {} there", package.name, known.version, package.version, known.version));
            }
        }
        Ok(all)
    }

    /// Reports what wants to run install scripts and is not allowed to by the program.
    // @spec PUB-021
    pub fn scripts_not_allowed(&self, own: &Packages) -> Vec<Problem> {
        let mut problems = Vec::new();
        for line in own.packages.iter().filter(|line| line.language == LIDRA && line.scripts.is_none()) {
            let mut reached: Vec<usize> = self.find(0, &line.name).into_iter().collect();
            let mut at = 0;
            while at < reached.len() {
                let pack = &self.all[reached[at]];
                reached.extend(pack.uses.values().copied().filter(|next| !reached.contains(next)).collect::<Vec<_>>());
                at += 1;
                for package in pack.packages.packages.iter().filter(|package| package.language != LIDRA) {
                    let allowed = own.packages.iter().any(|known| known.language == package.language && known.name == package.name && known.scripts.is_some());
                    if let Some(why) = package.scripts.as_ref().filter(|_| !allowed) {
                        problems.push(Problem::new(line.span, format!("{} brings {}, whose install scripts want to run", line.name, package.name)).note(format!("try: a line under it: scripts \"{why}\"")));
                    }
                }
            }
        }
        problems
    }

    /// Runs a package's own tests in a copy of it, and says so if one fails. Tests are
    /// given nothing outside themselves.
    // @spec PUB-013
    pub fn tried(&self, name: &str) -> Result<String, String> {
        let Some(at) = self.find(0, name) else { return Ok(String::new()) };
        let pack = &self.all[at];
        // One in a folder is still being written, and leans on what is around it.
        if pack.print.is_none() {
            return Ok(String::new());
        }
        let copy = std::env::temp_dir().join(format!("lidra-tried-{}", std::process::id()));
        let cannot = |why: std::io::Error| format!("Lidra could not write in {}: {why}", copy.display());
        let _ = fs::remove_dir_all(&copy);
        copied(&pack.folder, &copy).map_err(cannot)?;
        let program = std::env::current_exe().map_err(|why| format!("Lidra could not find itself: {why}"))?;
        let done = Command::new(program).current_dir(&copy).env(ONLY_SEALED, "1").args(["check", "--all", &file_of(&pack.packages.program)]).output().map_err(|why| format!("Lidra could not start itself: {why}"));
        let _ = fs::remove_dir_all(&copy);
        let done = done?;
        Ok(if done.status.success() { String::new() } else { format!("\nIts own tests fail on this machine:\n{}", String::from_utf8_lossy(&done.stderr).trim_end()) })
    }

    /// The package that goes by a name in the code of another, or of the program.
    pub fn find(&self, within: usize, name: &str) -> Option<usize> {
        self.all[within].uses.get(name).copied()
    }
}

/// Set where a package that somebody else wrote is tried: one with a library that is not
/// sealed does not run then.
pub const ONLY_SEALED: &str = "LIDRA_ONLY_SEALED";

fn copied(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if [".git", ".lidra", "node_modules"].iter().any(|own| entry.file_name() == *own) {
            continue;
        }
        let there = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copied(&entry.path(), &there)?;
        } else {
            fs::copy(entry.path(), there)?;
        }
    }
    Ok(())
}

/// What a package's own lines ask for.
fn asks(pack: &Pack) -> Vec<(String, Asked)> {
    let by = if pack.name.is_empty() { "The program".to_string() } else { format!("{} {}", pack.name, pack.version) };
    let lines = pack.packages.packages.iter().filter(|package| package.language == LIDRA);
    lines
        .map(|package| {
            let from = package.from.as_ref().map(|from| if from.contains("://") { Place::Address(from.clone()) } else { Place::Folder(pack.folder.join(from), from.clone()) });
            (package.name.clone(), Asked { version: Version::read(&package.version).expect("it was read as one"), by: by.clone(), from })
        })
        .collect()
}

/// The package in a folder, fetched into one if its line names none.
// @spec PUB-005, PUB-014
fn opened(name: &str, ask: &Asked, locked: &[(String, Version, String)]) -> Result<Pack, String> {
    let known = locked.iter().find(|(known, version, _)| known == name && *version == ask.version).map(|(_, _, print)| print.as_str());
    let (folder, print) = match &ask.from {
        Some(Place::Folder(folder, from)) => (crate::languages::imports::packages::real_path(folder).map_err(|why| format!("Lidra could not find {from}, where a package comes from: {why}"))?, None),
        Some(Place::Address(from)) => crate::languages::imports::lidra::gits::fetch(name, ask.version, Some(from), known).map(|(folder, print)| (folder, Some(print)))?,
        None => crate::languages::imports::lidra::gits::fetch(name, ask.version, None, known).map(|(folder, print)| (folder, Some(print)))?,
    };
    let place = match &ask.from {
        Some(Place::Folder(_, from)) => format!("The folder {from}"),
        _ => format!("{name} {}", ask.version),
    };
    let packages = described(&folder, &place, &format!("{name} {}", ask.version))?;
    let holds = packages.publishes.as_ref().ok_or_else(|| format!("{place} holds no package: its {FILE} has no line with publishes."))?;
    // One with an address goes by whatever its line calls it.
    if holds.name != name && !matches!(ask.from, Some(Place::Address(_))) {
        return Err(format!("{place} holds {}, and not {name}.", holds.name));
    }
    if holds.version != ask.version {
        let from = if let Some(Place::Folder(_, from)) = &ask.from { from.as_str() } else { "its tag" };
        return Err(format!("{name} in {from} is version {}, not {}.", holds.version, ask.version));
    }
    Ok(Pack { label: name.into(), name: name.into(), version: ask.version, folder, packages, print, uses: BTreeMap::new() })
}

/// What the project's file of a folder says, if this Lidra can read it.
// @spec PUB-005
pub fn described(folder: &Path, place: &str, who: &str) -> Result<Packages, String> {
    let path = folder.join(FILE);
    let text = fs::read_to_string(&path).map_err(|_| format!("{place} holds no package: it has no {FILE}."))?;
    // A newer Lidra may write lines that this one cannot read, so its own is looked for first.
    let needs = text.lines().find_map(|line| line.trim().strip_prefix("needs lidra ")).map(str::trim);
    let numbers = |version: &str| -> Vec<u32> { version.split('.').map(|part| part.parse().unwrap_or_default()).chain([0, 0, 0]).take(3).collect() };
    let own = env!("CARGO_PKG_VERSION");
    if let Some(needs) = needs.filter(|needs| numbers(needs) > numbers(own)) {
        return Err(format!("{who} needs Lidra {needs}, and this is {own}.\n  try: update Lidra"));
    }
    let (packages, problem) = packages::read(&text, 0);
    match problem {
        None => Ok(packages),
        Some(problem) => Err(show(&Files(vec![File::new(path.to_string_lossy().into_owned(), text)]), vec![problem], &[None]).trim_end().to_string()),
    }
}

/// Leaves out of a package's file what only its author needs: its tests, its mocks, and a
/// `main` that nothing here runs.
pub fn without_tests(tree: &mut tree::File) {
    tree.items.retain(|item| match &item.kind {
        ItemKind::Test(_) | ItemKind::Mock(_) => false,
        ItemKind::Function(function) => !function.test && function.name.text != "main",
        _ => true,
    });
}

/// `A, B and C`
pub fn and(names: &[&str]) -> String {
    match names {
        [before @ .., last] if !before.is_empty() => format!("{} and {last}", before.join(", ")),
        _ => names.concat(),
    }
}

// ---- A package of one's own ----

/// What is wrong with the files of a folder that publishes a package.
// @spec PUB-002, PUB-004
pub fn problems_of_folder(folder: &Path, packages: &Packages) -> Vec<Problem> {
    let Some(publishes) = &packages.publishes else { return vec![] };
    let missing = publishes.modules.iter().filter(|(module, _)| !folder.join(file_of(module)).exists());
    let mut problems: Vec<Problem> = missing.map(|(module, span)| Problem::new(*span, format!("there is no file {} beside this one", file_of(module)))).collect();
    let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    let mut names: Vec<String> = fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| name.ends_with(".lid")).collect();
    names.sort();
    for name in names {
        let text = fs::read_to_string(folder.join(&name)).unwrap_or_default();
        if crate::compiler::ast::reader::read(&text, 0, false).0.module.is_some_and(|module| module.app) {
            problems.push(Problem::new(publishes.span, format!("this folder is a package, and {name} holds an app, which nobody can import")).note("try: a folder of its own for the app, which takes the package from this one"));
        }
    }
    problems
}

/// Reports what the package offers that leans on something it does not offer.
// @spec PUB-003
pub fn problems_of_offer(world: &World, packages: &Packages) -> Vec<Problem> {
    if packages.publishes.is_none() || world.trees[1].module.as_ref().is_none_or(|module| module.name.text != packages.program) {
        return vec![];
    }
    let offers = offered(packages);
    let is_offered = |file: usize| world.trees[file].package == 0 && world.trees[file].module.as_ref().is_some_and(|module| offers.contains(&module.name.text.as_str()));
    let exports = |file: usize, name: &str| world.trees[file].items.iter().any(|item| item.export.is_some() && crate::compiler::check::declare::declared(item).is_some_and(|known| known.text == name));
    let mut problems = Vec::new();
    let mut needs = |span, what: &str, kind: &str, file: usize, name: &str| {
        // Lidra's own library is everywhere, and so is another package that one adds.
        if file == 0 || world.trees[file].package > 0 || is_offered(file) && exports(file, name) {
            return;
        }
        let problem = Problem::new(span, format!("{what} needs the {kind} {name}, which this package does not offer"));
        problems.push(if world.trees[file].library.is_some() {
            problem.note(format!("try: a type of the package's own in place of {name}, which belongs to a library"))
        } else if exports(file, name) {
            problem.note(format!("try: a line in {FILE} under publishes: module {}", world.trees[file].module.as_ref().map_or("", |module| &module.name.text)))
        } else {
            problem.note(format!("try: export {kind} {name}"))
        });
    };
    for info in world.functions.iter().filter(|info| is_offered(info.file) && exports(info.file, &info.name)) {
        let mut found = Found::default();
        info.params.iter().for_each(|param| found.of(&param.of));
        found.of(&info.result);
        found.fails(&info.fails);
        for id in found.types {
            needs(info.tree.name.span, &info.name, "type", world.types[id].file, &world.types[id].name);
        }
        for id in found.errors {
            needs(info.tree.name.span, &info.name, "error", world.errors[id].file, &world.errors[id].name);
        }
    }
    for info in world.types.iter().filter(|info| info.file > 0 && is_offered(info.file) && exports(info.file, &info.name)) {
        let mut found = Found::default();
        match &info.kind {
            TypeKind::Record(fields) => fields.iter().for_each(|field| found.of(&field.of)),
            TypeKind::Cases(cases) => cases.iter().flat_map(|case| &case.fields).for_each(|field| found.of(&field.of)),
            TypeKind::Named(of) => found.of(of),
            TypeKind::Native => {}
        }
        for id in found.types {
            needs(info.span, &info.name, "type", world.types[id].file, &world.types[id].name);
        }
    }
    for info in world.consts.iter().filter(|info| is_offered(info.file) && exports(info.file, &info.name)) {
        let mut found = Found::default();
        found.of(&info.of);
        for id in found.types {
            needs(info.span, &info.name, "type", world.types[id].file, &world.types[id].name);
        }
    }
    problems
}

/// The types and errors that a type names.
#[derive(Default)]
struct Found {
    types: BTreeSet<usize>,
    errors: BTreeSet<usize>,
}

impl Found {
    fn of(&mut self, of: &Type) {
        match of {
            Type::Made(id, inside) => {
                self.types.insert(*id);
                inside.iter().for_each(|inner| self.of(inner));
            }
            Type::Function(function) => {
                function.params.iter().for_each(|(_, of)| self.of(of));
                self.of(&function.result);
                self.fails(&function.fails);
            }
            Type::Lent(inner) => self.of(inner),
            Type::Error(id) => drop(self.errors.insert(*id)),
            _ => {}
        }
    }

    fn fails(&mut self, fails: &Fails) {
        self.errors.extend(fails.iter().filter_map(|fail| if let Fail::Known(id) = fail { Some(*id) } else { None }));
    }
}

// ---- What a package offers, to read ----

/// Prints what a package offers, or one thing of it.
// @spec PUB-012
pub fn guide(name: &str, one: Option<&str>) -> Result<String, String> {
    let name = name.to_ascii_lowercase();
    let packs = Packs::of(Path::new("."))?;
    let at = packs.find(0, &name).ok_or_else(|| format!("{FILE} has no line for {name}.\n  try: lidra add {LIDRA} {name}"))?;
    let pack = &packs.all[at];
    let mut told = format!("{name} {}\n", pack.version);
    let mut known = Vec::new();
    for (at, module) in pack.offers().into_iter().enumerate() {
        let path = pack.file(module);
        let code = fs::read_to_string(&path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()))?;
        let tree = crate::compiler::ast::reader::read(&code, 0, false).0;
        let part = if at == 0 { String::new() } else { format!(" module \"{module}\"") };
        told += &format!("\nimport ... from {LIDRA} \"{name}\"{part}\n\n");
        if let Some(head) = &tree.module {
            let goal = head.why.as_ref().map_or(String::new(), |why| format!(": {}", words(why)));
            told += &format!("{} {}{goal}\n", head.word(), head.name.text);
            told.extend(head.promises.iter().filter(|promise| promise.kind == "rule").map(|promise| format!("  rule {}: {}\n", promise.name.text, words(&promise.why))));
        }
        told.push('\n');
        for item in tree.items.iter().filter(|item| item.export.is_some()) {
            let Some(own) = crate::compiler::check::declare::declared(item) else { continue };
            let (line, keeps) = shown(&code, item);
            told += &format!("{line}\n");
            told.extend(keeps.iter().map(|keeps| format!("  keeps {keeps}\n")));
            known.push(own.text.clone());
            if one == Some(own.text.as_str()) {
                let reasons = match &item.kind {
                    ItemKind::Function(function) => &function.keeps[..],
                    ItemKind::Type(def) => &def.keeps[..],
                    _ => &[],
                };
                let promises = reasons.iter().filter_map(|name| tree.promises().find(|promise| promise.name.text == name.text));
                let own = tree.reasons_on(own);
                let goal: String = own.and_then(|own| own.goal.as_ref()).map(|goal| format!("  goal: {}\n", words(goal))).unwrap_or_default();
                return Ok(format!("{line}\n{goal}{}", promises.map(|promise| format!("  keeps {}: {}\n", promise.name.text, words(&promise.why))).collect::<String>()));
            }
        }
    }
    match one {
        Some(one) => Err(format!("{name} offers nothing called {one}. It offers {}", known.join(", "))),
        None => Ok(told),
    }
}

pub fn words(words: &tree::Words) -> String {
    words.plain().unwrap_or_default().replace('\n', " ")
}

/// What is exported, as one who uses it needs it, and the reasons that it keeps.
pub fn shown(code: &str, item: &tree::Item) -> (String, Option<String>) {
    let names = |keeps: &[tree::Name]| Some(keeps.iter().map(|name| name.text.as_str()).collect::<Vec<_>>().join(", ")).filter(|names| !names.is_empty());
    let written = |span: crate::compiler::ast::source::Span| code[span.start as usize..span.end as usize].split_whitespace().collect::<Vec<_>>().join(" ");
    match &item.kind {
        ItemKind::Function(function) if function.role == tree::Role::View => (crate::compiler::ast::layout::heading(code, function).replacen("fn ", "view ", 1), names(&function.keeps)),
        ItemKind::Function(function) => (crate::compiler::ast::layout::heading(code, function), names(&function.keeps)),
        ItemKind::Type(def) => (crate::compiler::ast::layout::type_shown(code, def), None),
        _ => (written(item.span).trim_start_matches("export ").to_string(), None),
    }
}
