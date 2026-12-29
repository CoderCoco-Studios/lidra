//! C libraries that come as source: fetches them, and keeps their lines in the lock.

use crate::languages::imports::packages::{self, Package, LOCK};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where the source of a library is, and what stands for all of it.
pub struct Source {
    pub folder: PathBuf,
    pub print: String,
}

/// What the lock says of a C library.
#[derive(Clone, PartialEq)]
pub struct Locked {
    pub version: String,
    pub print: String,
    pub sealed: bool,
}

fn is_of(line: &str, name: &str) -> bool {
    line.strip_prefix(&format!("c \"{name}\" ")).is_some()
}

/// What the lock has for a library.
pub fn locked(folder: &Path, name: &str) -> Option<Locked> {
    let lock = fs::read_to_string(folder.join(LOCK)).ok()?;
    let line = lock.lines().find(|line| is_of(line, name))?;
    let words: Vec<&str> = line.split_whitespace().collect();
    let [_, _, version, print, rest @ ..] = &words[..] else { return None };
    Some(Locked { version: version.to_string(), print: print.trim_matches('"').to_string(), sealed: rest == ["sealed"] })
}

/// Puts a library in the lock, or takes it out.
// @spec PKG-005, PKG-007
pub fn lock(folder: &Path, name: &str, new: Option<&Locked>) -> Result<(), String> {
    let path = folder.join(LOCK);
    let old = fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = old.lines().filter(|line| !is_of(line, name)).map(str::to_string).collect();
    if let Some(Locked { version, print, sealed }) = new {
        lines.push(format!("c \"{name}\" {version} \"{print}\"{}", if *sealed { " sealed" } else { "" }));
    }
    // The lines of other languages come first, in their installers' order.
    let (mut own, mut all): (Vec<String>, Vec<String>) = lines.into_iter().partition(|line| line.starts_with("c "));
    own.sort();
    all.extend(own);
    let text: String = all.iter().map(|line| format!("{line}\n")).collect();
    if text == old {
        return Ok(());
    }
    fs::write(&path, text).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))
}

/// The source of a library, fetched if this machine does not have it.
// @spec PKG-001, PKG-008, PKG-009, PKG-014, PKG-031, PKG-032
pub fn source(package: &Package, folder: &Path) -> Result<Source, String> {
    let Package { name, version, .. } = package;
    let Some(from) = &package.from else {
        return Err(format!("C has no registry to fetch {name} from, so its line in {} says where it is.\n  try: c \"{name}\" {version} from \"https://...\"\n  or, for the one that this system has: c \"{name}\" from system", packages::FILE));
    };
    let old = locked(folder, name);
    let known = old.as_ref().filter(|old| old.version == *version);
    let source = if from.contains("://") {
        fetched(name, version, from, known.map(|known| known.print.as_str()))?
    } else {
        let path = crate::languages::imports::packages::real_path(folder.join(from)).map_err(|why| format!("Lidra could not find {from}, where a package comes from: {why}"))?;
        Source { print: packages::print_of(&path)?, folder: path }
    };
    if known.is_none_or(|known| known.print != source.print) {
        lock(folder, name, Some(&Locked { version: version.clone(), print: source.print.clone(), sealed: old.is_some_and(|old| old.sealed) }))?;
    }
    Ok(source)
}

fn fetched(name: &str, version: &str, from: &str, known: Option<&str>) -> Result<Source, String> {
    let place = |print: &str| packages::cache().join("c").join(format!("source-{}", &print.trim_start_matches("sha256-")[..24.min(print.len() - 7)]));
    if let Some(print) = known.filter(|print| print.starts_with("sha256-")) {
        if place(print).exists() {
            return Ok(Source { folder: inner(&place(print)), print: print.into() });
        }
    }
    let host = from.split("://").nth(1).unwrap_or_default().split(['/', ':']).next().unwrap_or_default();
    let here = ["localhost", "127.0.0.1"].contains(&host);
    if let Some(rest) = from.strip_prefix("http://").filter(|_| !here) {
        return Err(format!("{name} comes from an http address, where anybody on the way can change it.\n  try: https://{rest}"));
    }
    eprintln!("Fetching {name} {version}");
    let folder = packages::cache().join("c");
    let file = folder.join(format!("half-{}-{}", std::process::id(), from.rsplit('/').next().unwrap_or_default().replace(|letter: char| !letter.is_ascii_alphanumeric() && !"._-".contains(letter), "-")));
    fs::create_dir_all(&folder).map_err(|why| format!("Lidra could not write in {}: {why}", folder.display()))?;
    let made = unpacked(name, version, from, known, &file, here, &place);
    let _ = fs::remove_file(&file);
    made
}

fn unpacked(name: &str, version: &str, from: &str, known: Option<&str>, file: &Path, here: bool, place: &dyn Fn(&str) -> PathBuf) -> Result<Source, String> {
    let ways = if here { "=http,https" } else { "=https" };
    run(Command::new("curl").args(["-fsSL", "--proto", ways, "--proto-redir", ways, "--max-time", "600", "-o"]).arg(file).arg("--").arg(from), "curl").map_err(|why| format!("Lidra could not fetch {name}: {why}"))?;
    let bytes = fs::read(file).map_err(|why| format!("Lidra could not read what it fetched for {name}: {why}"))?;
    let print = format!("sha256-{}", crate::shared::fingerprint::sha256(&bytes));
    if known.is_some_and(|known| known != print) {
        return Err(format!("{name} {version} is not what it was when {LOCK} was written, so it is not used."));
    }
    let home = place(&print);
    crate::languages::c::seal::filled(&home, |half| {
        let ending = |end: &str| from.ends_with(end);
        if ending(".h") || ending(".c") {
            let own = from.rsplit('/').next().unwrap_or_default();
            fs::copy(file, half.join(own)).map_err(|why| format!("Lidra could not write {own}: {why}"))?;
        } else if ending(".zip") && cfg!(target_os = "linux") {
            run(Command::new("unzip").arg("-q").arg(file).arg("-d").arg(half), "unzip").map_err(|why| format!("Lidra could not unpack {name}: {why}"))?;
        } else {
            run(Command::new("tar").arg("-xf").arg(file).arg("-C").arg(half), "tar").map_err(|why| format!("Lidra could not unpack {name}: {why}"))?;
        }
        let whole = crate::languages::imports::packages::real_path(half).map_err(|why| why.to_string())?;
        if let Some(out) = leads_out(&whole, &whole).map_err(|why| format!("Lidra could not read what it fetched for {name}: {why}"))? {
            return Err(format!("{} in {name} leads out of its own folder, so it is not used.", out.file_name().unwrap_or_default().to_string_lossy()));
        }
        Ok(Ok::<(), ()>(()))
    })?
    .expect("what goes wrong here is told above");
    Ok(Source { folder: inner(&home), print })
}

/// A link that leads out of the folder, if there is one.
// @spec PKG-033
fn leads_out(folder: &Path, whole: &Path) -> std::io::Result<Option<PathBuf>> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_symlink() {
            if !crate::languages::imports::packages::real_path(&path).is_ok_and(|real| real.starts_with(whole)) {
                return Ok(Some(path));
            }
        } else if path.is_dir() {
            if let Some(out) = leads_out(&path, whole)? {
                return Ok(Some(out));
            }
        }
    }
    Ok(None)
}

/// Most archives hold one folder with all the rest in it.
fn inner(folder: &Path) -> PathBuf {
    let all: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    match &all[..] {
        [one] if one.is_dir() => one.clone(),
        _ => folder.into(),
    }
}

// @spec PKG-012
fn run(command: &mut Command, tool: &str) -> Result<(), String> {
    match command.output() {
        Ok(done) if done.status.success() => Ok(()),
        Ok(done) => Err(String::from_utf8_lossy(&done.stderr).trim().trim_start_matches("curl: ").to_string()),
        Err(_) => Err(format!("that needs {tool}, and it is not installed.\n  try: install {tool}, or put the source in a folder beside the program")),
    }
}

/// The files of a library's source that hold its code.
// @spec CLIB-027
pub fn code(folder: &Path, flags: &[String]) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = [folder.to_path_buf(), folder.join("src")].iter().flat_map(|folder| fs::read_dir(folder).into_iter().flatten().flatten()).map(|entry| entry.path()).collect();
    all.retain(|path| {
        // One that is only there for a tool of the library's own is no main, so Clang takes those out.
        let is_program = || has_main(&String::from_utf8_lossy(&fs::read(path).unwrap_or_default())) && crate::languages::c::header::expanded(&format!("#include {:?}\n", path.display().to_string()), flags).is_ok_and(|code| has_main(&code));
        path.extension().is_some_and(|end| end == "c") && !is_program()
    });
    all.sort();
    all
}

/// Whether some C is a program of its own.
fn has_main(code: &str) -> bool {
    code.lines().any(|line| {
        let is_word = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
        line.split_once('(').is_some_and(|(before, _)| {
            let before = before.trim_end();
            before.strip_suffix("main").is_some_and(|rest| !rest.ends_with(is_word)) && before.chars().all(|letter| is_word(letter) || letter == ' ') && !before.trim_start().starts_with("return")
        }) && !line.trim_end().ends_with(';')
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_main_is_told_from_a_call_to_one() {
        for own in ["int main(void) {", "main(argc, argv)", "int SQLITE_CDECL main(int argc, char **argv){", "  int main ( int c )"] {
            assert!(super::has_main(own), "{own}");
        }
        for other in ["int domain(void) {", "// calls main(", "  return main(x)", "int main(void);", "x = main(3)"] {
            assert!(!super::has_main(other), "{other}");
        }
    }

    // Some machines' own tar keeps such links out, so an archive cannot show it.
    // @spec PKG-033
    #[cfg(unix)]
    #[test]
    fn a_link_that_leads_out_is_found() {
        let folder = std::env::temp_dir().join(format!("lidra-links-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("inner")).unwrap();
        let whole = crate::languages::imports::packages::real_path(&folder).unwrap();
        std::fs::write(whole.join("a.h"), "").unwrap();
        std::os::unix::fs::symlink("../a.h", whole.join("inner/b.h")).unwrap();
        let before = super::leads_out(&whole, &whole).unwrap();
        std::os::unix::fs::symlink("../..", whole.join("inner/c.h")).unwrap();
        let after = super::leads_out(&whole, &whole).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!((before, after), (None, Some(whole.join("inner/c.h"))));
    }
}
