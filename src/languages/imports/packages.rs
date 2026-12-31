//! `project.lid`: what a program is built as, its packages in other languages, their
//! lock, and the runtimes they need.

use crate::compiler::ast::problem::{show, Problem};
use crate::languages::java;
use crate::languages::python;
use crate::shared::fingerprint::fingerprint;
pub use crate::shared::names::{cache, moved, file_name, typings_file, ENDING, HERE, LIDRA, SYSTEMS};
use crate::compiler::ast::source::{File, Files, Span};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

mod fetch;
mod file;
mod files;
pub use fetch::*;
pub use file::*;
pub use files::*;

pub const FILE: &str = "project.lid";
pub const LOCK: &str = "packages.lock";

/// What the helper is called where the packages are.
pub const HELPER_FILE: &str = "lidra-helper.mjs";

/// What runs beside every library in Node.
const HELPER: &str = concat!(include_str!("../js/helper/shared.mjs"), include_str!("../js/helper/helper.mjs"));

/// The languages Lidra calls, with the runtime that it needs.
const LANGUAGES: [(&str, Option<&str>); 6] = [("js", Some("node")), ("python", Some("python")), ("java", Some("java")), ("rust", None), ("go", None), ("c", None)];
/// The runtimes Lidra knows, as a sentence names them.
const RUNTIMES: [(&str, &str); 3] = [("node", "Node"), ("python", "Python"), ("java", "Java")];

#[derive(Default, Debug, Clone)]
pub struct Packages {
    /// The program that the file is for.
    pub program: String,
    pub needs: Vec<Need>,
    /// What `lidra build` makes of it, such as `page`, or nothing for a program for this computer.
    pub builds: Vec<String>,
    /// The version that other languages see, and the languages that it must be possible to
    /// make a package for, each with the package's name there if it has one of its own.
    pub version: Option<String>,
    pub exports: Vec<(String, Option<String>)>,
    pub packages: Vec<Package>,
    /// Who the app is, for one that is installed.
    pub app: Option<App>,
    /// What others can use, where this is a package of its own.
    pub publishes: Option<Publishes>,
    /// The oldest Lidra that can read it.
    pub lidra: Option<String>,
}

impl Packages {
    /// What a program beside the file is built as. The file is about one of them only.
    pub fn builds_of(&self, name: &str) -> &[String] {
        if self.program == name { &self.builds } else { &[] }
    }
}

/// An app as phones and their stores know it.
#[derive(Debug, Clone, Default)]
pub struct App {
    /// Its name among all apps, such as `com.example.todo`. It never changes.
    pub identity: String,
    pub version: String,
    /// What the person reads under its icon.
    pub name: String,
    /// A picture beside the program.
    pub icon: Option<String>,
}

/// Whether both Google's and Apple's stores take this as an app's identity.
fn is_identity(name: &str) -> bool {
    let part = |part: &str| part.starts_with(|first: char| first.is_ascii_lowercase()) && part.chars().all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit());
    name.split('.').count() > 1 && name.split('.').all(part)
}

/// What a package written in Lidra says to those who use it.
#[derive(Debug, Clone)]
pub struct Publishes {
    pub span: Span,
    pub name: String,
    pub version: Version,
    pub license: Option<String>,
    /// The modules that it offers beside the one of the first line.
    pub modules: Vec<(String, Span)>,
    /// The versions that nobody should take any more, each with the reason.
    pub withdrawn: Vec<(Version, String)>,
}

/// The version of a package written in Lidra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub [u32; 3]);

impl Version {
    pub fn read(text: &str) -> Option<Version> {
        let parts: Vec<u32> = text.split('.').map(|part| part.parse().ok()).collect::<Option<_>>()?;
        Some(Version(parts.try_into().ok()?)).filter(|version| version.to_string() == text)
    }

    /// The part that two versions share when a program made for one still runs with the
    /// other: the first number, or below 1.0.0 the second.
    // @spec PUB-032, PUB-034
    pub fn line(self) -> (u32, u32) {
        let [first, second, _] = self.0;
        if first == 0 { (0, second) } else { (first, 0) }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [first, second, third] = self.0;
        write!(to, "{first}.{second}.{third}")
    }
}

/// What is wrong with the name of a package written in Lidra, if anything is.
// @spec PUB-054
pub fn misnamed(name: &str, placed: bool) -> Option<String> {
    let good = |part: &str| part.starts_with(|first: char| first.is_ascii_alphanumeric()) && part.chars().all(|letter| letter.is_ascii_alphanumeric() || "-_.".contains(letter)) && !part.ends_with('.');
    if !name.split('/').all(good) {
        return Some(format!("{name} is no name of a package. It has letters, digits, - and _, as in ann/colors"));
    }
    (!placed && !name.contains('/')).then(|| format!("{name} has no owner before it, as in ann/colors, so its line says where it is: from and a folder or an address"))
}

/// A runtime, and the lowest version of it that will do.
#[derive(Debug, Clone)]
pub struct Need {
    pub runtime: String,
    pub version: String,
    pub exactly: bool,
}

#[derive(Debug, Clone)]
pub struct Package {
    pub span: Span,
    pub language: String,
    pub name: String,
    pub version: String,
    /// The folder it is in, where it comes from no registry.
    pub from: Option<String>,
    /// Whether it is the system's own, whose version nobody here chooses.
    pub system: bool,
    /// The optional parts of it that the program uses.
    pub features: Vec<String>,
    /// Why its install scripts may run.
    pub scripts: Option<String>,
}

/// How a name of something that the browser itself has starts.
pub const BROWSER: &str = "browser:";

/// Whether this names a JavaScript file beside the program. As in JavaScript itself it
/// starts with a dot, since a package can be called `decimal.js`.
pub fn is_js_file(library: &str) -> bool {
    library.starts_with("./") || library.starts_with("../")
}

/// Whether a language brings this library along itself, or it stands beside the program.
// @spec PKG-003
pub fn is_standard(language: &str, library: &str) -> bool {
    language == "js" && (library.starts_with("node:") || library.starts_with(BROWSER) || is_js_file(library)) || language == "python" && (python::is_file(library) || python::is_standard(library)) || language == "java" && (java::is_file(library) || java::is_standard(library)) || language == "c" && crate::languages::c::clang::is_file(library) || language == "rust" && crate::languages::rust::crates::is_file(library) || language == "go" && (crate::languages::go::modules::is_file(library) || crate::languages::go::modules::is_standard(library))
}

/// Whether a library is a file beside the program.
pub fn is_beside(language: &str, library: &str) -> bool {
    is_standard(language, library) && !library.starts_with("node:") && !library.starts_with(BROWSER) && !(language == "go" && crate::languages::go::modules::is_standard(library)) && !(language == "python" && !python::is_file(library)) && !(language == "java" && !java::is_file(library))
}

/// A language's own name, for a sentence.
pub fn language_name(language: &str) -> &'static str {
    match language {
        "js" => "JavaScript",
        "python" => "Python",
        "java" => "Java",
        "rust" => "Rust",
        "go" => "Go",
        _ => "C",
    }
}

/// The package that an import reaches into: `lodash` for `lodash/fp`.
pub fn package_of(library: &str) -> String {
    let parts = if library.starts_with('@') { 2 } else { 1 };
    library.split('/').take(parts).collect::<Vec<_>>().join("/")
}

/// The package that an import of this language reaches into, by what the program lists. A
/// Go import names a package of a module, and only the list says where the module ends.
pub fn package_in(packages: &Packages, language: &str, library: &str) -> String {
    if language == "python" {
        return library.split('/').next().unwrap_or_default().into();
    }
    if language == "java" {
        return library.into();
    }
    if language != "go" {
        return package_of(library);
    }
    let within = |name: &str| library.strip_prefix(name).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    let listed = packages.packages.iter().filter(|package| package.language == language && within(&package.name)).max_by_key(|package| package.name.len());
    listed.map_or_else(|| crate::languages::go::modules::likely(library), |package| package.name.clone())
}

pub fn runtime_of(language: &str) -> Option<&'static str> {
    LANGUAGES.iter().find(|(known, _)| *known == language).and_then(|(_, runtime)| *runtime)
}

pub fn is_language(word: &str) -> bool {
    LANGUAGES.iter().any(|(known, _)| *known == word)
}

pub fn runtime_name(runtime: &str) -> &'static str {
    RUNTIMES.iter().find(|(known, _)| *known == runtime).map_or("", |(_, name)| name)
}

pub fn no_language(word: &str) -> String {
    format!("{word} is no language that Lidra calls. It calls {}", LANGUAGES.map(|(language, _)| language).join(", "))
}

// ---- Systems ----

/// Says once on each machine that no test has run on a system like it, if so.
// @spec SYS-002
pub fn untested() -> Option<String> {
    let kind = kind_untested(std::env::consts::OS, std::env::consts::ARCH)?;
    let told = cache().join(format!("untested {}", env!("CARGO_PKG_VERSION")));
    if told.exists() {
        return None;
    }
    let _ = fs::create_dir_all(cache()).and_then(|()| fs::write(told, ""));
    Some(format!("Lidra is not tested on {kind} yet. It goes on, and may fail in ways of its own."))
}

/// What a system without tests is called, or nothing where they run.
fn kind_untested(system: &str, chip: &str) -> Option<String> {
    let name = match (system, chip) {
        ("linux", "x86_64" | "aarch64") | ("windows", "x86_64") => return None,
        ("macos", "aarch64") => "macOS".into(),
        ("macos", _) => "a Mac with an Intel chip".into(),
        ("linux", _) => format!("Linux on {chip}"),
        ("windows", _) => format!("Windows on {chip}"),
        _ => format!("{system} on {chip}"),
    };
    Some(name)
}

// ---- Files and tools ----

/// Where a file or folder really is, past every link. Windows writes that in a form of its
/// own, `\\?\C:\`, which Clang, Java and others cannot read.
pub fn real_path(path: impl AsRef<Path>) -> std::io::Result<PathBuf> {
    let real = fs::canonicalize(path)?;
    let plain = real.to_str().and_then(|text| text.strip_prefix(r"\\?\")).filter(|text| text.as_bytes().get(1) == Some(&b':'));
    Ok(plain.map_or(real.clone(), PathBuf::from))
}

/// What stands for the content of a folder of the program's own.
pub fn print_of(folder: &Path) -> Result<String, String> {
    fn walk(folder: &Path, all: &mut BTreeMap<PathBuf, Vec<u8>>) -> std::io::Result<()> {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            let built = || path.file_name().is_some_and(|name| name == "target") && folder.join("Cargo.toml").exists();
            if path.file_name().is_some_and(|name| name == "node_modules" || name == ".git") || built() {
                continue;
            }
            if path.is_dir() {
                walk(&path, all)?;
            } else {
                all.insert(path.clone(), fs::read(&path)?);
            }
        }
        Ok(())
    }
    let mut all = BTreeMap::new();
    walk(folder, &mut all).map_err(|why| format!("Lidra could not read {}: {why}", folder.display()))?;
    let whole: Vec<u8> = all.into_iter().flat_map(|(path, bytes)| [path.strip_prefix(folder).unwrap_or(&path).to_string_lossy().as_bytes(), b"\0", &bytes, b"\0"].concat()).collect();
    Ok(format!("lidra-{}", fingerprint(whole)))
}

/// What a program needs of a runtime, going by the one on this machine.
// @spec PKG-021
pub fn need_here(runtime: &str) -> Need {
    let lowest = match runtime {
        "python" => python::LOWEST,
        "java" => java::LOWEST,
        _ => "22.13",
    };
    let version = version_here(runtime).unwrap_or_else(|| lowest.into());
    // What Java can do changes only with the first number.
    let parts = if runtime == "java" { 1 } else { 2 };
    Need { runtime: runtime.into(), version: version.split('.').take(parts).collect::<Vec<_>>().join("."), exactly: false }
}

/// The version of a runtime as a `needs` line gives it: 22.13 for 22.13.1.
pub fn needs_line(runtime: &str) -> String {
    format!("needs {runtime} {}", need_here(runtime).version)
}

/// The project's file of a folder. One that has none gets its name from its program.
pub fn open(folder: &Path) -> Result<Packages, String> {
    let path = folder.join(FILE);
    if let Ok(text) = fs::read_to_string(&path) {
        let (packages, problem) = read(&text, 0);
        return match problem {
            None => Ok(packages),
            Some(problem) => Err(show(&Files(vec![File::new(FILE.into(), text)]), vec![problem], &[None]).trim_end().to_string()),
        };
    }
    let names = fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|entry| entry.file_name().into_string().ok());
    let programs: Vec<String> = names.filter(|name| name.ends_with(".lid")).filter_map(|name| fs::read_to_string(folder.join(name)).ok()).filter(|text| text.lines().any(|line| line.starts_with("fn main(") || line.starts_with("app "))).collect();
    let module = |text: &String| text.lines().find_map(|line| line.strip_prefix("module ")).and_then(|rest| rest.split_whitespace().next()).map(str::to_string);
    match &programs[..] {
        [one] => module(one).map(|program| Packages { program, ..Packages::default() }),
        _ => None,
    }
    .ok_or_else(|| format!("This folder has no {}, and no one program to start it for.\n  try: write {} with the line: project Shop", FILE, FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec SYS-002
    #[test]
    fn a_system_without_tests_is_named() {
        for (system, chip) in [("linux", "x86_64"), ("windows", "x86_64")] {
            assert_eq!(kind_untested(system, chip), None);
        }
        assert_eq!(kind_untested("macos", "aarch64").unwrap(), "macOS");
        assert_eq!(kind_untested("macos", "x86_64").unwrap(), "a Mac with an Intel chip");
        assert_eq!(kind_untested("linux", "aarch64"), None);
        assert_eq!(kind_untested("linux", "riscv64").unwrap(), "Linux on riscv64");
    }

    // @spec SYS-030
    #[test]
    fn a_package_that_npm_keeps_from_a_system_is_known() {
        let folder = std::env::temp_dir().join(format!("lidra-kept-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let lock = "js \"some\" 1.0.0 \"x\" os \"linux\" os \"darwin\"\njs \"not\" 1.0.0 \"x\" os \"!win32\"\njs \"all\" 1.0.0 \"x\"\n";
        fs::write(folder.join(LOCK), lock).unwrap();
        for (name, kept) in [("some", [false, false, true]), ("not", [false, false, true]), ("all", [false; 3]), ("none", [false; 3])] {
            assert_eq!(SYSTEMS.map(|(system, _)| is_kept_from(&folder, name, system)), kept, "{name}");
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
