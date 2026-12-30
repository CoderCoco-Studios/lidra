//! Packages with which other languages call a library written in Lidra. The design is in
//! docs/intent/called.

mod built;
mod c;
mod go;
mod java;
mod js;
mod keys;
mod names;
mod python;
mod rust;
mod surface;
mod trial;
mod wheel;

use crate::compiler::check::held::Held;
pub use surface::Surface;
use trial::Numbers;

use crate::compiler::output::build::Workshop;
use crate::compiler::output::Program;
use crate::compiler::check::checker::Checked;
use crate::compiler::output::emit::Emitter;
use crate::languages::imports::libraries::{Host, Libraries};
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::shared::fingerprint::fingerprint;
use crate::Stop;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The languages that a package can be for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Language {
    C,
    Js,
    Python,
    Java,
    Rust,
    Go,
}

const LANGUAGES: [(&str, Language); 6] = [("c", Language::C), ("js", Language::Js), ("python", Language::Python), ("java", Language::Java), ("rust", Language::Rust), ("go", Language::Go)];

/// The words for them, as a message lists them.
pub fn listed() -> String {
    let words = languages();
    format!("{} or {}", words[..words.len() - 1].join(", "), words[words.len() - 1])
}

pub fn language(word: &str) -> Result<Language, Stop> {
    let known = LANGUAGES.iter().find(|(known, _)| *known == word).map(|(_, language)| *language);
    known.ok_or_else(|| format!("lidra export writes a package for {}, not for {word}.", listed()).into())
}

pub fn languages() -> Vec<&'static str> {
    LANGUAGES.iter().map(|(word, _)| *word).collect()
}

/// Why a package cannot have a name in a language, if it cannot.
// @spec CALLED-007
pub fn no_name(language: &str, name: &str) -> Option<String> {
    let part = |part: &str| part.starts_with(|first: char| first.is_ascii_lowercase() || first.is_ascii_digit()) && part.chars().all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || "-._".contains(letter));
    let (fits, wanted) = match language {
        "js" => (name.strip_prefix('@').map_or(part(name), |scoped| scoped.split_once('/').is_some_and(|(scope, name)| part(scope) && part(name))), "small letters, digits and -, such as shop-prices or @shop/prices"),
        "python" => (part(name) && !name.contains("..") && name.ends_with(|last: char| last.is_ascii_alphanumeric()) && !name.starts_with(|first: char| first.is_ascii_digit()), "small letters, digits and -, such as shop-prices"),
        "java" => (java::is_name(name), "small letters, digits and -, after its group, such as com.example:shop-prices"),
        "rust" => (part(name) && name.starts_with(|first: char| first.is_ascii_lowercase()) && !name.contains('.'), "small letters, digits and -, such as shop-prices"),
        "go" => (go::is_name(name), "the place that Go gets it from, such as github.com/acme/shop-prices"),
        _ => (name.starts_with(|first: char| first.is_ascii_lowercase()) && name.chars().all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_'), "small letters, digits and _, such as shop_prices"),
    };
    if fits && names::is_own(language, name) {
        return Some(format!("a package for {language} cannot be called {name}, which {language} has itself"));
    }
    (!fits).then(|| format!("a package for {language} has a name of {wanted}"))
}

/// The machine's system and processor, as npm names them.
fn system() -> String {
    let system = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let processor = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("{system}-{processor}")
}

fn write(path: &Path, what: impl AsRef<[u8]>) -> Result<(), String> {
    fs::write(path, what).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))
}

fn folder(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|why| format!("Lidra could not make {}: {why}", path.display()))
}

/// Runs a compiler, and says what it says where it fails.
fn done(mut command: Command) -> Result<(), String> {
    let done = command.output().map_err(|why| crate::compiler::output::build::no_clang(&why))?;
    if done.status.success() { Ok(()) } else { Err(format!("Clang could not build the package. That is a fault in Lidra or its setup, not in your file.\n{}", String::from_utf8_lossy(&done.stderr).trim_end())) }
}

/// How everything native in a package is compiled.
const NATIVE: [&str; 8] = ["-std=c11", crate::compiler::output::build::SIGNED, "-O2", "-w", "-ffp-contract=off", "-fno-math-errno", "-fPIC", "-fvisibility=hidden"];

/// What a native library is made of beside its own C.
struct Inside<'p> {
    /// What the names that others see start with.
    core: &'p str,
    /// The objects of the libraries that it brings along.
    parts: Vec<String>,
}

impl Inside<'_> {
    /// Compiles a native library and the C files around it, each to an object of its name. The
    /// first is the library itself, with those that it brings along inside.
    fn compiled(&self, at: &Path, program: &Program, parts: &[&str], headers: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
        let clang = || {
            let mut command = Command::new("clang");
            command.args(NATIVE);
            command
        };
        let one = |from: &Path| {
            let object = from.with_extension("o");
            let mut command = clang();
            command.arg("-c").arg("-o").arg(&object).arg(from).args(headers.iter().flat_map(|headers| [std::ffi::OsStr::new("-I"), headers.as_os_str()]));
            done(command).map(|()| object)
        };
        let core = one(&program.source(&at.join("core.c"), clang(), &done)?[0])?;
        let around = parts.iter().map(|part| one(&at.join(format!("{part}.c")))).collect::<Result<Vec<_>, _>>()?;
        let objects: Vec<PathBuf> = [core].into_iter().chain(around).collect();
        if !self.parts.is_empty() {
            self.joined(&objects[0])?;
        }
        Ok(objects)
    }

    /// Joins the libraries to an object, and hides all their names, so that a program can have
    /// two packages that bring the same one.
    // @spec CALLED-073
    fn joined(&self, object: &Path) -> Result<(), String> {
        let whole = object.with_extension("whole.o");
        let seen = format!("{}call", self.core);
        let mut join = Command::new("clang");
        join.args(["-r", "-nostdlib", "-o"]).arg(&whole).arg(object).args(&self.parts);
        if cfg!(target_os = "macos") {
            join.arg(format!("-Wl,-exported_symbol,_{seen}"));
        }
        done(join)?;
        if cfg!(target_os = "macos") {
            return copy(&whole, object);
        }
        let mut hide = Command::new("objcopy");
        hide.arg(format!("--keep-global-symbol={seen}")).arg(&whole).arg(object);
        done(hide)
    }

    /// Puts the library in a system's folder, in place of the one before.
    fn alone(&self, at: &Path, program: &Program, native: &Path) -> Result<(), String> {
        folder(native)?;
        for old in fs::read_dir(native).into_iter().flatten().flatten().map(|file| file.path()).filter(|file| file.extension().is_some_and(|ending| ending == "a")) {
            let _ = fs::remove_file(old);
        }
        packed(&self.compiled(at, program, &[], &[])?, &native.join(format!("lib{}.a", library(self.core))))
    }
}

/// Puts the helpers of a library's libraries in one file, one after the other, and gives
/// that and what stands for it.
// @spec CARRIED-003
fn helpers(workshop: &Workshop, libraries: &Libraries) -> Result<Option<(PathBuf, String)>, String> {
    let folder = workshop.0.join("helpers");
    if !libraries.pack_helpers(&folder)? {
        return Ok(None);
    }
    let mut whole = Vec::new();
    all_in(&folder, "", &mut whole).map_err(|why| format!("Lidra could not read {}: {why}", folder.display()))?;
    whole.extend([0; 24]);
    let print = fingerprint(&whole)[..24].to_string();
    let to = workshop.0.join("helpers.all");
    write(&to, whole)?;
    Ok(Some((to, print)))
}

/// Adds each file in a folder: how long its path is, whether it is a program, its size, its
/// path and what it holds.
fn all_in(folder: &Path, before: &str, to: &mut Vec<u8>) -> std::io::Result<()> {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.path())).collect::<Result<_, _>>()?;
    entries.sort();
    for path in entries {
        let name = format!("{before}{}", path.file_name().unwrap_or_default().to_string_lossy());
        if path.is_dir() {
            all_in(&path, &format!("{name}/"), to)?;
            continue;
        }
        let what = fs::read(&path)?;
        #[cfg(unix)]
        let runs = std::os::unix::fs::PermissionsExt::mode(&fs::metadata(&path)?.permissions()) & 0o111 != 0;
        #[cfg(not(unix))]
        let runs = false;
        for number in [name.len(), usize::from(runs), what.len()] {
            to.extend((number as i64).to_ne_bytes());
        }
        to.extend(name.as_bytes());
        to.extend(what);
    }
    Ok(())
}

/// Makes an object of a file, which the library then has in its memory.
fn held_in(at: &Path, file: &Path, core: &str) -> Result<String, String> {
    // Without the note, Linux takes it that the program runs code on its stack.
    let (section, mark, note) = if cfg!(target_os = "macos") { ("__TEXT,__const", "_", "") } else { (".rodata", "", ".section .note.GNU-stack,\"\",@progbits\n") };
    let name = format!("{mark}{core}files");
    let from = at.join("files.s");
    write(&from, format!(".section {section}\n.globl {name}\n.balign 16\n{name}:\n.incbin \"{}\"\n{note}", file.display()))?;
    let object = at.join("files.o");
    let mut make = Command::new("clang");
    make.arg("-c").arg("-o").arg(&object).arg(&from);
    done(make)?;
    Ok(object.display().to_string())
}

/// What says in a system's folder which version of the library it holds.
const MADE: &str = "made.txt";

/// The folders of a package for the systems that it has a library for.
fn systems(home: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(home).into_iter().flatten().flatten().map(|folder| folder.path()).filter(|folder| folder.join(MADE).is_file())
}

/// The systems whose library is not of this version.
fn older(home: &Path, core: &str) -> Vec<String> {
    let folders = systems(home).filter(|folder| fs::read_to_string(folder.join(MADE)).is_ok_and(|made| made != core));
    let mut older: Vec<String> = folders.filter_map(|folder| Some(folder.file_name()?.to_string_lossy().into_owned())).collect();
    older.sort();
    older
}

/// The wheels in a package for Python, one for each system.
fn wheels(home: &Path) -> impl Iterator<Item = String> {
    let mut all: Vec<String> = fs::read_dir(home).into_iter().flatten().flatten().map(|file| file.file_name().to_string_lossy().into_owned()).filter(|name| name.ends_with(".whl")).collect();
    all.sort();
    all.into_iter()
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    fs::copy(from, to).map(|_| ()).map_err(|why| format!("Lidra could not write {}: {why}", to.display()))
}

/// What `packages.lid` says about a package.
pub struct About<'p> {
    pub version: &'p str,
    pub name: Option<&'p str>,
}

impl<'p> About<'p> {
    // @spec CALLED-007
    pub fn of(libraries: &'p Libraries, program: &str, language: Language) -> About<'p> {
        let (version, exports) = libraries.exports(program);
        let name = exports.iter().find(|(word, _)| LANGUAGES.contains(&(word.as_str(), language))).and_then(|(_, name)| name.as_deref());
        About { version: version.unwrap_or(FIRST), name }
    }
}

/// What stands in the way of a package for one of these languages, though not for all.
// @spec CALLED-008, CALLED-009
pub fn bars(checked: &Checked, surface: &Surface, language: Option<Language>, libraries: &Libraries, program: &str) -> Vec<Problem> {
    let (version, exports) = libraries.exports(program);
    let languages: Vec<Language> = LANGUAGES.iter().filter(|(word, known)| language.map_or(exports.iter().any(|(promised, _)| promised == word), |language| language == *known)).map(|(_, language)| *language).collect();
    let mut bars: Vec<Problem> = languages.iter().flat_map(|language| keys::bars(checked, surface, *language)).collect();
    let version = version.unwrap_or(FIRST);
    // @spec CARRIED-001
    bars.extend(libraries.left_behind(checked).into_iter().filter(|_| !languages.is_empty()).map(|(span, library, why)| {
        let what = format!("a package cannot bring {} for {} along, since {why}", library.name, crate::languages::imports::packages::language_name(&library.language));
        Problem::new(span, what).note("instead: a function that the caller gives, which does that work")
    }));
    let start = checked.world.trees[1].module.as_ref().map_or(Span::new(1, 0, 0), |module| module.span);
    for (language, name, fits) in [(Language::Js, "JavaScript", rust::is_version(version)), (Language::Python, "Python", wheel::version(version).is_some()), (Language::Rust, "Rust", rust::is_version(version))] {
        if languages.contains(&language) && !fits {
            bars.push(Problem::new(start, format!("a package for {name} cannot have the version {version}")).note("instead: a version such as 1.2.0 or 1.2.0-beta.1"));
        }
    }
    let name = exports.iter().find(|(word, _)| word == "go").and_then(|(_, name)| name.as_deref());
    if let Some(what) = go::version_bar(name, version).filter(|_| languages.contains(&Language::Go)) {
        bars.push(Problem::new(start, what).note("instead: a version such as 1.2.0, and from 2.0.0 on a name such as github.com/acme/shop-prices/v2"));
    }
    bars
}

/// The version of a library that says none.
const FIRST: &str = "0.1.0";

/// Links what the package's language loads while the program runs.
fn shared(objects: &[PathBuf], to: &Path) -> Result<(), String> {
    let mut link = Command::new("clang");
    link.arg("-shared").args(cfg!(target_os = "linux").then_some("-Wl,-z,nodelete,-s")).arg("-o").arg(to).args(objects).args(["-lm", "-lpthread"]);
    done(link)
}

/// Puts what a program links in into one file.
fn packed(objects: &[PathBuf], to: &Path) -> Result<(), String> {
    let _ = fs::remove_file(to);
    let mut pack = Command::new("ar");
    pack.arg("rcs").arg(to).args(objects);
    done(pack)
}

/// The name of a library that programs link in. Each version has its own, so that none is
/// taken for another.
fn library(core: &str) -> &str {
    core.trim_end_matches('_')
}

/// How the system names a library that programs load.
const ENDING: &str = if cfg!(target_os = "macos") { "dylib" } else if cfg!(windows) { "dll" } else { "so" };

/// Writes a package beside the file, and says where.
// @spec CALLED-001, CALLED-002
#[allow(clippy::too_many_arguments)]
pub fn export(checked: &Checked, libraries: &Libraries, emitter: &mut Emitter, workshop: &Workshop, surface: &Surface, language: Language, about: About, path: &Path) -> Result<String, Stop> {
    let world = &checked.world;
    let consts = emitter.offered_consts(workshop, surface)?;
    let About { version, name } = about;
    let sources: String = world.files.0.iter().map(|file| file.text.as_str()).collect::<String>() + &libraries.prints();
    // @spec CARRIED-003
    let in_web = language == Language::Js && surface.native().is_none();
    let helpers = if in_web { None } else { helpers(workshop, libraries)? };
    let sources = sources + helpers.as_ref().map_or("", |(_, print)| print);
    let core = format!("lidra_{}_", &fingerprint(&sources)[..24]);
    let program = emitter.library(workshop, surface, &core, helpers.as_ref().map(|(_, print)| print.as_str()), if in_web { Host::Wasm } else { Host::Package })?;
    let mut parts = if in_web { vec![] } else { libraries.packed()? };
    if let Some((files, _)) = &helpers {
        parts.push(held_in(&workshop.0, files, &core)?);
    }
    let whole = Inside { core: &core, parts };
    let start = names::snake(match language {
        Language::C => name.unwrap_or(&surface.name),
        _ => &surface.name,
    });
    let word = LANGUAGES.iter().find(|(_, known)| *known == language).map_or("", |(word, _)| word);
    let home = path.with_file_name(format!("{}_{word}", names::snake(&surface.name)));
    // @spec CALLED-010, CALLED-011
    let trials = trial::trials(world, surface, match language {
        Language::Js => Numbers { int: (1 << 53) - 1, own_json: true, ..Numbers::default() },
        Language::Python => Numbers { own_json: true, ..Numbers::default() },
        Language::Java => Numbers { natural: i64::MAX.into(), own_duration: true, ..Numbers::default() },
        _ => Numbers::default(),
    });
    let lines: String = trials.iter().map(|trial| format!("{} {}\n", trial.at, trial.bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>())).collect();
    let values = workshop.0.join("values.txt");
    write(&values, lines)?;
    let making = built::Making { world, surface, consts: &consts, name, version, core: &core, program, whole, home: &home, values: &values, workshop, word, start: &start, in_web, libraries };
    let tried = match language {
        Language::C => built::for_c(making)?,
        Language::Js => built::for_js(making)?,
        Language::Python => built::for_python(making)?,
        Language::Java => built::for_java(making)?,
        Language::Rust => built::for_rust(making)?,
        Language::Go => built::for_go(making)?,
    };
    let mut wrote = format!("Wrote {}", home.display());
    // @spec CALLED-006
    if home.join(system()).is_dir() {
        write(&home.join(system()).join(MADE), &core)?;
    }
    for old in wheels(&home).filter(|old| fs::read(home.join(old)).is_ok_and(|bytes| !bytes.windows(core.len()).any(|part| part == core.as_bytes()))) {
        wrote += &format!("\nIts file {old} holds another version of the library. Run lidra export on that system again.");
    }
    for older in older(&home, &core) {
        wrote += &format!("\nIts folder {older} holds another version of the library. Run lidra export on that system again.");
    }
    match tried {
        (None, name) => Ok(format!("{wrote}\nIt was not tried, because {name} is not installed here.")),
        (Some(mut trial), name) => {
            let ran = trial.output().map_err(|why| format!("Lidra could not start {name}: {why}"))?;
            let says = String::from_utf8_lossy(&ran.stdout);
            if !ran.status.success() {
                let first = says.split(' ').next().and_then(|at| at.parse().ok()).and_then(|at| surface.crossing().nth(at));
                let of = first.map_or(String::new(), |of| format!(" {}", world.a(of)));
                return Err(format!("{wrote}, but{of} did not come through it as it was. That is a fault in Lidra, not in your file.\n{says}{}", String::from_utf8_lossy(&ran.stderr)).into());
            }
            Ok(format!("{wrote}\nTried it in {name} with {} values of its types.", says.trim()))
        }
    }
}
