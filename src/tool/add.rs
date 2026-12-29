//! `lidra add`, `remove` and `update`: the packages of the program in this folder.

use crate::languages::imports::packages::{self, Package, Packages, Version};
use crate::tool::differ::{changes, Offer};
use crate::languages::imports::lidra::packs::Packs;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::Library;
use crate::languages::imports::typer::Home;
use std::fs;
use std::path::Path;
use std::process::Command;

pub const COMMANDS: [&str; 3] = ["add", "remove", "update"];

/// What a command did, and the program to test now if it changed one.
pub struct Done {
    pub says: String,
    pub test: Option<String>,
}

// @spec PKG-004, PKG-005, PKG-006
pub fn run(command: &str, words: &[&str], usage: &str) -> Result<Done, String> {
    let here = Path::new(".");
    let done = |says: String| Ok(Done { says, test: None });
    if words.first() == Some(&packages::LIDRA) {
        return lidra(here, command, &words[1..], usage);
    }
    if let Some(language) = words.first().filter(|language| !packages::is_language(language)) {
        return Err(packages::no_language(language));
    }
    match (command, words) {
        ("add", [language, name]) => done(add(here, language, name, None, None)?),
        ("add", [language, name, "from", from]) => done(add(here, language, name, None, Some(from))?),
        ("add", [language, name, "features", names @ ..]) if ["rust", "python"].contains(language) && !names.is_empty() => done(add_with(here, language, name, names)?),
        ("add", [language, name, version, "from", from]) if *language == "c" => done(add(here, language, name, Some(version), Some(from))?),
        ("add", [language, name, version]) => done(add(here, language, name, Some(version), None)?),
        ("remove", [language, name]) => done(remove(here, language, name)?),
        ("update", []) => done(newer(here)?),
        ("update", [language, name]) => update(here, language, name),
        _ => Err(usage.into()),
    }
}

// ---- Packages written in Lidra ----

// @spec PUB-010, PUB-014
fn lidra(folder: &Path, command: &str, words: &[&str], usage: &str) -> Result<Done, String> {
    let Some(name) = words.first().map(|name| name.to_ascii_lowercase()) else { return Err(usage.into()) };
    let mut all = packages::open(folder)?;
    let known = place(&all, packages::LIDRA, &name);
    let (version, from) = match (command, &words[1..]) {
        ("remove", []) => {
            all.packages.remove(known.ok_or_else(|| missing(&name))?);
            save(folder, &Packs::with(folder, all)?.all[0].packages)?;
            return Ok(Done { says: format!("Removed {name}."), test: None });
        }
        ("update", []) => return update_lidra(folder, all, known.ok_or_else(|| missing(&name))?),
        ("add", []) => (None, None),
        ("add", ["from", from]) if !from.contains("://") => (None, Some(*from)),
        ("add", ["from", from]) => (Some(crate::languages::imports::lidra::gits::newest(&name, Some(from))?.0), Some(*from)),
        ("add", [version]) => (Some(whole(version)?), None),
        ("add", [version, "from", from]) => (Some(whole(version)?), Some(*from)),
        _ => return Err(usage.into()),
    };
    if let Some(at) = known {
        return Err(format!("{} has {name} {} already.\n  try: lidra update lidra {name}", packages::FILE, all.packages[at].version));
    }
    if let Some(why) = packages::misnamed(&name, from.is_some()) {
        return Err(why);
    }
    let version = match (version, from) {
        (Some(version), _) => version,
        (None, Some(from)) => version_of_folder(&folder.join(from), from)?,
        (None, None) => crate::languages::imports::lidra::gits::newest(&name, None)?.0,
    };
    all.packages.push(Package { span: Span::default(), language: packages::LIDRA.into(), name: name.clone(), version: version.to_string(), from: from.map(str::to_string), system: false, features: vec![], scripts: None });
    let packs = Packs::with(folder, all)?;
    save(folder, &packs.all[0].packages)?;
    Ok(Done { says: format!("Added {name} {version}.{}", packs.tried(&name)?), test: None })
}

fn whole(version: &str) -> Result<Version, String> {
    Version::read(version).ok_or_else(|| format!("A version of a package has three numbers, such as 1.2.0, and {version} does not."))
}

fn version_of_folder(folder: &Path, from: &str) -> Result<Version, String> {
    let says = crate::languages::imports::lidra::packs::described(folder, &format!("The folder {from}"), from)?;
    says.publishes.map(|publishes| publishes.version).ok_or_else(|| format!("The folder {from} holds no package: its {} has no line with publishes.", packages::FILE))
}

/// The newest version of a package written in Lidra, and why this one was withdrawn if it was.
fn newest_lidra(folder: &Path, package: &Package) -> Result<(Version, Option<String>), String> {
    match &package.from {
        Some(from) if !from.contains("://") => Ok((version_of_folder(&folder.join(from), from)?, None)),
        from => {
            let (newest, withdrawn) = crate::languages::imports::lidra::gits::newest(&package.name, from.as_deref())?;
            let why = withdrawn.into_iter().find(|(version, _)| version.to_string() == package.version).map(|(_, why)| why);
            Ok((newest, why))
        }
    }
}

// @spec PUB-047
fn update_lidra(folder: &Path, mut all: Packages, at: usize) -> Result<Done, String> {
    let name = all.packages[at].name.clone();
    let (newest, _) = newest_lidra(folder, &all.packages[at])?;
    let newest = newest.to_string();
    if newest == all.packages[at].version {
        return Ok(Done { says: format!("{name} is at its newest version, {newest}."), test: None });
    }
    let old = std::mem::replace(&mut all.packages[at].version, newest.clone());
    let differs = differs(&all.packages[at], &old, &newest)?;
    let packs = Packs::with(folder, all)?;
    save(folder, &packs.all[0].packages)?;
    let program = format!("{}.lid", crate::compiler::check::checker::file_for(&packs.all[0].packages.program));
    Ok(Done { says: format!("Updated {name} from {old} to {newest}.{differs}{}", packs.tried(&name)?), test: folder.join(&program).exists().then_some(program) })
}

/// What a newer version of a package written in Lidra changes for its users, a line each.
/// The old one of a folder is gone, so there nothing can be told.
// @spec PUB-033
fn differs(package: &Package, old: &str, new: &str) -> Result<String, String> {
    if package.from.as_ref().is_some_and(|from| !from.contains("://")) {
        return Ok(String::new());
    }
    let offer = |version: &str| {
        let (folder, _) = crate::languages::imports::lidra::gits::fetch(&package.name, whole(version)?, package.from.as_deref(), None)?;
        let who = format!("{} {version}", package.name);
        crate::languages::imports::lidra::packs::described(&folder, &who, &who).map(|says| Offer::of(&folder, &says))
    };
    // Its author may have taken the old one away.
    let Ok(before) = offer(old) else { return Ok(format!("\n  what changed is not known, since {old} can no longer be read")) };
    Ok(changes(&before, &offer(new)?).iter().map(|change| format!("\n  {}", change.says)).collect())
}

/// What a library offers. It has to be among the packages, or come with the language.
// @spec IMP-008
pub fn guide(language: &str, name: &str, one: Option<&str>) -> Result<String, String> {
    let here = Path::new(".");
    let all = if packages::is_standard(language, name) { packages::open(here).unwrap_or_default() } else { packages::open(here)? };
    if !packages::is_standard(language, name) && place(&all, language, &packages::package_in(&all, language, name)).is_none() {
        return Err(format!("{}\n  try: lidra add {language} {name}", missing(name)));
    }
    if language == "c" {
        let library = Library { language: language.into(), name: name.into() };
        let text = fs::read_to_string(packages::typings_file(language, name)).unwrap_or_default();
        let typings = if text.is_empty() { Default::default() } else { crate::compiler::ast::reader::typings(&text, 0, &library).0 };
        let found = crate::languages::c::clang::find(&library, &all, here, typings.header.as_deref())?;
        return crate::languages::c::clang::guide(&library, &found, &typings, one);
    }
    let library = Library { language: language.into(), name: name.into() };
    let home = match language {
        "rust" => Home::Rust(crate::languages::rust::crates::find(&library, &all, here)?),
        "go" => Home::Go(crate::languages::go::modules::find(&[name.into()], &all, here)?),
        "python" => Home::Python(crate::languages::python::fetch(&all, here, &[name])?),
        "java" => Home::Java(crate::languages::java::fetch(&all, here, &[name])?, vec![]),
        _ => Home::JavaScript(packages::with_files(packages::fetch(&all, here)?, here, &[name])?),
    };
    crate::languages::imports::typer::guide(&home, &library, one)
}

pub fn save(folder: &Path, packages: &Packages) -> Result<(), String> {
    fs::write(folder.join(packages::FILE), packages::written(packages)).map_err(|why| format!("Lidra could not write {}: {why}", packages::FILE))
}

fn place(packages: &Packages, language: &str, name: &str) -> Option<usize> {
    packages.packages.iter().position(|package| package.language == language && package.name == name)
}

fn missing(name: &str) -> String {
    format!("{} has no line for {name}.", packages::FILE)
}

// @spec PKG-004, PKG-021
fn add(folder: &Path, language: &str, name: &str, version: Option<&str>, from: Option<&str>) -> Result<String, String> {
    let mut all = packages::open(folder)?;
    if let Some(at) = place(&all, language, name) {
        return Err(format!("{} has {name} {} already.\n  try: lidra update {language} {name}", packages::FILE, all.packages[at].version));
    }
    if language == "c" {
        return add_c(folder, all, name, version, from);
    }
    if by_tool(language) {
        return add_native(folder, all, language, name, version, from, vec![]);
    }
    let version = match from {
        Some(from) => version_in(&folder.join(from))?,
        None => version_of(language, name, version)?,
    };
    let runtime = packages::runtime_of(language).unwrap_or_default();
    if !all.needs.iter().any(|need| need.runtime == runtime) {
        all.needs.push(packages::need_here(runtime));
    }
    let count = packages::locked_count(folder, language);
    all.packages.push(Package { span: Span::default(), language: language.into(), name: name.into(), version: version.clone(), from: from.map(str::to_string), system: false, features: vec![], scripts: None });
    let home = packages::fetch(&all, folder)?;
    save(folder, &all)?;
    let more = needs_more(packages::locked_count(folder, language).saturating_sub(count + 1));
    Ok(format!("Added {name} {version}{more}.{}", script(&home, name)))
}

fn needs_more(count: usize) -> String {
    match count {
        0 => String::new(),
        1 => ", and 1 package that it needs".into(),
        more => format!(", and {more} packages that it needs"),
    }
}

// @spec PKG-034
fn add_with(folder: &Path, language: &str, name: &str, features: &[&str]) -> Result<String, String> {
    let all = packages::open(folder)?;
    if place(&all, language, name).is_some() {
        return Err(format!("{} has {name} already. Its features stand under its line there.", packages::FILE));
    }
    add_native(folder, all, language, name, None, None, features.iter().map(|name| name.trim_end_matches(',').to_string()).collect())
}

/// Adds a Rust crate, a Go module, or a Python or Java package, with those that it needs.
// @spec PKG-004, PKG-035
fn add_native(folder: &Path, mut all: Packages, language: &str, name: &str, version: Option<&str>, from: Option<&str>, features: Vec<String>) -> Result<String, String> {
    let version = match from {
        Some(from) => native_version_in(language, name, &folder.join(from))?,
        None => version_of(language, name, version)?,
    };
    if let Some(runtime) = packages::runtime_of(language).filter(|runtime| !all.needs.iter().any(|need| need.runtime == *runtime)) {
        all.needs.push(packages::need_here(runtime));
    }
    let count = fetch_native(language, &all, folder)?;
    all.packages.push(Package { span: Span::default(), language: language.into(), name: name.into(), version: version.clone(), from: from.map(str::to_string), system: false, features, scripts: None });
    let more = needs_more(fetch_native(language, &all, folder)?.saturating_sub(count + 1));
    save(folder, &all)?;
    Ok(format!("Added {name} {version}{more}."))
}

/// Whether a language's own tool works out what its packages need.
fn by_tool(language: &str) -> bool {
    ["rust", "go", "python", "java"].contains(&language)
}

/// Fetches the packages of a language whose own tool does that, and gives how many there are.
fn fetch_native(language: &str, all: &Packages, folder: &Path) -> Result<usize, String> {
    match language {
        "go" => crate::languages::go::modules::fetch(all, folder),
        "python" => crate::languages::python::fetch(all, folder, &[]).map(|_| packages::locked_count(folder, language)),
        "java" => crate::languages::java::fetch(all, folder, &[]).map(|_| packages::locked_count(folder, language)),
        _ => crate::languages::rust::crates::fetch(all, folder),
    }
}

fn native_version_in(language: &str, name: &str, folder: &Path) -> Result<String, String> {
    match language {
        "go" => crate::languages::go::modules::version_in(folder, name),
        "python" => crate::languages::python::version_in(folder),
        "java" => crate::languages::java::version_in(folder),
        _ => crate::languages::rust::crates::version_in(folder),
    }
}

/// Adds a C library, once it is found.
// @spec CLIB-020, PKG-031
fn add_c(folder: &Path, mut all: Packages, name: &str, version: Option<&str>, from: Option<&str>) -> Result<String, String> {
    let system = from == Some("system");
    let from = match (from, version) {
        (None, _) => return Err(format!("C has no registry to fetch {name} from.\n  try: lidra add c {name} from system\n  or, from its source: lidra add c {name} 1.0 from \"https://...\"")),
        (Some("system"), Some(_)) => return Err(format!("The version of {name} is the one that this system has.\n  try: lidra add c {name} from system")),
        (Some(from), None) if !system => return Err(format!("Lidra cannot tell the version of a C library from its source, so say which it is.\n  try: lidra add c {name} 1.0 from \"{from}\"")),
        (Some(from), _) => (!system).then(|| from.to_string()),
    };
    let version = version.unwrap_or_default();
    all.packages.push(Package { span: Span::default(), language: "c".into(), name: name.into(), version: version.into(), from, system, features: vec![], scripts: None });
    if system {
        crate::languages::c::clang::find(&Library { language: "c".into(), name: name.into() }, &all, folder, None)?;
    } else {
        crate::languages::c::sources::source(&all.packages[all.packages.len() - 1], folder)?;
    }
    save(folder, &all)?;
    Ok(if system { format!("Added {name}, from this system.") } else { format!("Added {name} {version}.") })
}

/// Says that a package has a script which did not run.
fn script(home: &Path, name: &str) -> String {
    let folder = home.join("node_modules").join(name);
    const READ: &str = "const all = require(process.argv[1]).scripts ?? {}; ['preinstall', 'install', 'postinstall'].some((when) => all[when])";
    let has = Command::new("node").arg("-p").arg(READ).arg(folder.join("package.json")).output().is_ok_and(|said| said.stdout.starts_with(b"true"));
    if has || folder.join("binding.gyp").exists() {
        format!("\n{name} has a script for when it is installed, which did not run. If it needs it, put this under its line:\n  scripts \"why it may run\"")
    } else {
        String::new()
    }
}

// @spec PKG-005
fn remove(folder: &Path, language: &str, name: &str) -> Result<String, String> {
    let mut all = packages::open(folder)?;
    let at = place(&all, language, name).ok_or_else(|| missing(name))?;
    all.packages.remove(at);
    if language == "c" {
        crate::languages::c::sources::lock(folder, name, None)?;
    } else if by_tool(language) {
        fetch_native(language, &all, folder)?;
    } else {
        packages::fetch(&all, folder)?;
    }
    save(folder, &all)?;
    Ok(format!("Removed {name}."))
}

// @spec PKG-006
fn newer(folder: &Path) -> Result<String, String> {
    let all = packages::open(folder)?;
    let mut lines = Vec::new();
    for package in all.packages.iter().filter(|package| package.language == packages::LIDRA) {
        let (newest, withdrawn) = newest_lidra(folder, package)?;
        lines.extend(withdrawn.map(|why| format!("{} {} was withdrawn: {why}", package.name, package.version)));
        if newest.to_string() != package.version {
            lines.push(format!("lidra {} {}, newest {newest}{}\n  try: lidra update lidra {}", package.name, package.version, differs(package, &package.version, &newest.to_string())?, package.name));
        }
    }
    for package in all.packages.iter().filter(|package| package.language != packages::LIDRA && package.from.is_none() && !package.system) {
        let newest = version_of(&package.language, &package.name, None)?;
        if newest != package.version {
            lines.push(format!("{} {} {}, newest {newest}\n  try: lidra update {} {}", package.language, package.name, package.version, package.language, package.name));
        }
    }
    Ok(if lines.is_empty() { "Every package is at its newest version.".into() } else { lines.join("\n") })
}

// @spec PKG-006
fn update(folder: &Path, language: &str, name: &str) -> Result<Done, String> {
    let mut all = packages::open(folder)?;
    let at = place(&all, language, name).ok_or_else(|| missing(name))?;
    let package = &mut all.packages[at];
    if package.system {
        return Ok(Done { says: format!("{name} is the system's own, which its installer updates."), test: None });
    }
    if language == "c" {
        return Ok(Done { says: format!("C has no registry to ask for a newer {name}. Write its new version and address in {}.", packages::FILE), test: None });
    }
    let newest = match &package.from {
        Some(from) if by_tool(language) => native_version_in(language, name, &folder.join(from))?,
        Some(from) => version_in(&folder.join(from))?,
        None => version_of(language, name, None)?,
    };
    if newest == package.version {
        return Ok(Done { says: format!("{name} is at its newest version, {newest}."), test: None });
    }
    let old = std::mem::replace(&mut package.version, newest.clone());
    let quiet = package.scripts.is_some();
    let more = if by_tool(language) {
        fetch_native(language, &all, folder)?;
        String::new()
    } else {
        let home = packages::fetch(&all, folder)?;
        if quiet { String::new() } else { script(&home, name) }
    };
    save(folder, &all)?;
    let says = format!("Updated {name} from {old} to {newest}.{more}");
    let program = format!("{}.lid", crate::compiler::check::checker::file_for(&all.program));
    Ok(Done { says, test: folder.join(&program).exists().then_some(program) })
}

/// The newest version of a package in its registry, or this one if it has it.
fn version_of(language: &str, name: &str, wanted: Option<&str>) -> Result<String, String> {
    if language == "rust" {
        return crate::languages::rust::crates::version_of(name, wanted);
    }
    if language == "go" {
        return crate::languages::go::modules::version_of(name, wanted);
    }
    if language == "python" {
        return crate::languages::python::version_of(name, wanted);
    }
    if language == "java" {
        return crate::languages::java::version_of(name, wanted);
    }
    let ask = |what: &str| packages::npm(Path::new("."), &["view", what, "version"]).map(|said| said.trim().to_string());
    let newest = ask(name).map_err(|why| if why.contains("E404") { format!("npm has no package called {name}.") } else { why })?;
    match wanted {
        Some(wanted) if wanted != newest && ask(&format!("{name}@{wanted}")).unwrap_or_default() != wanted => Err(format!("{name} has no version {wanted}. The newest is {newest}.")),
        Some(wanted) => Ok(wanted.into()),
        None => Ok(newest),
    }
}

/// The version of a package in a folder.
fn version_in(folder: &Path) -> Result<String, String> {
    let file = crate::languages::imports::packages::real_path(folder.join("package.json")).map_err(|why| format!("Lidra could not read {}: {why}", folder.join("package.json").display()))?;
    let said = packages::tool(Command::new("node").arg("-p").arg("require(process.argv[1]).version").arg(file), "node")?;
    Ok(said.trim().to_string())
}
