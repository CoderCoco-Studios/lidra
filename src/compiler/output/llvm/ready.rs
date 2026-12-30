//! The runtime that is built once and used by every program after it.

use super::inside::{self, Held};
use super::join::merged;
use super::small::{filled, small, without_headers};
use crate::shared::fingerprint::fingerprint;
use crate::shared::names::cache;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs Clang, and says what went wrong as the one who builds the program does.
pub type Run<'a> = &'a dyn Fn(Command) -> Result<(), String>;

/// Names a folder for the runtimes that a program needs, for the next build of the tool to hold.
pub const HOLD: &str = "LIDRA_HOLD";

/// Names the folder with musl for the runtimes of static programs, while those are made to be held.
pub const HOLD_MUSL: &str = "LIDRA_HOLD_MUSL";

/// The C library that a program is for, where the tool holds a runtime for each.
#[derive(Clone, Copy, PartialEq)]
pub enum Library {
    /// The only one that a system has, or glibc on Linux.
    Usual,
    Musl,
}

/// What the runtime is made of before Clang builds it.
pub struct Made {
    pub c: String,
    /// What comes from Lidra's own library, in LLVM's form.
    pub llvm: String,
    /// What it has, each with a stand-in for the steps that it is made of.
    pub holds: HashMap<String, String>,
    /// What each program fills in.
    pub open: HashSet<String>,
}

/// A runtime that is kept for the whole machine.
#[derive(Clone)]
pub struct Ready {
    folder: PathBuf,
    /// The same, where the tool holds it.
    pub held: Option<&'static Held>,
    pub holds: HashMap<String, String>,
    pub open: HashSet<String>,
}

pub fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))
}

/// Reads a text, whose lines may end as Windows ends them.
pub fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map(|text| if text.contains('\r') { text.replace("\r\n", "\n") } else { text }).map_err(|why| format!("Lidra could not read {}: {why}", path.display()))
}

/// Has one tool at a time make what is missing in a folder.
pub fn once(folder: &Path, is_there: impl Fn() -> bool, make: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    if is_there() {
        return Ok(());
    }
    fs::create_dir_all(folder).map_err(|why| format!("Lidra could not make {}: {why}", folder.display()))?;
    // Without the lock the same is made twice, which only takes longer.
    let lock = File::create(folder.join("lock"));
    let _held = lock.as_ref().map(File::lock);
    if is_there() { Ok(()) } else { make() }
}

/// Writes into the folder of runtimes for the next build of the tool, if there is to be one.
/// One tool at a time does, since Windows lets no two write the same file.
fn into_hold(make: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    std::env::var_os(HOLD).map_or(Ok(()), |to| once(Path::new(&to), || false, || make(Path::new(&to))))
}

/// What tells a program from an older or newer one in the same place.
fn told_apart(program: &Path) -> Option<String> {
    let about = fs::metadata(program).ok()?;
    let made = about.modified().ok().and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok());
    Some(format!("{} {made:?}", about.len()))
}

/// The same for one that the system finds by its name.
fn which(name: &OsStr) -> String {
    let folders = std::env::var_os("PATH").unwrap_or_default();
    let mut named = name.to_os_string();
    named.push(std::env::consts::EXE_SUFFIX);
    std::env::split_paths(&folders).map(|folder| folder.join(&named)).find_map(|path| told_apart(&path)).unwrap_or_default()
}

/// What tells one tool from another, whose runtime may be another.
fn this_tool() -> String {
    let own = std::env::current_exe().ok().and_then(|path| told_apart(&path));
    format!("{} {own:?}", env!("CARGO_PKG_VERSION"))
}

impl Ready {
    /// The runtime that these texts tell from others, made if this machine has none. The one
    /// that the tool holds is only for programs that it builds by itself.
    // @spec LLVM-020
    pub fn of(key: &[&str], by_clang: bool, library: Library, make: impl FnOnce() -> Made) -> Result<Ready, String> {
        let musl = |key: &str| format!("{key}-musl");
        let mut key = fingerprint(key.join("\n//\n") + crate::LIBRARY);
        let fits = Some(library).filter(|library| *library == Library::Musl).and_then(|_| inside::held(&musl(&key)));
        if let Some(held) = fits.or_else(|| inside::held(&key)).filter(|_| !by_clang) {
            return Ok(Ready::told(PathBuf::new(), Some(held), held.names));
        }
        if std::env::var_os(HOLD_MUSL).is_some() {
            key = musl(&key);
        }
        let folder = cache().join("runtime").join(fingerprint(this_tool() + &key));
        let names = folder.join("names");
        once(&folder, || names.exists(), || {
            let made = make();
            write(&folder.join("runtime.c"), &made.c)?;
            write(&folder.join("runtime.ll"), &made.llvm)?;
            let mut all: Vec<String> = made.holds.iter().map(|(name, text)| format!("{name} {text}\n")).chain(made.open.iter().map(|name| format!("{name}\n"))).collect();
            all.sort();
            // These say that the rest is there, so they come last and at once.
            let begun = folder.join("names.part");
            write(&begun, &all.concat())?;
            fs::rename(&begun, &names).map_err(|why| format!("Lidra could not write {}: {why}", names.display()))
        })?;
        into_hold(|to| {
            let to = to.join(&key);
            fs::create_dir_all(&to).and_then(|()| fs::copy(&names, to.join("names"))).map_err(|why| format!("Lidra could not write {}: {why}", to.display()))?;
            fs::write(folder.join("held"), to.to_string_lossy().as_bytes()).map_err(|why| format!("Lidra could not write {}: {why}", folder.display()))
        })?;
        let told = read(&names)?;
        Ok(Ready::told(folder, None, &told))
    }

    fn told(folder: PathBuf, held: Option<&'static Held>, names: &str) -> Ready {
        let mut ready = Ready { folder, held, holds: HashMap::new(), open: HashSet::new() };
        for line in names.lines() {
            match line.split_once(' ') {
                Some((name, text)) => {
                    ready.holds.insert(name.into(), text.into());
                }
                None => {
                    ready.open.insert(line.into());
                }
            }
        }
        ready
    }

    /// The runtime as machine code, for a program that this Clang builds. It is made quick
    /// however quickly the program is to be built. With it comes what the program
    /// may take into its own functions.
    // @spec LLVM-020
    pub fn object(&self, clang: Command, run: Run, own: &str) -> Result<(PathBuf, String), String> {
        let mut words: Vec<String> = clang.get_args().map(|word| word.to_string_lossy().into_owned()).filter(|word| !word.starts_with("-O")).collect();
        let hold = std::env::var_os(HOLD);
        words.extend(hold.iter().map(|_| "-DLIDRA_HELD".into()));
        // The folder of the program changes from build to build, and what is in it does not.
        let told: Vec<&String> = words.iter().enumerate().filter(|(at, _)| *at == 0 || words[at - 1] != "-I").map(|(_, word)| word).collect();
        let key = fingerprint(format!("{:?} {told:?} {}", clang.get_program(), which(clang.get_program())));
        let object = self.folder.join(format!("{key}.o"));
        let few = self.folder.join(format!("{key}.small"));
        let with = || {
            let mut command = Command::new(clang.get_program());
            command.args(&words).args(["-O2", "-ffunction-sections", "-fdata-sections"]);
            command
        };
        once(&self.folder, || object.exists(), || {
            let whole = self.folder.join(format!("{key}.ll"));
            as_llvm(with(), run, &self.folder.join("runtime.c"), &whole)?;
            let used = without_headers(&read(&whole)?, &read(&self.folder.join("runtime.c"))?);
            let text = merged(&used, &read(&self.folder.join("runtime.ll"))?, own);
            // Programs name what C keeps to its own file.
            let seen: String = text.lines().map(|line| if line.starts_with(['@', 'd']) { line.replacen(" internal ", " hidden ", 1) + "\n" } else { format!("{line}\n") }).collect();
            write(&whole, &seen)?;
            let quick = self.folder.join(format!("{key}.quick.ll"));
            let mut clang = with();
            clang.args(["-S", "-emit-llvm", "-o"]).arg(&quick).arg(&whole);
            run(clang)?;
            let made = read(&quick)?;
            write(&few, &small(&made))?;
            write(&quick, &filled(&made, own))?;
            let begun = if hold.is_some() {
                // What passes between a program and its runtime can differ from one LLVM to the
                // next, so the one that builds the programs builds this too.
                inside::machine_code(&quick, 2)?
            } else {
                let begun = self.folder.join(format!("{key}.part"));
                let mut clang = with();
                clang.args(["-Xclang", "-disable-llvm-passes", "-c", "-o"]).arg(&begun).arg(&quick);
                run(clang)?;
                begun
            };
            let _ = [whole, quick].map(fs::remove_file);
            fs::rename(&begun, &object).map_err(|why| format!("Lidra could not write {}: {why}", object.display()))
        })?;
        into_hold(|_| {
            let to = PathBuf::from(read(&self.folder.join("held"))?);
            fs::copy(&object, to.join("object")).and_then(|_| fs::copy(&few, to.join("small"))).map(|_| ()).map_err(|why| format!("Lidra could not write {}: {why}", to.display()))
        })?;
        Ok((object, read(&few)?))
    }
}

impl Ready {
    /// Keeps how a static program is linked with this runtime, with musl's files in a folder.
    /// Gives what links this one so.
    // @spec LINUX-010
    pub fn hold_static(&self, musl: &Path, parts: &[PathBuf], built: &Path) -> Result<Command, String> {
        const START: [&str; 14] = ["ld.lld", "-static", "-pie", "--no-dynamic-linker", "-z", "text", "-z", "relro", "-z", "now", "--gc-sections", "--eh-frame-hdr", "-o", "BUILT"];
        let to = PathBuf::from(read(&self.folder.join("held"))?);
        let files = to.with_file_name("files");
        let cannot = |why: std::io::Error| format!("Lidra could not write {}: {why}", files.display());
        fs::create_dir_all(&files).map_err(cannot)?;
        let mut said: Vec<String> = START[1..].iter().map(|word| word.to_string()).collect();
        let mut link = Command::new(START[0]);
        link.args(&START[1..START.len() - 1]).arg(built);
        for part in ["rcrt1.o", "crti.o", "PROGRAM", "RUNTIME", "memory.o", "libc.a", "builtins.a", "crtn.o"] {
            match part {
                "PROGRAM" => {}
                "RUNTIME" => {
                    link.args(parts);
                }
                name => {
                    let path = musl.join(name);
                    let named = format!("{}-{name}", fingerprint(fs::read(&path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()))?));
                    fs::copy(&path, files.join(&named)).map_err(cannot)?;
                    link.arg(&path);
                    said.push(format!("FILE {named}"));
                    continue;
                }
            }
            said.push(part.into());
        }
        write(&to.join("link"), &(said.join("\n") + "\n"))?;
        Ok(link)
    }

    /// Keeps how Clang links a program with this runtime, and each file that it links with it.
    pub fn hold_link(&self, link: &Command, parts: &[PathBuf], built: &Path) -> Result<(), String> {
        if std::env::var_os(HOLD).is_none() {
            return Ok(());
        }
        let to = PathBuf::from(read(&self.folder.join("held"))?);
        let told = Command::new(link.get_program()).args(link.get_args()).arg("-###").output().map_err(|why| format!("Lidra could not start Clang: {why}"))?;
        let told = String::from_utf8_lossy(&told.stderr).into_owned();
        let line = told.lines().find(|line| line.split('"').nth(1).is_some_and(|tool| tool.contains("wasm-ld") || tool.contains("ld.lld"))).ok_or("Clang does not say how it links")?;
        let words: Vec<String> = line.split('"').skip(3).step_by(2).map(|word| word.replace("\\\\", "\\")).collect();
        let folders: Vec<&str> = words.iter().filter_map(|word| word.strip_prefix("-L")).collect();
        let mut said = Vec::new();
        for word in words.iter().filter(|word| !word.starts_with("-L")) {
            let library = word.strip_prefix("-l").map(|name| name.strip_prefix(':').map_or(format!("lib{name}.a"), String::from));
            let path = library.and_then(|name| folders.iter().map(|folder| Path::new(folder).join(&name)).find(|path| path.exists())).unwrap_or_else(|| word.into());
            // Clang names its own file for a program that is not machine code yet.
            let stem = parts[0].file_stem().unwrap_or_default().to_string_lossy();
            let is_program = path == parts[0] || path.file_name().is_some_and(|name| name.to_string_lossy().starts_with(&format!("{stem}-"))) && path.extension().is_some_and(|ending| ending == "o") && !path.exists();
            said.push(match parts.iter().position(|part| *part == path) {
                _ if path == built => "BUILT".to_string(),
                _ if is_program => "PROGRAM".to_string(),
                Some(1) => "RUNTIME".to_string(),
                _ if path.is_absolute() && path.is_file() => {
                    // Runtimes share most of these.
                    let holds = fs::read(&path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()))?;
                    let name = format!("{}-{}", fingerprint(&holds), path.file_name().unwrap_or_default().to_string_lossy());
                    let files = to.with_file_name("files");
                    into_hold(|_| fs::create_dir_all(&files).and_then(|()| fs::write(files.join(&name), holds)).map_err(|why| format!("Lidra could not write {}: {why}", files.display())))?;
                    format!("FILE {name}")
                }
                _ => word.to_string(),
            });
        }
        into_hold(|_| write(&to.join("link"), &said.join("\n")))
    }
}

/// Has Clang write C in LLVM's form, with nothing in it made quicker yet.
pub fn as_llvm(mut clang: Command, run: Run, from: &Path, to: &Path) -> Result<(), String> {
    clang.args(["-Xclang", "-disable-llvm-passes", "-Xclang", "-disable-O0-optnone", "-femit-all-decls", "-S", "-emit-llvm", "-o"]).arg(to).arg(from);
    run(clang)
}
