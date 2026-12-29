//! Rust crates: fetches them with Cargo, reads what they offer, and builds the Rust that
//! calls them.

mod doc;

use crate::languages::c::clang::{Built, For, Inside, Place};
use crate::shared::data::Data;
use crate::languages::imports::packages::{self, Package, Packages};
use crate::shared::fingerprint::fingerprint;
use crate::languages::c::seal;
use crate::compiler::ast::tree::Library;
use crate::languages::imports::typer::{Body, How, Input, Offer, Offered};
use doc::{key, Crate, Function};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

const BRIDGE: &str = include_str!("helper/bridge.rs");
/// What it needs more where the crate runs functions of the program, and to wait.
const GLUE: &str = include_str!("helper/glue.rs");
const WAITS: &str = include_str!("helper/waits.rs");
const WITH_GLUE: &str = "//glue: ";
/// What a bridge is written by. A change of it writes them anew.
const WRITER: [&str; 2] = [include_str!("crates.rs"), include_str!("crates/doc.rs")];
const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";
/// The name of a file beside the program, as a crate.
const BESIDE: &str = "lidra-beside";
const TARGET: &str = "wasm32-wasip1";

/// What fits the programs that Lidra builds on Windows, whatever Rust itself is built for.
const ON_WINDOWS: &str = "x86_64-pc-windows-gnullvm";

/// The part that a program can hold, in the folder of a built crate.
const PART: &str = if cfg!(windows) { "bridge.a" } else { "bridge.o" };

/// Whether an import names a file of Rust, which is beside the program.
pub fn is_file(library: &str) -> bool {
    library.ends_with(".rs")
}

fn cannot(place: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |why| format!("Lidra could not write in {}: {why}", place.display())
}

/// Runs Cargo, and gives whether it went well and what it says.
// @spec RUST-014
fn cargo(folder: &Path, words: &[&str], unstable: bool) -> Result<Result<String, String>, String> {
    let mut command = Command::new("cargo");
    command.args(words).current_dir(folder).env("CARGO_TERM_COLOR", "never").env("CARGO_TARGET_DIR", folder.join("target"));
    for own in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_TARGET", "RUSTDOCFLAGS", "RUSTC_BOOTSTRAP"] {
        command.env_remove(own);
    }
    if unstable {
        command.env("RUSTC_BOOTSTRAP", "1");
    }
    match command.output() {
        Ok(done) if done.status.success() => Ok(Ok(String::from_utf8_lossy(&done.stderr).into_owned())),
        Ok(done) => Ok(Err(String::from_utf8_lossy(&done.stderr).trim_end().to_string())),
        Err(why) if why.kind() == ErrorKind::NotFound => Err("Lidra needs Cargo for Rust libraries, and it is not installed.\n  try: install Rust from rustup.rs".into()),
        Err(why) => Err(format!("Lidra could not start Cargo: {why}")),
    }
}

// ---- The lock ----

/// A crate that was fetched, directly or because another needs it.
#[derive(Clone, Debug, PartialEq)]
struct Locked {
    name: String,
    version: String,
    /// Cargo's checksum, or what stands for a folder of the program's own.
    pub print: String,
    /// As Cargo writes them: with a version where there are several.
    needs: Vec<String>,
}

fn quoted(word: &str) -> Option<String> {
    word.strip_prefix('"')?.strip_suffix('"').map(str::to_string)
}

impl Locked {
    fn line(&self) -> String {
        let needs: String = self.needs.iter().map(|need| format!(" needs \"{need}\"")).collect();
        format!("rust \"{}\" {} \"{}\"{needs}\n", self.name, self.version, self.print)
    }

    fn read(line: &str) -> Option<Locked> {
        let mut words = line.splitn(5, ' ').skip(1);
        let (name, version, print) = (quoted(words.next()?)?, words.next()?.to_string(), quoted(words.next()?)?);
        let needs = words.next().unwrap_or_default().split("needs ").filter_map(|need| quoted(need.trim())).collect();
        Some(Locked { name, version, print, needs })
    }

    fn is_own(&self) -> bool {
        self.print.starts_with("lidra-")
    }

    fn is_named(&self, need: &str) -> bool {
        let mut parts = need.split(' ');
        parts.next() == Some(&self.name) && parts.next().is_none_or(|version| version == self.version)
    }
}

/// The locked crates that these need, directly or not, and they themselves.
fn needed(locked: &[Locked], names: &[&str]) -> Vec<Locked> {
    let mut wanted: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    let mut found: BTreeSet<usize> = BTreeSet::new();
    while let Some(name) = wanted.pop() {
        for (at, one) in locked.iter().enumerate().filter(|(_, one)| one.is_named(&name)) {
            if found.insert(at) {
                wanted.extend(one.needs.iter().cloned());
            }
        }
    }
    found.into_iter().map(|at| locked[at].clone()).collect()
}

fn cargo_lock(locked: &[Locked]) -> String {
    let mut text = String::from("version = 4\n");
    for one in locked {
        text += &format!("\n[[package]]\nname = {:?}\nversion = {:?}\n", one.name, one.version);
        if !one.is_own() {
            text += &format!("source = {REGISTRY:?}\nchecksum = {:?}\n", one.print);
        }
        if !one.needs.is_empty() {
            text += &format!("dependencies = [\n{}]\n", one.needs.iter().map(|need| format!(" {need:?},\n")).collect::<String>());
        }
    }
    text
}

fn read_lock(text: &str, prints: &HashMap<String, String>) -> Vec<Locked> {
    let mut all = Vec::new();
    for part in text.split("[[package]]").skip(1) {
        let of = |name: &str| part.lines().find_map(|line| line.strip_prefix(&format!("{name} = "))).and_then(quoted).unwrap_or_default();
        let needs = part.split_once("dependencies = [").and_then(|(_, rest)| rest.split_once(']')).map_or(vec![], |(list, _)| list.lines().filter_map(|line| quoted(line.trim().trim_end_matches(','))).collect());
        let name = of("name");
        if name != "lidra-bridge" && name != BESIDE {
            all.push(Locked { print: prints.get(&name).cloned().unwrap_or_else(|| of("checksum")), version: of("version"), needs, name });
        }
    }
    all
}

/// The line that has Cargo use a package.
fn dependency(key: &str, package: &Package, folder: &Path) -> Result<String, String> {
    let mut line = format!("{key} = {{ package = {:?}, version = {:?}", package.name, format!("={}", package.version));
    if let Some(from) = &package.from {
        line += &format!(", path = {:?}", whole(folder, from)?.display().to_string());
    }
    if !package.features.is_empty() {
        line += &format!(", features = {:?}", package.features);
    }
    Ok(line + " }\n")
}

fn whole(folder: &Path, path: &str) -> Result<PathBuf, String> {
    crate::languages::imports::packages::real_path(folder.join(path)).map_err(|why| format!("Lidra could not find {path}, where a package comes from: {why}"))
}

fn manifest(dependencies: &str) -> String {
    format!("[package]\nname = \"lidra-bridge\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[lib]\nname = \"lidra_bridge\"\n\n[dependencies]\n{dependencies}\n[profile.release]\nstrip = \"debuginfo\"\n\n[workspace]\n")
}

/// Sees to it that Cargo has the crates, and that the lock holds each of them.
// @spec PKG-005, PKG-007, PKG-008, PKG-009, PKG-034, PKG-035
fn locked(packages: &Packages, folder: &Path) -> Result<Vec<Locked>, String> {
    let wanted: Vec<&Package> = packages.packages.iter().filter(|package| package.language == "rust").collect();
    let path = folder.join(packages::LOCK);
    let old = fs::read_to_string(&path).unwrap_or_default();
    let (own, others): (Vec<&str>, Vec<&str>) = old.lines().partition(|line| line.starts_with("rust "));
    let known: Vec<Locked> = own.iter().filter_map(|line| Locked::read(line)).collect();
    let names: Vec<&str> = wanted.iter().map(|package| package.name.as_str()).collect();
    let mut prints = HashMap::new();
    let mut dependencies = String::new();
    for (at, package) in wanted.iter().enumerate() {
        if let Some(from) = &package.from {
            prints.insert(package.name.clone(), packages::print_of(&whole(folder, from)?)?);
        }
        dependencies += &dependency(&format!("lib{at}"), package, folder)?;
    }
    let toml = manifest(&dependencies);
    let mark = |all: &[Locked]| packages::cache().join("rust").join(format!("fetched-{}", &fingerprint(all.iter().map(Locked::line).collect::<String>() + &toml)[..24]));
    let fits = wanted.iter().all(|package| known.iter().any(|one| one.name == package.name && one.version == package.version && prints.get(&package.name).is_none_or(|print| *print == one.print)));
    if fits && needed(&known, &names).len() == known.len() && (known.is_empty() || mark(&known).exists()) {
        return Ok(known);
    }
    let mut all = Vec::new();
    if !wanted.is_empty() {
        let half = packages::cache().join("rust").join(format!("half-{}-{}", std::process::id(), &fingerprint(folder.to_string_lossy().as_bytes())[..8]));
        fs::create_dir_all(half.join("src")).and_then(|()| fs::write(half.join("src/lib.rs"), "")).and_then(|()| fs::write(half.join("Cargo.toml"), &toml)).map_err(cannot(&half))?;
        // What is locked stays, unless a package asks for something else.
        let stays: Vec<Locked> = known.iter().filter(|one| !one.is_own()).cloned().collect();
        if !stays.is_empty() {
            fs::write(half.join("Cargo.lock"), cargo_lock(&stays)).map_err(cannot(&half))?;
        }
        eprintln!("Fetching {}", wanted.iter().map(|package| format!("{} {}", package.name, package.version)).collect::<Vec<_>>().join(", "));
        let done = cargo(&half, &["fetch"], false);
        let text = fs::read_to_string(half.join("Cargo.lock")).unwrap_or_default();
        let _ = fs::remove_dir_all(&half);
        done?.map_err(|says| no_crate(&says))?;
        all = needed(&read_lock(&text, &prints), &names);
        fs::write(mark(&all), "").map_err(cannot(&path))?;
    }
    if all != known {
        let text: String = others.iter().map(|line| format!("{line}\n")).chain(all.iter().map(Locked::line)).collect();
        fs::write(&path, text).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))?;
    }
    Ok(all)
}

/// What Cargo says when it finds no such crate, in Lidra's words.
fn no_crate(says: &str) -> String {
    let after = |mark: &str| says.split_once(mark).and_then(|(_, rest)| rest.split('`').next()).unwrap_or_default().to_string();
    if says.contains("changed between lock files") || says.contains("failed to verify the checksum") {
        let name = after(if says.contains("checksum for `") { "checksum for `" } else { "the checksum of `" }).replace(" v", " ");
        return format!("{name} is not what it was when {} was written, so it is not used.", packages::LOCK);
    }
    if says.contains("no matching package named") {
        return format!("crates.io has no package called {}.", after("no matching package named `"));
    }
    if says.contains("does not have feature") || says.contains("does not have these features") || says.contains("does not have that feature") {
        return format!("Cargo could not use these features:\n{says}");
    }
    format!("Cargo could not do its part:\n{says}")
}

/// The newest version of a crate, or this one if there is one.
// @spec PKG-004, PKG-006
pub fn version_of(name: &str, wanted: Option<&str>) -> Result<String, String> {
    let ask = |version: &str| -> Result<Result<String, String>, String> {
        let half = packages::cache().join("rust").join(format!("half-{}-ask", std::process::id()));
        fs::create_dir_all(half.join("src")).and_then(|()| fs::write(half.join("src/lib.rs"), "")).and_then(|()| fs::write(half.join("Cargo.toml"), manifest(&format!("lib = {{ package = {name:?}, version = {version:?} }}\n")))).map_err(cannot(&half))?;
        let done = cargo(&half, &["generate-lockfile"], false);
        let text = fs::read_to_string(half.join("Cargo.lock")).unwrap_or_default();
        let _ = fs::remove_dir_all(&half);
        Ok(done?.map(|_| read_lock(&text, &HashMap::new()).into_iter().find(|one| one.name == name).map_or(String::new(), |one| one.version)))
    };
    if let Some(wanted) = wanted {
        if ask(&format!("={wanted}"))?.is_ok() {
            return Ok(wanted.into());
        }
    }
    let newest = ask("*")?.map_err(|says| no_crate(&says))?;
    match wanted {
        Some(wanted) => Err(format!("{name} has no version {wanted}. The newest is {newest}.")),
        None => Ok(newest),
    }
}

/// The version of a crate in a folder.
pub fn version_in(folder: &Path) -> Result<String, String> {
    let path = folder.join("Cargo.toml");
    let text = fs::read_to_string(&path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()))?;
    let own = text.split_once("[package]").map_or("", |(_, rest)| rest.split("\n[").next().unwrap_or_default());
    own.lines().find_map(|line| line.split_once('=').filter(|(name, _)| name.trim() == "version")).and_then(|(_, version)| quoted(version.trim())).ok_or_else(|| format!("{} does not say its version", path.display()))
}

/// Fetches the crates of a program, and gives how many there are.
pub fn fetch(packages: &Packages, folder: &Path) -> Result<usize, String> {
    locked(packages, folder).map(|all| all.len())
}

// ---- What a crate offers ----

/// A crate that was read, and the folder with the bridge that calls it.
pub struct Found {
    home: PathBuf,
    pub print: String,
    name: String,
    known: Arc<Crate>,
    lock: Vec<Locked>,
    /// Whether it lets the crate run functions of the program.
    glued: bool,
}

/// Reads what a crate offers, once for each version of it and set of features.
// @spec RUST-001, RUST-009, IMP-046
pub fn find(library: &Library, packages: &Packages, folder: &Path) -> Result<Found, String> {
    let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    let name = &library.name;
    let all = locked(packages, folder)?;
    let (mut toml, mut beside, mut whole_print) = (String::new(), String::new(), String::new());
    let own: Vec<&Package> = packages.packages.iter().filter(|package| package.language == "rust" && (package.name == *name || is_file(name))).collect();
    if is_file(name) {
        let path = whole(folder, name).map_err(|_| format!("There is no file {name} beside the program."))?;
        // Other files that it names count too.
        let mut files: Vec<PathBuf> = fs::read_dir(path.with_file_name("")).map_err(cannot(&path))?.flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|end| end == "rs")).collect();
        files.sort();
        for file in files {
            whole_print += &format!("{}\0", fs::read_to_string(&file).map_err(|why| format!("Lidra could not read {}: {why}", file.display()))?);
        }
        for package in &own {
            beside += &dependency(&package.name, package, folder)?;
        }
        beside = format!("[package]\nname = {BESIDE:?}\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[lib]\npath = {:?}\n\n[dependencies]\n{beside}", path.display().to_string());
        toml += &format!("lib = {{ package = {BESIDE:?}, path = \"beside\" }}\n");
    } else {
        for package in &own {
            toml += &dependency("lib", package, folder)?;
        }
    }
    let toml = manifest(&toml);
    let names: Vec<&str> = own.iter().map(|package| package.name.as_str()).collect();
    let lock = needed(&all, &names);
    let lines: String = lock.iter().map(Locked::line).collect();
    let print = fingerprint([&toml, &beside, &lines, &whole_print, BRIDGE, GLUE, WAITS, WRITER[0], WRITER[1]].map(|part| part.to_string()).join("\0"))[..24].to_string();
    let home = packages::cache().join("rust").join(format!("bridge-{print}"));
    let shown = match own.first() {
        Some(package) if !is_file(name) => format!("{name} {}", package.version),
        _ => name.clone(),
    };
    seal::filled(&home, |half| {
        eprintln!("Reading {shown}");
        let write = |file: &str, text: &str| fs::write(half.join(file), text).map_err(cannot(half));
        fs::create_dir_all(half.join("src")).map_err(cannot(half))?;
        write("Cargo.toml", &toml)?;
        write("src/lib.rs", "")?;
        if !beside.is_empty() {
            fs::create_dir_all(half.join("beside")).map_err(cannot(half))?;
            write("beside/Cargo.toml", &beside)?;
        }
        write("Cargo.lock", &cargo_lock(&lock))?;
        let package = own.first().filter(|_| !is_file(name)).map_or(BESIDE.to_string(), |package| format!("{}@{}", package.name, package.version));
        cargo(half, &["rustdoc", "--offline", "--quiet", "--lib", "-p", &package, "--", "-Zunstable-options", "--output-format", "json", "--cap-lints", "allow"], true)?.map_err(|says| format!("Rust could not read {name}:\n{says}"))?;
        let made = fs::read_dir(half.join("target/doc")).map_err(cannot(half))?.flatten().map(|entry| entry.path()).find(|path| path.extension().is_some_and(|end| end == "json")).ok_or_else(|| format!("Rust described nothing of {name}"))?;
        crate::shared::names::moved(&made, half.join("doc.json")).map_err(cannot(half))?;
        let dropped = tried(half, name, &toml, &lock)?;
        write("dropped", &dropped.into_iter().map(|(name, why)| format!("{name}\t{why}\n")).collect::<String>())?;
        let _ = fs::remove_dir_all(half.join("target"));
        Ok(Ok::<(), ()>(()))
    })?
    .expect("what goes wrong here is told above");

    // Reading takes a moment, and one run asks several times.
    static READ: Mutex<Option<HashMap<String, Arc<Crate>>>> = Mutex::new(None);
    let mut read = READ.lock().expect("nobody panics while reading");
    let read = read.get_or_insert_with(HashMap::new);
    let known = match read.get(&print) {
        Some(known) => known.clone(),
        None => {
            let known = Arc::new(described(&home, name, &dropped(&home))?);
            read.insert(print.clone(), known.clone());
            known
        }
    };
    Ok(Found { home, print, name: name.clone(), known, lock, glued: false })
}

fn dropped(home: &Path) -> BTreeMap<String, String> {
    fs::read_to_string(home.join("dropped")).unwrap_or_default().lines().filter_map(|line| line.split_once('\t')).map(|(name, why)| (name.to_string(), why.to_string())).collect()
}

fn described(home: &Path, name: &str, dropped: &BTreeMap<String, String>) -> Result<Crate, String> {
    let text = fs::read_to_string(home.join("doc.json")).map_err(|why| format!("Lidra could not read {}: {why}", home.display()))?;
    let data = Data::read(&text).ok_or_else(|| format!("What Rust says of {name} is not JSON"))?;
    doc::read(&data, name, dropped)
}

/// Writes the bridge, leaving out what Rust does not accept. Gives what that is.
fn tried(half: &Path, name: &str, toml: &str, lock: &[Locked]) -> Result<BTreeMap<String, String>, String> {
    let mut dropped = BTreeMap::new();
    let write = |file: &str, text: &str| fs::write(half.join(file), text).map_err(cannot(half));
    loop {
        let known = described(half, name, &dropped)?;
        let (text, lines) = bridge(&known, &|_| true, lock, "lidra");
        write("src/lib.rs", &text)?;
        write("Cargo.toml", &with_waits(&known, &|_| true, toml, lock))?;
        let says = match cargo(half, &["check", "--offline", "--quiet", "--message-format", "short"], false)? {
            Ok(_) => {
                // Most programs need no glue, so the crate goes without until one does.
                write("Cargo.toml", toml)?;
                write("Cargo.lock", &cargo_lock(lock))?;
                write("src/lib.rs", &bridge(&known, &|_| false, lock, "").0)?;
                return Ok(dropped);
            }
            Err(says) => says,
        };
        let count = dropped.len();
        for line in says.lines().filter_map(|line| line.strip_prefix("src/lib.rs:")) {
            let at = line.split(':').next().and_then(|at| at.parse::<usize>().ok()).unwrap_or_default();
            if let Some((_, name)) = lines.iter().find(|(own, _)| *own == at).filter(|_| line.contains(": error")) {
                dropped.insert(name.clone(), format!("Rust does not take it: {}", line.split_once("]: ").map_or(line, |(_, why)| why)));
            }
        }
        if dropped.len() == count {
            return Err(format!("Rust could not build what calls {name}:\n{says}"));
        }
    }
}

/// A crate that what waits needs, in the version that the crate itself has.
fn has<'l>(lock: &'l [Locked], name: &str, major: &str) -> Option<&'l Locked> {
    lock.iter().filter(|one| one.name == name && one.version.starts_with(major)).max_by_key(|one| one.version.split('.').filter_map(|part| part.parse::<u32>().ok()).collect::<Vec<_>>())
}

/// The manifest of a bridge that has these functions with glue.
// @spec GLUE-015
fn with_waits(of: &Crate, chosen: &dyn Fn(&str) -> bool, toml: &str, lock: &[Locked]) -> String {
    let mut more = String::from("[dependencies]\n");
    if of.functions.iter().any(|function| function.waits && chosen(&key(function))) {
        let mut add = |name: &str, major: &str, how: &str| {
            if let Some(one) = has(lock, name, major) {
                let _ = writeln!(more, "{name} = {{ version = {:?}, default-features = false{how} }}", format!("={}", one.version));
            }
        };
        add("tokio", "1.", ", features = [\"rt\", \"time\"]");
        add("futures-core", "0.3.", "");
    }
    toml.replacen("[dependencies]\n", &more, 1)
}

/// The Rust that calls a crate, and the lines of it that each type and function has. Of
/// the functions that need glue, it has those that were chosen.
// @spec RUST-009, GLUE-018, GLUE-019
fn bridge(of: &Crate, chosen: &dyn Fn(&str) -> bool, lock: &[Locked], entry: &str) -> (String, Vec<(usize, String)>) {
    let functions: Vec<&Function> = of.functions.iter().filter(|function| !function.needs_glue() || chosen(&key(function))).collect();
    let mut text = BRIDGE.to_string();
    if functions.iter().any(|function| function.needs_glue()) {
        text = text.replace(WITH_GLUE, "") + GLUE;
        let _ = write!(text, "#[cfg(not(target_arch = \"wasm32\"))]\nextern \"C\" {{\n    #[link_name = \"{entry}_ask\"]\n    fn lidra_ask(message: *const u8, size: i64, answer: *mut *mut u8, answered: *mut i64);\n}}\n");
    }
    if functions.iter().any(|function| function.waits) {
        let mut waits = WAITS.to_string();
        for (mark, name, major) in [("//tokio: ", "tokio", "1."), ("//stream: ", "futures-core", "0.3.")] {
            if has(lock, name, major).is_some() {
                waits = waits.replace(mark, "");
            }
        }
        text += &waits;
    }
    let mut line = text.lines().count();
    let mut lines = Vec::new();
    let mut add = |name: &str, code: String| {
        line += 1;
        lines.push((line, name.to_string()));
        text += &(code + "\n");
    };
    for made in &of.types {
        let (rust, path) = (&made.rust, &made.path);
        if rust.is_empty() {
            continue;
        }
        let take = |fields: &[doc::Field]| fields.iter().map(|field| format!("{}: Take::take(c)?, ", field.theirs)).collect::<String>();
        let names = |fields: &[doc::Field]| fields.iter().enumerate().map(|(at, field)| format!("{}: x{at}, ", field.theirs)).collect::<String>();
        let give = |fields: &[doc::Field], how: &str| (0..fields.len()).map(|at| format!("Give::{how}(x{at}, c)?; ")).collect::<String>();
        let whole = |take: String, give: String, lend: String| format!("impl Take for {rust} {{ fn take(c: &mut Call) -> Got<Self> {{ {take} }} }} impl Give for {rust} {{ fn give(self, c: &mut Call) -> Got<()> {{ {give} }} fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {{ {lend} }} }}");
        add(&made.name, match &made.body {
            doc::Body::Held => format!("held!({rust}, {:?}, {});", made.name, if made.copies { "copied" } else { "used_up" }),
            doc::Body::Items(fault) => {
                let read = fault.as_ref().map_or("self.collect::<Vec<_>>()".into(), |fault| format!("self.map(|r| r.map_err(|e| {fault})).collect::<Got<Vec<_>>>()?"));
                format!("impl Give for {rust} {{ fn give(self, c: &mut Call) -> Got<()> {{ Give::give({read}, c) }} fn give_ref(it: &'static Self, c: &mut Call) -> Got<()> {{ Err(fault(\"NotGiven\", \"it gave something that it still reads\")) }} }}")
            }
            doc::Body::Record(fields) => {
                let given = |from: &str, how: &str| format!("let {path} {{ {}.. }} = {from}; {}Ok(())", names(fields), give(fields, how));
                whole(format!("Ok({path} {{ {} }})", take(fields)), given("self", "give"), given("it", "give_ref"))
            }
            doc::Body::Cases(cases) => {
                let given = |from: &str, how: &str| {
                    let ways: String = cases.iter().enumerate().map(|(at, (_, theirs, fields))| format!("{path}::{theirs} {{ {}.. }} => {{ c.put({at}); {} }} ", names(fields), give(fields, how))).collect();
                    format!("match {from} {{ {ways} _ => return Err(fault(\"NewCase\", \"it gave a case that Lidra does not know\")) }} Ok(())")
                };
                let ways: String = cases.iter().enumerate().map(|(at, (_, theirs, fields))| format!("{at} => {path}::{theirs} {{ {} }}, ", take(fields))).collect();
                whole(format!("Ok(match c.number() {{ {ways} _ => return Err(fault(\"NewCase\", \"it was given a case that it does not have\")) }})"), given("self", "give"), given("it", "give_ref"))
            }
        });
    }
    let mut ways = String::new();
    for (at, function) in functions.into_iter().enumerate() {
        add(&key(function), called(at, function));
        let _ = writeln!(ways, "        {} => f{at}(c),", crate::shared::names::number(&key(function)));
    }
    text += &format!("fn lidra_call(which: i64, c: &mut Call) -> Got<()> {{\n    match which {{\n{ways}        _ => Err(fault(\"Missing\", \"the bridge has no such function\")),\n    }}\n}}\n");
    (text, lines)
}

/// One function of the bridge, on a line of its own.
fn called(at: usize, function: &Function) -> String {
    let mut code = format!("fn f{at}(c: &mut Call) -> Got<()> {{ c.starts({}, {}); ", function.holds, function.borrows);
    for (at, input) in function.inputs.iter().enumerate() {
        code += &if input.out { "let mut w = Vec::<u8>::new(); ".to_string() } else { format!("let a{at} = {}; ", input.take) };
    }
    if function.leaks {
        code += "c.leak()?; ";
    }
    code += &if function.waits { format!("let r = wait(c, {})?; ", function.call) } else { format!("let r = {}; ", function.call) };
    if let Some(fault) = &function.fault {
        let fault = if function.asks { format!("{{ let number = (&&&Look(&e)).number(); own({fault}, number) }}") } else { fault.clone() };
        code += &format!("let r = match r {{ Ok(r) => r, Err(e) => return Err({fault}) }}; ");
    }
    if function.attaches {
        code += "c.attach(); ";
    }
    if function.reads {
        code += &match &function.item_fault {
            None => "let r = r.into_iter().collect::<Vec<_>>(); ".into(),
            Some(fault) => format!("let r = r.into_iter().map(|r| r.map_err(|e| {fault})).collect::<Got<Vec<_>>>()?; "),
        };
    }
    code + if function.inputs.iter().any(|input| input.out) { "Give::give(w, c) }" } else { "Give::give(r, c) }" }
}

impl Found {
    /// The same crate with glue for those of these functions that need it.
    // @spec GLUE-018, GLUE-019, GLUE-020
    pub fn glued(&self, called: &BTreeSet<String>) -> Result<Found, String> {
        let names: Vec<String> = self.known.functions.iter().filter(|function| function.needs_glue()).map(key).filter(|name| called.contains(name)).collect();
        let copy = |home: PathBuf, print: String, glued: bool| Found { home, print, name: self.name.clone(), known: self.known.clone(), lock: self.lock.clone(), glued };
        if names.is_empty() {
            return Ok(copy(self.home.clone(), self.print.clone(), false));
        }
        let print = fingerprint(format!("{}\0{}", self.print, names.join("\0")))[..24].to_string();
        let home = packages::cache().join("rust").join(format!("bridge-{print}"));
        let chosen = |name: &str| names.iter().any(|own| own == name);
        seal::filled(&home, |half| {
            eprintln!("Writing glue for {}: {}", self.name, names.join(", "));
            self.copy(half)?;
            let toml = fs::read_to_string(half.join("Cargo.toml")).map_err(cannot(half))?;
            fs::write(half.join("Cargo.toml"), with_waits(&self.known, &chosen, &toml, &self.lock)).and_then(|()| fs::write(half.join("src/lib.rs"), bridge(&self.known, &chosen, &self.lock, &format!("lidra{print}")).0)).map_err(cannot(half))?;
            Ok(Ok::<(), ()>(()))
        })?
        .expect("what goes wrong here is told above");
        Ok(copy(home, print, true))
    }

    /// What it offers under these names, or all of it.
    // @spec RUST-003, RUST-008
    pub fn offer(&self, names: &[String]) -> Offer {
        let known = &self.known;
        let mut offer = Offer::default();
        let fields = |fields: &[doc::Field]| fields.iter().map(|field| (field.name.clone(), field.kind.clone())).collect::<Vec<_>>();
        for made in &known.types {
            offer.types.push((made.name.clone(), match &made.body {
                doc::Body::Items(_) => continue,
                doc::Body::Held => Body::Held,
                doc::Body::Record(of) => Body::Record(fields(of)),
                doc::Body::Cases(cases) => Body::Cases(cases.iter().map(|(name, _, of)| (name.clone(), fields(of))).collect()),
            }));
        }
        for function in &known.functions {
            let inputs = function.inputs.iter().filter(|input| input.name != "self").map(|input| Input { name: input.name.clone(), theirs: input.name.clone(), how: if input.out { How::Out } else { How::Needed }, kinds: vec![input.kind.clone()] });
            offer.shapes.push(Offered { guessed: false, generics: vec![], on: function.on.clone(), of: function.of, name: function.name.clone(), theirs: function.theirs.clone(), inputs: inputs.collect(), gives: function.gives.clone() });
        }
        offer.closed = known.closed.clone();
        let has: Vec<String> = offer.shapes.iter().filter(|shape| shape.on.is_empty()).map(|shape| shape.name.clone()).chain(offer.types.iter().map(|(name, _)| name.clone())).collect();
        offer.lacks = names.iter().filter(|name| !has.contains(name)).map(|name| (name.clone(), has.clone())).collect();
        offer
    }

    /// Builds what a program calls the crate through: a part of the program that is
    /// sealed, a helper beside it, or, where the import says unsafe, a part like any other.
    // @spec RUST-010, RUST-011, RUST-012, LIB-024
    pub fn build(&self, library: &Library, direct: bool, together: bool, access: String, how: For) -> Result<Built, String> {
        let network = access.contains("Network") || access.contains("everything");
        let beyond = if network {
            Some(format!("its import says access {}, and a sealed library has no way to the network", if access.contains("everything") { "everything" } else { "Network" }))
        } else {
            access.contains("Programs").then(|| "its import says access Programs, and a sealed library cannot run any".to_string())
        };
        let build = |to: &Path| self.sealed(to);
        let source = seal::Source { name: &self.name, print: &self.print, make: &build, fast: how.fast };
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
        let home = packages::cache().join("rust").join(format!("native-{}", self.print));
        seal::filled(&home, |half| self.native(half, &entry).map(Ok::<(), ()>))?.expect("what goes wrong here is told above");
        if !direct {
            return done(Place::Helper(home.join(crate::languages::c::clang::HELPER_NAME), why), vec![]);
        }
        let links = fs::read_to_string(home.join("links")).unwrap_or_default();
        done(Place::Direct(entry), [home.join(PART).display().to_string()].into_iter().chain(links.split_whitespace().map(str::to_string)).collect())
    }

    /// Copies the bridge to a folder where it is built.
    fn copy(&self, to: &Path) -> Result<(), String> {
        for file in ["Cargo.toml", "Cargo.lock", "src/lib.rs", "beside/Cargo.toml"] {
            let from = self.home.join(file);
            if from.exists() {
                fs::create_dir_all(to.join(file).with_file_name("")).and_then(|()| fs::copy(from, to.join(file))).map_err(cannot(to))?;
            }
        }
        Ok(())
    }

    /// Has Cargo compile the bridge to WebAssembly, or says why it cannot.
    // @spec RUST-014
    fn sealed(&self, to: &Path) -> Result<seal::Made, String> {
        let folder = to.with_file_name("rust");
        self.copy(&folder)?;
        eprintln!("Building {}", self.name);
        let words = ["rustc", "--offline", "--quiet", "--release", "--target", TARGET, "--crate-type", "cdylib", "--message-format", "short", "--", "-Clink-arg=--export=malloc", "-Clink-arg=--export=free", "-Clink-arg=--export=__wasm_call_ctors", "-Cpanic=abort"];
        match cargo(&folder, &words, false)? {
            Ok(_) => fs::copy(folder.join("target").join(TARGET).join("release/lidra_bridge.wasm"), to).map_err(cannot(to)).map(|_| seal::Made::Whole),
            // Its own library is all that a crate that is here can lack.
            Err(says) if ["std", "core"].iter().any(|own| says.contains(&format!("can't find crate for `{own}`"))) => Ok(seal::Made::Missing(format!("the part of Rust that seals a library is not here\n  try: rustup target add {TARGET}"))),
            Err(says) => Ok(seal::Made::Cannot(first_error(&says))),
        }
    }

    /// Builds the bridge for this machine: its helper, and the part that a program can hold.
    fn native(&self, half: &Path, entry: &str) -> Result<(), String> {
        let folder = half.join("rust");
        self.copy(&folder)?;
        eprintln!("Building {}", self.name);
        if cfg!(windows) {
            let code = folder.join("src/lib.rs");
            let text = fs::read_to_string(&code).map_err(cannot(half))?;
            fs::write(code, text.replace("lidra_entry", entry)).map_err(cannot(half))?;
        }
        // Two bridges in one program may not share the names that Rust makes up.
        let apart = format!("-Cmetadata={entry}");
        let on: &[&str] = if cfg!(windows) { &["--target", ON_WINDOWS] } else { &[] };
        let words = [&["rustc", "--offline", "--release"], on, &["--crate-type", "staticlib", "--", &apart, "--print", "native-static-libs"]].concat();
        let says = cargo(&folder, &words, false)?.map_err(|says| {
            let lacks = cfg!(windows) && ["std", "core"].iter().any(|own| says.contains(&format!("can't find crate for `{own}`")));
            let more = if lacks { format!("\n  try: rustup target add {ON_WINDOWS}") } else { String::new() };
            format!("Rust could not build {}:\n{says}{more}", self.name)
        })?;
        let links = says.lines().find_map(|line| line.split_once("native-static-libs: ")).map_or("", |(_, links)| links);
        let built = folder.join("target").join(on.last().unwrap_or(&"")).join("release/liblidra_bridge.a");
        // Two bridges each have Rust's own library in them, so only the way in is left open.
        let run = |mut command: Command, what: &str| match command.output() {
            Ok(done) if done.status.success() => Ok(()),
            Ok(done) => Err(format!("{what} could not join the parts of {}:\n{}", self.name, String::from_utf8_lossy(&done.stderr).trim_end())),
            Err(why) => Err(format!("Lidra could not start {what}: {why}")),
        };
        let own = half.join(PART);
        let open = if cfg!(target_os = "macos") { "_lidra_entry" } else { "lidra_entry" };
        if cfg!(windows) {
            // No linker joins parts there, so the library stays one of many parts, and what
            // two bridges both hold goes in once.
            fs::copy(&built, &own).map_err(cannot(half))?;
        } else {
            let mut join;
            if cfg!(target_os = "macos") {
                // Clang tells the linker the system and the chip, which it wants to know there.
                join = Command::new("clang");
                join.args(["-r", "-nostdlib", &format!("-Wl,-u,{open},-alias,{open},_{entry},-exported_symbol,_{entry}")]);
            } else {
                join = Command::new("ld");
                join.args(["-r", "-u", open]);
            }
            join.arg("-o").arg(&own).arg(&built);
            run(join, "The linker")?;
            if !cfg!(target_os = "macos") {
                let mut close = Command::new("objcopy");
                close.arg(format!("--keep-global-symbol={open}")).arg(&own);
                run(close, "objcopy")?;
                let mut name = Command::new("objcopy");
                name.arg(format!("--redefine-sym={open}={entry}")).arg(&own);
                run(name, "objcopy")?;
            }
        }
        fs::write(half.join("links"), links).map_err(cannot(half))?;
        crate::languages::c::clang::link_helper(half, entry, &[own], &links.split_whitespace().map(str::to_string).collect::<Vec<_>>(), &self.name, self.glued)?;
        let _ = fs::remove_dir_all(&folder);
        Ok(())
    }
}

/// The first thing that Rust says is wrong, on one line.
fn first_error(says: &str) -> String {
    let line = says.lines().find(|line| line.contains("error")).unwrap_or_default();
    let what = line.split_once("error").map_or(line, |(_, rest)| rest.split_once(": ").map_or(rest, |(_, what)| what));
    let place = line.split_once(": error").map(|(place, _)| Path::new(place).components().rev().take(3).map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("/"));
    place.map_or(what.to_string(), |place| format!("{}: {what}", place.split(':').next().unwrap_or_default()))
}
