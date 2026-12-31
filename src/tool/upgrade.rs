//! `lidra upgrade`: takes the newest release in place of this one, if all goes well.

use crate::languages::imports::packages::Version;
use crate::shared::fingerprint::sha256;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where the releases are.
const HOME: &str = "https://github.com/CoderCoco-Studios/lidra/releases";
/// Names another address that holds the same files.
const FROM: &str = "LIDRA_FROM";
const NEWEST: &str = "newest.txt";
/// The file of a release for this system, if there is one.
// @spec LINUX-030
const FILE: Option<&str> = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some("lidra-linux-x64.tar.gz")
} else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
    Some("lidra-linux-arm64.tar.gz")
} else if cfg!(all(windows, target_arch = "x86_64")) {
    Some("lidra-windows-x64.zip")
} else {
    None
};
const TOOL: &str = if cfg!(windows) { "lidra.exe" } else { "lidra" };

/// What `lidra version` prints.
// @spec SYS-045
pub fn version() -> String {
    format!("lidra {}", env!("CARGO_PKG_VERSION"))
}

/// Puts the newest release in place of the tool that runs, and says what it did.
// @spec SYS-041, SYS-046
pub fn upgrade() -> Result<String, String> {
    let file = FILE.ok_or("There is no download of Lidra for this system yet. Build it from its source, as its front page says.")?;
    let from = std::env::var(FROM).unwrap_or_else(|_| HOME.into());
    let from = from.trim_end_matches('/');
    let own = std::env::current_exe().map_err(|why| format!("Lidra could not find its own file: {why}"))?;
    // Beside the old one, so that the new one only has to be renamed.
    let beside = own.with_file_name(format!(".lidra-upgrade-{}", std::process::id()));
    fs::create_dir(&beside).map_err(|why| format!("Lidra could not write beside {}: {why}", own.display()))?;
    let done = newer(from, file, &beside, &own);
    let _ = fs::remove_dir_all(&beside);
    done
}

fn newer(from: &str, file: &str, beside: &Path, own: &Path) -> Result<String, String> {
    let list = beside.join(NEWEST);
    fetch(&format!("{from}/latest/download/{NEWEST}"), &list)?;
    let list = fs::read_to_string(&list).map_err(|why| format!("Lidra could not read {NEWEST}: {why}"))?;
    let mut lines = list.lines();
    let version = lines.next().and_then(|line| Version::read(line.strip_prefix("lidra ")?)).ok_or_else(|| format!("{from} holds no release of Lidra that this version can read."))?;
    let this = Version::read(env!("CARGO_PKG_VERSION")).expect("Cargo's version has three numbers");
    if version <= this {
        return Ok(format!("Lidra {this} is the newest version."));
    }
    let known = lines.filter_map(|line| line.split_once("  ")).find(|(_, name)| *name == file).map(|(print, _)| print);
    let known = known.ok_or_else(|| format!("Lidra {version} has no download for this system, so {this} stays."))?;
    eprintln!("Fetching Lidra {version}");
    let packed = beside.join(file);
    fetch(&format!("{from}/download/v{version}/{file}"), &packed)?;
    let bytes = fs::read(&packed).map_err(|why| format!("Lidra could not read what it fetched: {why}"))?;
    if sha256(&bytes) != known {
        return Err(format!("What came is not Lidra {version}: its fingerprint differs. Lidra {this} stays."));
    }
    run(Command::new(tar()).arg("-xf").arg(&packed).arg("-C").arg(beside).arg(TOOL)).map_err(|why| format!("Lidra {version} could not be unpacked, so {this} stays: {why}"))?;
    let new = beside.join(TOOL);
    let says = run(Command::new(&new).arg("version")).map_err(|why| format!("Lidra {version} does not start on this machine, so {this} stays: {why}"))?;
    if says.trim_end() != format!("lidra {version}") {
        return Err(format!("What came says that it is {}, not Lidra {version}, so {this} stays.", says.trim_end()));
    }
    replace(&new, own).map_err(|why| format!("Lidra could not replace {}: {why}", own.display()))?;
    Ok(format!("Upgraded Lidra from {this} to {version}."))
}

/// Windows does not let go of a program that runs, but it lets it be renamed.
fn replace(new: &Path, own: &Path) -> std::io::Result<()> {
    if !cfg!(windows) {
        return fs::rename(new, own);
    }
    let old = own.with_file_name("lidra.old.exe");
    let _ = fs::remove_file(&old);
    fs::rename(own, &old)?;
    fs::rename(new, own).inspect_err(|_| {
        let _ = fs::rename(&old, own);
    })
}

/// Windows has a `tar` that also unpacks `.zip`. Another one may come first in PATH.
fn tar() -> PathBuf {
    match std::env::var_os("SystemRoot") {
        Some(system) if cfg!(windows) => PathBuf::from(system).join("System32").join("tar.exe"),
        _ => "tar".into(),
    }
}

// @spec SYS-047
fn fetch(from: &str, to: &Path) -> Result<(), String> {
    let here = ["http://127.0.0.1:", "http://localhost:"].iter().any(|start| from.starts_with(start));
    let ways = if here { "=http,https" } else { "=https" };
    // A small system may have only this one.
    let done = if !on_path("curl") && on_path("wget") {
        by_wget(from, to, here)
    } else {
        let mut curl = Command::new("curl");
        curl.args(["-fsSL", "--proto", ways, "--proto-redir", ways, "--max-time", "1800", "--retry", "3", "-o"]).arg(to).arg("--").arg(from);
        run(&mut curl).map(|_| ())
    };
    done.map_err(|why| format!("Lidra could not fetch {from}: {why}"))
}

/// Fetches with `wget`, which goes wherever an address or an answer sends it, so what it
/// tells of its way is looked at before anything uses what came.
// @spec SYS-047, LINUX-033
fn by_wget(from: &str, to: &Path, here: bool) -> Result<(), String> {
    let safe = |address: &str| address.starts_with("https://") || (here && ["http://127.0.0.1:", "http://localhost:"].iter().any(|start| address.starts_with(start)));
    if !safe(from) {
        return Err("it is no https address".into());
    }
    // BusyBox's own asks for no certificate. Alpine has it done by another program, which does.
    let version = Command::new("wget").arg("--version").output().map_err(|why| why.to_string())?;
    if !String::from_utf8_lossy(&version.stdout).contains("GNU Wget") && !Path::new("/etc/alpine-release").exists() {
        return Err("the wget of this machine may not check who answers.\n  try: install curl".into());
    }
    let done = Command::new("wget").arg("-S").arg("-O").arg(to).arg(from).output().map_err(|why| why.to_string())?;
    let said = String::from_utf8_lossy(&done.stderr);
    if !done.status.success() {
        return Err(said.lines().map(str::trim).rfind(|line| !line.is_empty()).unwrap_or("wget failed").into());
    }
    let sent_to = said.lines().filter_map(|line| line.trim_start().split_once(':')).filter(|(name, _)| name.eq_ignore_ascii_case("location"));
    // One that names no server stays with the one that answered.
    let names_one = |address: &str| address.starts_with("//") || address.split(['/', '?', '#']).next().is_some_and(|start| start.contains(':'));
    match sent_to.map(|(_, address)| address.trim()).find(|address| names_one(address) && !safe(address)) {
        Some(address) => Err(format!("it sends on to {address}, which is not safe")),
        None if said.contains("validation not implemented") => Err("the wget of this machine does not check who answers.\n  try: install curl".into()),
        None => Ok(()),
    }
}

fn on_path(tool: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|folders| std::env::split_paths(&folders).any(|folder| folder.join(tool).exists()))
}

/// Runs a program, and gives what it printed.
fn run(command: &mut Command) -> Result<String, String> {
    let name = Path::new(command.get_program()).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    match command.output() {
        Ok(done) if done.status.success() => Ok(String::from_utf8_lossy(&done.stdout).into_owned()),
        Ok(done) => {
            let why = String::from_utf8_lossy(&done.stderr);
            let why = why.trim().trim_start_matches("curl: ");
            Err(if why.is_empty() { format!("{name} ended with {}", done.status) } else { why.into() })
        }
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Err(format!("that needs {name}, and it is not installed.\n  try: install {name}")),
        Err(why) => Err(why.to_string()),
    }
}
