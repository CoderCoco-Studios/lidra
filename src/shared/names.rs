//! What every part of the tool has to call the same: the files and folders of a library, the
//! systems, a library's functions as messages name them, and a text as C writes it. Also
//! Lidra's folder for what it fetches, and how a part of it is filled.

use crate::shared::fingerprint::fingerprint;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The word before a package that is written in Lidra.
pub const LIDRA: &str = "lidra";

/// A file's name for a library, whose own may hold `/` and `:`.
pub fn file_name(library: &str) -> String {
    library.trim_start_matches("./").trim_start_matches('@').replace(|letter: char| !letter.is_ascii_alphanumeric() && !"._-".contains(letter), "-")
}

/// How a typings file's name ends.
pub const ENDING: &str = ".types.lid";

/// Where a library's typings are, beside the program.
// @spec IMP-012
pub fn typings_file(language: &str, library: &str) -> String {
    format!("typings/{}.{language}{ENDING}", file_name(library))
}

/// The systems that programs run on, each with npm's name for it.
pub const SYSTEMS: [(&str, &str); 3] = [("linux", "linux"), ("mac", "darwin"), ("windows", "win32")];

/// The system that this is.
pub const HERE: &str = if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "mac" } else { "linux" };

/// Lidra's folder for what it fetches, once for the whole machine.
// @spec PKG-014
pub fn cache() -> PathBuf {
    if let Some(own) = std::env::var_os("LIDRA_CACHE") {
        // Clang on Windows takes no path for whole that lacks its drive.
        return std::path::absolute(&own).unwrap_or_else(|_| own.into());
    }
    let home = || std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    if cfg!(target_os = "macos") {
        home().join("Library/Caches/lidra")
    } else if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map_or_else(home, PathBuf::from).join("lidra")
    } else {
        std::env::var_os("XDG_CACHE_HOME").map_or_else(|| home().join(".cache"), PathBuf::from).join("lidra")
    }
}

/// Whether an import names a file of Python, which is beside the program.
pub fn is_python_file(library: &str) -> bool {
    library.ends_with(".py")
}

/// The module that an import is from, where its typings name none: what the import says
/// after a slash, or the one that is called what the package is.
pub fn module_of(library: &str) -> String {
    match library.split_once('/') {
        Some((_, module)) => module.into(),
        None if is_python_file(library) => library.trim_end_matches(".py").into(),
        None => library.replace('-', "_"),
    }
}

/// Which function a message is for, as a number that no other function of it has.
pub fn number(key: &str) -> i64 {
    i64::from_str_radix(&fingerprint(key)[..15], 16).unwrap_or_default() + 1
}

/// The name by which a function is asked for. One that may give nothing, by its shape in
/// the typings, has one of its own.
pub fn go_key(library: &str, name: &str, maybe: bool) -> String {
    format!("{library}\0{name}{}", if maybe { "?" } else { "" })
}

/// Text in C's quotes.
pub fn letters(text: impl AsRef<[u8]>) -> String {
    let mut code = String::from("\"");
    for byte in text.as_ref().iter().copied() {
        match byte {
            b'"' | b'\\' => {
                code.push('\\');
                code.push(byte as char);
            }
            b' '..=b'~' if byte != b'?' && byte != b'$' => code.push(byte as char),
            _ => code += &format!("\\{byte:03o}"),
        }
    }
    code + "\""
}

/// Set for `lidra run`, which makes this file when the program itself starts.
pub const STARTED: &str = "LIDRA_STARTED";

/// Gives a file or a folder its last name. On Windows nobody can while another program
/// has a file of it open, as one that looks for viruses does with each new file.
pub fn moved(from: impl AsRef<Path>, to: impl AsRef<Path>) -> std::io::Result<()> {
    let start = std::time::Instant::now();
    loop {
        match fs::rename(&from, &to) {
            Err(why) if cfg!(windows) && (why.kind() == ErrorKind::PermissionDenied || why.raw_os_error() == Some(32)) && !to.as_ref().is_dir() && start.elapsed().as_secs() < 5 => std::thread::sleep(std::time::Duration::from_millis(20)),
            done => return done,
        }
    }
}

/// Fills a folder of the cache, unless it is there. It is made beside and then
/// renamed, so that nobody uses half of it.
pub fn filled<T>(home: &Path, fill: impl FnOnce(&Path) -> Result<Result<(), T>, String>) -> Result<Result<(), T>, String> {
    if home.exists() {
        return Ok(Ok(()));
    }
    let half = home.with_extension(format!("half-{}", std::process::id()));
    fs::create_dir_all(&half).map_err(|why| format!("Lidra could not write in {}: {why}", half.display()))?;
    let made = fill(&half);
    let why = matches!(made, Ok(Ok(()))).then(|| moved(&half, home).err());
    if !matches!(why, Some(None)) {
        let _ = fs::remove_dir_all(&half);
    }
    // Another that was made at the same time serves as well.
    match why {
        Some(Some(why)) if !home.exists() => Err(format!("Lidra could not write in {}: {why}", home.display())),
        _ => made,
    }
}
