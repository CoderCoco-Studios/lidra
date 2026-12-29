//! Go modules: fetches them with Go, reads what their packages offer, and builds the one
//! bridge that calls all that a program imports.

use crate::languages::c::clang::{Built, For, Inside, Place};
use crate::languages::imports::packages::{self, Package, Packages};
use crate::shared::fingerprint::fingerprint;
use crate::languages::c::seal;
use crate::compiler::ast::tree::Library;
use crate::compiler::steps::kinds::{at_of, KINDS};
use crate::languages::imports::typer::{Body, How, Input, Offer, Offered};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

const READER: &str = include_str!("helper/read.go");
/// The parts of a bridge that are the same for all packages.
const BRIDGE: [(&str, &str); 3] = [("bridge.go", include_str!("helper/bridge.go")), ("cgo.go", include_str!("helper/cgo.go")), ("wasm.go", include_str!("helper/wasm.go"))];
/// What a bridge also has where the program gives a package a function.
const GLUE: [(&str, &str); 3] = [("glue.go", include_str!("helper/glue.go")), ("glue_cgo.go", include_str!("helper/glue_cgo.go")), ("glue_wasm.go", include_str!("helper/glue_wasm.go"))];
/// What starts a line that counts only with glue.
const WITH_GLUE: &str = "//glue: ";
const WRITER: &str = include_str!("modules.rs");
/// The lowest version of Go that has all that a bridge uses.
const GO: &str = "1.24";
/// What stands in the lock for the version of Go that the modules ask for.
const ITSELF: &str = "go";

/// What each of `KINDS` is in Go.
const IN_GO: [&str; KINDS.len()] = ["closed", "bool", "int", "int8", "int16", "int32", "small", "uint16", "uint32", "uint64", "float64", "float32", "string"];

/// Which function a message is for, once all of its types are known.
fn number_with(place: i64, kinds: &[&str]) -> i64 {
    kinds.iter().fold(place as u64, |place, kind| place.wrapping_mul(16).wrapping_add(at_of(kind))) as i64
}

/// A function of a package for the types that a call has.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Opened {
    pub library: String,
    pub name: String,
    pub kinds: Vec<&'static str>,
}

/// What one of a generic function's types can be.
pub struct Open {
    pub name: String,
    pub can: Vec<String>,
    /// Whether Go compares its values.
    pub compares: bool,
}

/// Whether an import names a file of Go, which is beside the program.
pub fn is_file(library: &str) -> bool {
    library.ends_with(".go") && library.split_once('/').is_none_or(|(first, _)| !first.contains('.'))
}

/// Whether a package comes with Go.
pub fn is_standard(library: &str) -> bool {
    !is_file(library) && !library.split('/').next().unwrap_or_default().contains('.')
}

/// The module that a package is likely in, where none is listed.
pub fn likely(library: &str) -> String {
    let parts: Vec<&str> = library.split('/').collect();
    let hosted = ["github.com", "gitlab.com", "bitbucket.org"].contains(&parts[0]);
    let numbered = parts.get(3).is_some_and(|part| part.strip_prefix('v').is_some_and(|rest| rest.parse::<u32>().is_ok()));
    if hosted { parts[..parts.len().min(if numbered { 4 } else { 3 })].join("/") } else { library.into() }
}

fn cannot(place: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |why| format!("Lidra could not write in {}: {why}", place.display())
}

/// Runs Go, and gives what it writes, or what it says is wrong.
// @spec GO-013
pub fn go(folder: &Path, words: &[&str], more: &[(&str, &str)]) -> Result<Result<String, String>, String> {
    let mut command = Command::new("go");
    command.args(words).current_dir(folder);
    for own in ["GOOS", "GOARCH", "GOFLAGS", "GOWORK", "GO111MODULE", "CGO_ENABLED"] {
        command.env_remove(own);
    }
    command.env("GOFLAGS", "-mod=mod").env("GOWORK", "off").envs(more.iter().copied());
    match command.output() {
        Ok(done) if done.status.success() => Ok(Ok(String::from_utf8_lossy(&done.stdout).into_owned())),
        Ok(done) => Ok(Err(String::from_utf8_lossy(&done.stderr).trim_end().to_string())),
        Err(why) if why.kind() == ErrorKind::NotFound => Err("Lidra needs Go for Go packages, and it is not installed.\n  try: install it from go.dev/dl".into()),
        Err(why) => Err(format!("Lidra could not start Go: {why}")),
    }
}

// ---- The lock ----

/// A module that was fetched, directly or because another needs it.
#[derive(Clone, Debug, PartialEq)]
struct Locked {
    name: String,
    version: String,
    /// What Go's own go.sum has for all of it, where any of it is used, or what stands for
    /// a folder of the program's own.
    print: String,
    /// The same for its go.mod.
    head: String,
}

fn quoted(word: &str) -> Option<String> {
    word.strip_prefix('"')?.strip_suffix('"').map(str::to_string)
}

impl Locked {
    fn line(&self) -> String {
        format!("go \"{}\" {} \"{}\" \"{}\"\n", self.name, self.version, self.print, self.head)
    }

    fn read(line: &str) -> Option<Locked> {
        let words: Vec<&str> = line.split(' ').collect();
        let ["go", name, version, print, head] = words[..] else { return None };
        Some(Locked { name: quoted(name)?, version: version.into(), print: quoted(print)?, head: quoted(head)? })
    }

    fn is_own(&self) -> bool {
        self.print.starts_with("lidra-")
    }

    fn is_module(&self) -> bool {
        self.name != ITSELF && !self.print.is_empty()
    }
}

/// The module that a bridge is, as Go reads it. The program's own folders are beside it.
fn go_mod(locked: &[Locked]) -> String {
    let version = locked.iter().find(|one| one.name == ITSELF).map_or(GO, |one| &one.version);
    let mut text = format!("module lidrabridge\n\ngo {version}\n");
    for one in locked.iter().filter(|one| one.is_module()) {
        text += &format!("\nrequire {} v{}\n", one.name, one.version);
    }
    for (at, one) in locked.iter().filter(|one| one.is_own()).enumerate() {
        text += &format!("\nreplace {} => ./own/{at}\n", one.name);
    }
    text
}

fn go_sum(locked: &[Locked]) -> String {
    let mut text = String::new();
    for one in locked.iter().filter(|one| one.name != ITSELF && !one.is_own()) {
        if !one.print.is_empty() {
            text += &format!("{} v{} {}\n", one.name, one.version, one.print);
        }
        text += &format!("{} v{}/go.mod {}\n", one.name, one.version, one.head);
    }
    text
}

/// What Go made of a module file, as lines of the lock.
fn read_lock(folder: &Path, own: &BTreeMap<String, Locked>) -> Vec<Locked> {
    let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap_or_default();
    let mut all: BTreeMap<(String, String), Locked> = own.values().map(|one| ((one.name.clone(), String::new()), one.clone())).collect();
    for line in read("go.sum").lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [name, version, print] = words[..] else { continue };
        let (version, head) = version.strip_suffix("/go.mod").map_or((version, false), |version| (version, true));
        let version = version.trim_start_matches('v').to_string();
        let one = all.entry((name.into(), version.clone())).or_insert_with(|| Locked { name: name.into(), version, print: String::new(), head: String::new() });
        *if head { &mut one.head } else { &mut one.print } = print.into();
    }
    if let Some(version) = read("go.mod").lines().find_map(|line| line.strip_prefix("go ")).filter(|version| *version != GO) {
        all.insert((String::new(), String::new()), Locked { name: ITSELF.into(), version: version.into(), print: String::new(), head: String::new() });
    }
    all.into_values().collect()
}

fn whole(folder: &Path, path: &str) -> Result<PathBuf, String> {
    crate::languages::imports::packages::real_path(folder.join(path)).map_err(|why| format!("Lidra could not find {path}, where a package comes from: {why}"))
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_name() == ".git" {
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

/// Writes the module that a bridge is, with the program's own folders beside it.
fn write_module(to: &Path, locked: &[Locked], packages: &Packages, folder: &Path) -> Result<(), String> {
    fs::create_dir_all(to).and_then(|()| fs::write(to.join("go.mod"), go_mod(locked))).and_then(|()| fs::write(to.join("go.sum"), go_sum(locked))).map_err(cannot(to))?;
    for (at, one) in locked.iter().filter(|one| one.is_own()).enumerate() {
        let from = packages.packages.iter().find(|package| package.language == "go" && package.name == one.name).and_then(|package| package.from.as_ref());
        if let Some(from) = from {
            copy(&whole(folder, from)?, &to.join("own").join(at.to_string())).map_err(cannot(to))?;
        }
    }
    Ok(())
}

/// Sees to it that Go has the modules, and that the lock holds each of them.
// @spec PKG-005, PKG-007, PKG-008, PKG-009, PKG-035
fn locked(packages: &Packages, folder: &Path) -> Result<Vec<Locked>, String> {
    let wanted: Vec<&Package> = packages.packages.iter().filter(|package| package.language == "go").collect();
    let path = folder.join(packages::LOCK);
    let old = fs::read_to_string(&path).unwrap_or_default();
    let (lines, others): (Vec<&str>, Vec<&str>) = old.lines().partition(|line| line.starts_with("go "));
    let known: Vec<Locked> = lines.iter().filter_map(|line| Locked::read(line)).collect();
    let mut own = BTreeMap::new();
    for package in &wanted {
        if let Some(from) = &package.from {
            let print = packages::print_of(&whole(folder, from)?)?;
            own.insert(package.name.clone(), Locked { name: package.name.clone(), version: package.version.clone(), print, head: String::new() });
        }
    }
    // Which modules were asked for tells whether one was taken out.
    let asked: String = wanted.iter().map(|package| format!("{} {}\n", package.name, package.version)).collect();
    let mark = |all: &[Locked]| packages::cache().join("go").join(format!("fetched-{}", &fingerprint(all.iter().map(Locked::line).collect::<String>() + &asked)[..24]));
    let fits = wanted.iter().all(|package| known.iter().any(|one| one.name == package.name && one.version == package.version && own.get(&package.name).is_none_or(|own| own == one)));
    if fits && (known.is_empty() && wanted.is_empty() || mark(&known).exists()) {
        return Ok(known);
    }
    let mut all = Vec::new();
    if !wanted.is_empty() {
        let half = packages::cache().join("go").join(format!("half-{}-{}", std::process::id(), &fingerprint(folder.to_string_lossy().as_bytes())[..8]));
        // What is locked stays, unless a module asks for something else.
        let stays: Vec<Locked> = known.iter().filter(|one| !one.is_own() && (one.name == ITSELF || !wanted.iter().any(|package| package.name == one.name && package.version != one.version))).chain(own.values()).cloned().collect();
        write_module(&half, &stays, packages, folder)?;
        eprintln!("Fetching {}", wanted.iter().map(|package| format!("{} {}", package.name, package.version)).collect::<Vec<_>>().join(", "));
        let words: Vec<String> = wanted.iter().map(|package| if package.from.is_some() { format!("{}/...", package.name) } else { format!("{}/...@v{}", package.name, package.version) }).collect();
        let mut done = go(&half, &["get"].into_iter().chain(words.iter().map(String::as_str)).collect::<Vec<_>>(), &[])?;
        if done.is_ok() {
            // What nothing needs any more goes.
            done = keep_all(&half, &wanted)?;
        }
        all = read_lock(&half, &own);
        let _ = fs::remove_dir_all(&half);
        done.map_err(|says| no_module(&says, &wanted))?;
        if let Some(package) = wanted.iter().find(|package| !all.iter().any(|one| one.name == package.name && one.version == package.version)) {
            let has = all.iter().find(|one| one.name == package.name && one.is_module()).map_or("another", |one| &one.version);
            return Err(format!("Another module needs {} {has}, and {} lists {}.\n  try: write {has} there", package.name, packages::FILE, package.version));
        }
        fs::write(mark(&all), "").map_err(cannot(&path))?;
    }
    if all != known {
        let text: String = others.iter().map(|line| format!("{line}\n")).chain(all.iter().map(Locked::line)).collect();
        fs::write(&path, text).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))?;
    }
    Ok(all)
}

/// Has Go drop the modules that no package of these needs, by importing each of them.
fn keep_all(half: &Path, wanted: &[&Package]) -> Result<Result<String, String>, String> {
    let all: Vec<String> = wanted.iter().map(|package| format!("{}/...", package.name)).collect();
    let words: Vec<&str> = ["list", "-e", "-f", "{{if ne .Name \"main\"}}{{.ImportPath}}{{end}}"].into_iter().chain(all.iter().map(String::as_str)).collect();
    let listed = match go(half, &words, &[])? {
        Ok(listed) => listed,
        Err(says) => return Ok(Err(says)),
    };
    let imports: String = listed.lines().filter(|line| !line.is_empty() && !format!("/{line}/").contains("/internal/")).map(|line| format!("import _ {line:?}\n")).collect();
    fs::write(half.join("all.go"), format!("package main\n{imports}")).map_err(cannot(half))?;
    go(half, &["mod", "tidy", "-e"], &[])
}

/// What Go says when it finds no such module, in Lidra's words.
fn no_module(says: &str, wanted: &[&Package]) -> String {
    let about = says.lines().find_map(|line| wanted.iter().find(|package| line.contains(&package.name))).or(wanted.first()).map_or("", |package| &package.name);
    if says.contains("SECURITY ERROR") || says.contains("checksum mismatch") {
        return format!("{about} is not what it was when {} was written, so it is not used.", packages::LOCK);
    }
    if says.contains("unknown revision") || says.contains("invalid version") {
        return format!("{about} has no such version, or is no Go module.");
    }
    if says.contains("404 Not Found") || says.contains("unrecognized import path") || says.contains("cannot find module") {
        return format!("There is no Go module called {about}.");
    }
    if says.contains("module declares its path as") {
        return format!("{about} goes by another name:\n{says}");
    }
    format!("Go could not do its part:\n{says}")
}

/// The newest version of a module, or this one if there is one.
// @spec PKG-004, PKG-006
pub fn version_of(name: &str, wanted: Option<&str>) -> Result<String, String> {
    let half = packages::cache().join("go").join(format!("half-{}-ask", std::process::id()));
    fs::create_dir_all(&half).and_then(|()| fs::write(half.join("go.mod"), go_mod(&[]))).map_err(cannot(&half))?;
    let ask = |version: &str| Ok::<_, String>(go(&half, &["list", "-m", "-f", "{{.Version}}", &format!("{name}@{version}")], &[])?.map(|said| said.trim().trim_start_matches('v').to_string()));
    let found = match wanted {
        Some(wanted) if ask(&format!("v{wanted}"))?.is_ok_and(|found| found == wanted) => Ok(wanted.to_string()),
        _ => ask("latest")?.map_err(|says| if says.contains("not a known dependency") || !says.contains("verifying") { format!("There is no Go module called {name}.") } else { says }).and_then(|newest| match wanted {
            Some(wanted) => Err(format!("{name} has no version {wanted}. The newest is {newest}.")),
            None => Ok(newest),
        }),
    };
    let _ = fs::remove_dir_all(&half);
    found
}

/// The version that a module in a folder is given, once its name is found to be right.
pub fn version_in(folder: &Path, name: &str) -> Result<String, String> {
    let path = folder.join("go.mod");
    let text = fs::read_to_string(&path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()))?;
    let own = text.lines().find_map(|line| line.strip_prefix("module ")).unwrap_or_default().trim().trim_matches('"');
    if own == name { Ok("0.0.0".into()) } else { Err(format!("{} says that it is {own}, and not {name}.", path.display())) }
}

/// Fetches the modules of a program, and gives how many there are.
pub fn fetch(packages: &Packages, folder: &Path) -> Result<usize, String> {
    locked(packages, folder).map(|all| all.iter().filter(|one| one.is_module()).count())
}

// ---- What a package offers ----

/// The Go packages of a program that were read, and the folder with the bridge that calls them.
#[derive(Clone)]
pub struct Found {
    home: PathBuf,
    pub print: String,
    /// The packages, in the order that their offers are numbered.
    names: Vec<String>,
    /// Whether it lets packages run functions of the program.
    glued: bool,
}

/// The program that reads packages, built once.
fn reader() -> Result<PathBuf, String> {
    let home = packages::cache().join("go").join(format!("reader-{}", &fingerprint(READER)[..24]));
    seal::filled(&home, |half| {
        fs::write(half.join("read.go"), READER).and_then(|()| fs::write(half.join("go.mod"), format!("module reader\n\ngo {GO}\n"))).map_err(cannot(half))?;
        go(half, &["build", "-o", "reader", "."], &[("CGO_ENABLED", "0")])?.map_err(|says| format!("Go could not build what reads packages:\n{says}"))?;
        Ok(Ok::<(), ()>(()))
    })?
    .expect("what goes wrong here is told above");
    Ok(home.join("reader"))
}

/// Reads what all of a program's Go packages offer, once for each version of them.
// @spec GO-001, GO-008, GO-009, IMP-046
pub fn find(names: &[String], packages: &Packages, folder: &Path) -> Result<Found, String> {
    let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    let names: Vec<String> = names.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect();
    let all = locked(packages, folder)?;
    let mut paths = Vec::new();
    let mut files = Vec::new();
    for name in &names {
        if is_file(name) {
            let path = folder.join(name);
            let place = format!("beside{}", files.len());
            files.push((format!("{place}/{}", Path::new(name).file_name().unwrap_or_default().to_string_lossy()), fs::read_to_string(&path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()))?));
            paths.push(format!("lidrabridge/{place}"));
        } else {
            paths.push(name.clone());
        }
    }
    let known: Vec<&str> = crate::LIBRARY.lines().map(|line| line.trim_start_matches("export ")).filter_map(|line| line.strip_prefix("type ").or(line.strip_prefix("error "))).filter_map(|rest| rest.split(|letter: char| !letter.is_alphanumeric()).next()).collect();
    let mut asked = format!("words\t{}\nknown\tNone\tSome\tText\tBool\tDecimal\tAny\tAction\tNothing\t{}\n", crate::compiler::ast::lex::WORDS.join("\t"), known.join("\t"));
    for (at, (name, path)) in names.iter().zip(&paths).enumerate() {
        asked += &format!("package\t{path}\t{name}\toffer{at}\n");
    }
    let mut whole = vec![asked.clone(), go_mod(&all), READER.into(), WRITER.into()];
    whole.extend(all.iter().map(Locked::line).chain(files.iter().flat_map(|(name, text)| [name.clone(), text.clone()])).chain(BRIDGE.iter().map(|(_, text)| text.to_string())));
    let print = fingerprint(whole.join("\0"))[..24].to_string();
    let home = packages::cache().join("go").join(format!("bridge-{print}"));
    seal::filled(&home, |half| {
        eprintln!("Reading {}", names.join(", "));
        write_module(half, &all, packages, folder)?;
        let write = |name: &str, text: &str| fs::write(half.join(name), text).map_err(cannot(half));
        for (name, text) in &files {
            fs::create_dir_all(half.join(name).with_file_name("")).map_err(cannot(half))?;
            write(name, text)?;
        }
        write("asked", &asked)?;
        let words = ["list", "-export", "-deps", "-f", "{{.ImportPath}}\t{{.Export}}\t{{.Name}}"].into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
        let exports = go(half, &words, &[])?.map_err(|says| no_package(&says))?;
        for (name, path) in names.iter().zip(&paths) {
            if exports.lines().any(|line| line.starts_with(&format!("{path}\t")) && line.ends_with("\tmain")) {
                return Err(format!("{name} is a program, and not a package to call."));
            }
        }
        write("exports", &exports.lines().map(|line| line.rsplit_once('\t').map_or(line, |(line, _)| line).to_string() + "\n").collect::<String>())?;
        let done = Command::new(reader()?).current_dir(half).output().map_err(|why| format!("Lidra could not start what reads Go packages: {why}"))?;
        if !done.status.success() {
            return Err(format!("Lidra could not read {}:\n{}", names.join(", "), String::from_utf8_lossy(&done.stderr).trim_end()));
        }
        for (name, text) in BRIDGE {
            write(name, text)?;
        }
        Ok(Ok::<(), ()>(()))
    })?
    .expect("what goes wrong here is told above");
    Ok(Found { home, print, names, glued: false })
}

/// What Go says of a package that it cannot find or compile.
fn no_package(says: &str) -> String {
    let first = says.lines().find(|line| !line.starts_with('#')).unwrap_or_default();
    if let Some((_, rest)) = first.split_once("package ").filter(|(_, rest)| rest.contains("is not in std")) {
        return format!("Go itself has no package called {}.", rest.split(' ').next().unwrap_or_default());
    }
    if first.contains("does not contain package") || first.contains("no required module provides package") {
        return format!("No module here has that package: {first}");
    }
    format!("Go could not compile what is imported:\n{says}")
}

impl Found {
    /// What a package offers under these names, or all of it.
    // @spec GO-002, GO-006
    pub fn offer(&self, library: &str, names: &[String]) -> Result<Offer, String> {
        let place = self.names.iter().position(|name| name == library).unwrap_or_default();
        let path = self.home.join(format!("offer{place}"));
        let text = fs::read_to_string(&path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()))?;
        let mut offer = Offer::default();
        for line in text.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            let text = |at: usize| parts.get(at).unwrap_or(&"").to_string();
            match parts[0] {
                "held" => offer.types.push((text(1), Body::Held)),
                "record" => offer.types.push((text(1), Body::Record(vec![]))),
                "field" => {
                    if let Some((_, Body::Record(fields))) = offer.types.last_mut() {
                        fields.push((text(1), text(2)));
                    }
                }
                "from" => offer.from.push((text(1), text(2))),
                "closed" => offer.closed.push((text(1), text(2), text(3))),
                "shape" => offer.shapes.push(Offered { guessed: false, generics: vec![], on: text(1), of: parts[2] == "true", name: text(3), theirs: text(3), inputs: vec![], gives: None }),
                "generics" => {
                    if let Some(shape) = offer.shapes.last_mut() {
                        shape.generics = parts[1..].iter().map(|name| name.to_string()).collect();
                    }
                }
                "input" => {
                    let how = match parts[2] {
                        "out" => How::Out,
                        "each" => How::Each,
                        _ => How::Needed,
                    };
                    if let Some(shape) = offer.shapes.last_mut() {
                        shape.inputs.push(Input { name: text(1), theirs: text(1), how, kinds: vec![text(3)] });
                    }
                }
                "gives" => {
                    if let Some(shape) = offer.shapes.last_mut() {
                        shape.gives = Some(text(1)).filter(|kind| !kind.is_empty());
                    }
                }
                _ => {}
            }
        }
        let has: Vec<String> = offer.shapes.iter().filter(|shape| shape.on.is_empty()).map(|shape| shape.name.clone()).chain(offer.types.iter().map(|(name, _)| name.clone())).collect();
        offer.lacks = names.iter().filter(|name| !has.contains(name)).map(|name| (name.clone(), has.clone())).collect();
        Ok(offer)
    }

    fn read(&self, name: &str) -> Result<String, String> {
        fs::read_to_string(self.home.join(name)).map_err(|why| format!("Lidra could not read {}: {why}", self.home.join(name).display()))
    }

    /// What the types of a generic function can be, or nothing where it is none.
    // @spec GO-017
    pub fn opens(&self, library: &str, name: &str) -> Result<Vec<Open>, String> {
        let glue = self.read("glue")?;
        let start = format!("open\t{library}\t{name}\t");
        let Some(line) = glue.lines().find_map(|line| line.strip_prefix(&start)) else { return Ok(vec![]) };
        let open = |one: &str| {
            let (name, can) = one.split_once(':').unwrap_or((one, ""));
            Open { name: name.into(), compares: can.starts_with('='), can: can.trim_start_matches('=').split(',').map(str::to_string).collect() }
        };
        Ok(line.split(';').map(open).collect())
    }

    /// The same packages with a bridge that lets them run functions of the program, for
    /// those functions that are called with one, each a package and a name, and that has
    /// the generic functions for the types that they are called with.
    // @spec GLUE-018, GLUE-019, GLUE-020, GO-018
    pub fn glued(&self, called: &BTreeSet<(String, String)>, opened: &BTreeSet<Opened>) -> Result<Found, String> {
        if called.is_empty() && opened.is_empty() {
            return Ok(self.clone());
        }
        let glued = !called.is_empty();
        let (table, glue) = (self.read("table.go")?, self.read("glue")?);
        let (mut aliases, mut records, mut ways) = (Vec::new(), String::new(), String::new());
        let mut lines = glue.lines();
        while let Some(line) = lines.next() {
            let parts: Vec<&str> = line.split('\t').collect();
            match parts[..] {
                ["alias", alias, path] => aliases.push((alias, path)),
                ["open", library, name, _] => {
                    let code = lines.next().unwrap_or_default();
                    for one in opened.iter().filter(|one| one.library == library && one.name == name) {
                        let number = |maybe| number_with(crate::shared::names::number(&crate::shared::names::go_key(library, name, maybe)), &one.kinds);
                        let mut code = code.replace("$m", &number(true).to_string());
                        for (at, kind) in one.kinds.iter().enumerate().rev() {
                            code = code.replace(&format!("${at}"), IN_GO[at_of(kind) as usize]);
                        }
                        ways += &format!("\tcase {}, {}: // {library} {name} {}\n\t\treturn {code}\n", number(false), number(true), one.kinds.join(" "));
                    }
                }
                ["record", one] => records += &format!("\treflect.TypeFor[{one}](): true,\n"),
                _ => {
                    let way = format!("{}\n{}\n", lines.next().unwrap_or_default(), lines.next().unwrap_or_default());
                    if parts[0] == "late" && glued || matches!(parts[..], ["way", library, name] if called.contains(&(library.into(), name.into()))) {
                        ways += &way;
                    }
                }
            }
        }
        let imports: String = aliases.iter().filter(|(alias, _)| (records.contains(&format!("[{alias}.")) || ways.contains(&format!("{alias}."))) && !table.contains(&format!("\t{alias} \""))).map(|(alias, path)| format!("\t{alias} {path:?}\n")).collect();
        let table = table.replacen("\t\"reflect\"\n", &format!("\t\"reflect\"\n{imports}"), 1).replacen("map[reflect.Type]bool{\n", &format!("map[reflect.Type]bool{{\n{records}"), 1).replacen("\tswitch which {\n", &format!("\tswitch which {{\n{ways}"), 1);
        let print = fingerprint(format!("{}\0{glued}\0{table}\0{}", self.print, GLUE.map(|(_, text)| text).join("\0")))[..24].to_string();
        let home = packages::cache().join("go").join(format!("bridge-{print}"));
        seal::filled(&home, |half| {
            for name in &self.names {
                let open = opened.iter().filter(|one| one.library == *name);
                let names: Vec<String> = called.iter().filter(|(library, name)| !opened.iter().any(|one| one.library == *library && one.name == *name)).filter(|(library, _)| library == name).map(|(_, name)| name.clone()).chain(open.map(|one| format!("{}<{}>", one.name, one.kinds.join(", ")))).collect();
                if !names.is_empty() {
                    eprintln!("Writing glue for {name}: {}", names.join(", "));
                }
            }
            copy(&self.home, half).map_err(cannot(half))?;
            let write = |name: &str, text: &str| fs::write(half.join(name), text).map_err(cannot(half));
            write("table.go", &table)?;
            if glued {
                for (name, text) in BRIDGE {
                    write(name, &text.replace(WITH_GLUE, ""))?;
                }
                for (name, text) in GLUE {
                    write(name, text)?;
                }
            }
            Ok(Ok::<(), ()>(()))
        })?
        .expect("what goes wrong here is told above");
        Ok(Found { home, print, names: self.names.clone(), glued })
    }

    /// Builds what a program calls these packages through. `reach` is what the imports of
    /// all of them that run in the same place say, by the name of the package.
    // @spec GO-009, GO-010, GO-012, LIB-024
    pub fn build(&self, library: &Library, direct: bool, together: bool, reach: &[(String, String)], how: For) -> Result<Built, String> {
        let access: BTreeSet<&str> = reach.iter().flat_map(|(_, access)| access.split(' ')).filter(|kind| !kind.is_empty()).collect();
        let access = access.into_iter().collect::<Vec<_>>().join(" ");
        // The import of this package is named first, and else the first that asks.
        let asks = |kinds: &[&str]| reach.iter().filter(|(_, access)| access.split(' ').any(|kind| kinds.contains(&kind))).min_by_key(|(name, _)| *name != library.name);
        let says = |(name, access): &(String, String), kind: &str, why: &str| {
            let kind = if access.contains("everything") { "everything" } else { kind };
            if *name == library.name { format!("its import says access {kind}, and {why}") } else { format!("the import of {name} says access {kind}, and all Go packages run together") }
        };
        let beyond = if let Some(one) = asks(&["Network", "everything"]) {
            Some(says(one, "Network", "a sealed library has no way to the network"))
        } else {
            asks(&["Programs"]).map(|one| says(one, "Programs", "a sealed library cannot run any"))
        };
        let build = |to: &Path| self.sealed(to);
        let source = seal::Source { name: "the Go packages", print: &self.print, make: &build, fast: how.fast };
        // @spec WASM-040, WASM-041
        let inside = match &beyond {
            _ if !how.wasm => None,
            Some(why) => Some(Err(why.clone())),
            None => Some(seal::whole(&source)?.map(Inside::Sealed)),
        };
        let done = |place: Place, linked: Vec<String>| Ok(Built { library: library.clone(), print: self.print.clone(), place, linked, together, access: access.clone(), watch: None, glued: self.glued, inside });
        let why = if direct {
            String::new()
        } else if let Some(why) = beyond {
            why
        } else if together {
            "its import says together, and a sealed library makes one call at a time".into()
        } else {
            match seal::seal(&source)? {
                Ok(sealed) => return done(Place::Sealed(sealed.entry), sealed.linked),
                Err(why) => why,
            }
        };
        let entry = format!("lidra{}", self.print);
        let home = packages::cache().join("go").join(format!("native-{}", self.print));
        seal::filled(&home, |half| self.native(half, &entry).map(Ok::<(), ()>))?.expect("what goes wrong here is told above");
        if !direct {
            return done(Place::Helper(home.join(crate::languages::c::clang::HELPER_NAME), why), vec![]);
        }
        // Go ends the program when it is called on a stack of more than 64 MB on Windows.
        let less = cfg!(windows).then_some("-Wl,--stack,62914560");
        done(Place::Direct(entry), [home.join("bridge.a").display().to_string()].into_iter().chain(links().iter().copied().chain(less).map(str::to_string)).collect())
    }

    /// Has Go compile the bridge to WebAssembly, without what only this machine has.
    fn sealed(&self, to: &Path) -> Result<seal::Made, String> {
        let folder = to.with_file_name("go");
        copy(&self.home, &folder).map_err(cannot(to))?;
        eprintln!("Building {}", self.names.join(", "));
        let whole = to.display().to_string();
        let words = ["build", "-buildmode=c-shared", "-trimpath", "-gcflags=-e", "-ldflags=-s -w", "-o", &whole, "."];
        loop {
            let says = match go(&folder, &words, &[("GOOS", "wasip1"), ("GOARCH", "wasm"), ("CGO_ENABLED", "0")])? {
                Ok(_) => return Ok(seal::Made::Whole),
                Err(says) => says,
            };
            if !without(&folder.join("table.go"), &says)? {
                let first = says.lines().find(|line| !line.starts_with('#')).unwrap_or_default();
                return Ok(seal::Made::Cannot(first.into()));
            }
        }
    }

    /// Builds the bridge for this machine: its helper, and the part that a program can hold.
    fn native(&self, half: &Path, entry: &str) -> Result<(), String> {
        let folder = half.join("go");
        copy(&self.home, &folder).map_err(cannot(half))?;
        let own = folder.join("cgo.go");
        for own in [&own, &folder.join("glue_cgo.go")] {
            if let Ok(text) = fs::read_to_string(own) {
                fs::write(own, text.replace("lidra_entry", entry)).map_err(cannot(half))?;
            }
        }
        eprintln!("Building {}", self.names.join(", "));
        let part = half.join("bridge.a").display().to_string();
        go(&folder, &["build", "-buildmode=c-archive", "-trimpath", "-ldflags=-s -w", "-o", &part, "."], &[("CC", "clang"), ("CGO_ENABLED", "1")])?.map_err(|says| format!("Go could not build what calls {}:\n{says}", self.names.join(", ")))?;
        crate::languages::c::clang::link_helper(half, entry, &[half.join("bridge.a")], &links().iter().map(|link| link.to_string()).collect::<Vec<_>>(), "the Go packages", self.glued)?;
        let _ = fs::remove_dir_all(&folder);
        Ok(())
    }
}

/// What Go's own runtime needs from the system.
fn links() -> &'static [&'static str] {
    if cfg!(target_os = "macos") { &["-framework", "CoreFoundation", "-framework", "Security", "-lresolv"] } else { &["-lpthread"] }
}

/// Takes the lines out of a bridge's table that Go could not compile. Gives whether any were.
fn without(table: &Path, says: &str) -> Result<bool, String> {
    let text = fs::read_to_string(table).map_err(|why| format!("Lidra could not read {}: {why}", table.display()))?;
    let wrong: BTreeSet<usize> = says.lines().filter_map(|line| line.trim_start_matches("./").strip_prefix("table.go:")).filter_map(|rest| rest.split(':').next()?.parse().ok()).collect();
    let mut out = BTreeSet::new();
    for (at, line) in text.lines().enumerate().filter(|(at, _)| wrong.contains(&(at + 1))) {
        let line = line.trim_start();
        // A case is one line, and what it gives is the next.
        if line.starts_with("return way{") {
            out.extend([at - 1, at]);
        } else if line.starts_with("case errors.Is(") {
            out.extend([at, at + 1]);
        } else if line.starts_with("reflect.TypeFor[") {
            out.insert(at);
        }
    }
    let left: String = text.lines().enumerate().filter(|(at, _)| !out.contains(at)).map(|(_, line)| format!("{line}\n")).collect();
    // An import that nothing uses any more is an error too.
    let used = left.clone();
    let left: String = left.lines().map(|line| match line.trim_start().split_once(' ') {
        Some((alias, path)) if alias.starts_with('p') && path.starts_with('"') && !used.contains(&format!("{alias}.")) => format!("\t_ {path}\n"),
        _ => format!("{line}\n"),
    }).collect();
    fs::write(table, left).map_err(cannot(table))?;
    Ok(!out.is_empty())
}

/// The packages of one program, read once in a run for each set of them.
pub fn found(names: &[String], packages: &Packages, folder: &Path) -> Result<Found, String> {
    use std::sync::Mutex;
    static KNOWN: Mutex<Option<HashMap<String, Found>>> = Mutex::new(None);
    let key = format!("{}\0{packages:?}\0{names:?}", folder.display());
    if let Some(found) = KNOWN.lock().expect("nobody panics here").as_ref().and_then(|known| known.get(&key)) {
        return Ok(found.clone());
    }
    let found = find(names, packages, folder)?;
    KNOWN.lock().expect("nobody panics here").get_or_insert_default().insert(key, found.clone());
    Ok(found)
}
