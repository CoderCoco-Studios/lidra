//! Python packages: fetches them with uv or pip, and puts them where the Python that
//! runs beside the program finds them.

use crate::languages::imports::packages::{self, quoted, Package, Packages, LOCK};
use crate::shared::fingerprint::fingerprint;
pub use crate::shared::names::{is_python_file as is_file, module_of};
use crate::languages::c::seal;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

/// What the helper is called where the packages are.
pub const HELPER_FILE: &str = "lidra-helper.py";
/// The lowest version that the helper runs in.
pub const LOWEST: &str = "3.10";

const HELPER: &str = include_str!("helper/helper.py");
/// What the folders of the cache are made by. A change of it makes them anew.
const WRITER: &str = include_str!("mod.rs");
const FETCH: &str = include_str!("helper/fetch.py");
const TYPER: &str = include_str!("helper/typer.py");
/// What reads Python's types.
const MYPY: &str = "2.5.0";
/// The names in a folder of the cache: the program's own files, the packages, where the
/// packages are if they are elsewhere, and the Python that they were fetched for.
const OWN: &str = "own";
const INSIDE: &str = "packages";
const ELSEWHERE: &str = "packages.txt";
const MADE_FOR: &str = "python.txt";
/// Names the packages that come from no registry.
const LOCAL: &str = "local.txt";

/// The modules that come with Python.
const STANDARD: &str = "__future__ abc argparse array ast asyncio atexit base64 bdb binascii bisect builtins bz2 cProfile calendar cmath cmd code codecs codeop collections colorsys compileall concurrent configparser contextlib contextvars copy copyreg csv ctypes curses dataclasses datetime dbm decimal difflib dis doctest email encodings ensurepip enum errno faulthandler fcntl filecmp fileinput fnmatch fractions ftplib functools gc getopt getpass gettext glob graphlib grp gzip hashlib heapq hmac html http imaplib importlib inspect io ipaddress itertools json keyword linecache locale logging lzma mailbox marshal math mimetypes mmap modulefinder msvcrt multiprocessing netrc numbers operator optparse os pathlib pdb pickle pickletools pkgutil platform plistlib poplib posix posixpath pprint profile pstats pty pwd py_compile pyclbr pydoc queue quopri random re readline reprlib resource rlcompleter runpy sched secrets select selectors shelve shlex shutil signal site smtplib socket socketserver sqlite3 ssl stat statistics string stringprep struct subprocess symtable sys sysconfig syslog tabnanny tarfile tempfile termios textwrap threading time timeit tkinter token tokenize tomllib trace traceback tracemalloc tty turtle types typing unicodedata unittest urllib uuid venv warnings wave weakref webbrowser winreg winsound wsgiref xml xmlrpc zipapp zipfile zipimport zlib zoneinfo";

/// Whether a library comes with Python.
// @spec PKG-003
pub fn is_standard(library: &str) -> bool {
    let first = library.split(['/', '.']).next();
    !is_file(library) && STANDARD.split(' ').any(|known| Some(known) == first)
}

fn cannot(place: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |why| format!("Lidra could not write in {}: {why}", place.display())
}

/// The first Python on the path, and its version.
// @spec PKG-012
pub fn command() -> Result<(&'static str, String), String> {
    static FOUND: OnceLock<Option<(&str, String)>> = OnceLock::new();
    let found = FOUND.get_or_init(|| {
        ["python3", "python"].into_iter().find_map(|name| {
            let said = Command::new(name).arg("--version").output().ok()?;
            let version = String::from_utf8_lossy(&said.stdout).trim().strip_prefix("Python ")?.to_string();
            packages::is_version(&version).then_some((name, version))
        })
    });
    found.clone().ok_or_else(|| "Lidra needs Python for Python packages, and it is not installed.\n  try: install Python from python.org".into())
}

/// The version as far as packages care: 3.13 for 3.13.18.
fn short(version: &str) -> String {
    version.split('.').take(2).collect::<Vec<_>>().join(".")
}

/// Whether uv fetches the packages, or pip, which is slower.
fn fetcher() -> &'static str {
    static HAS_UV: OnceLock<bool> = OnceLock::new();
    if *HAS_UV.get_or_init(|| Command::new("uv").arg("--version").output().is_ok_and(|said| said.status.success())) { "uv" } else { "pip" }
}

/// Runs a script of Lidra's in a folder, and gives what it prints, or what went wrong.
fn script(folder: &Path, code: &str, words: &[&str]) -> Result<Result<String, String>, String> {
    let (python, _) = command()?;
    let place = folder.join("lidra-fetch.py");
    fs::write(&place, code).map_err(cannot(folder))?;
    let mut run = Command::new(python);
    run.args(["-B", "-Xutf8"]).arg("lidra-fetch.py").args(words).current_dir(folder);
    for own in ["PYTHONPATH", "PYTHONHOME", "PYTHONSTARTUP", "PIP_TARGET", "PIP_USER"] {
        run.env_remove(own);
    }
    let done = run.output().map_err(|why| if why.kind() == ErrorKind::NotFound { format!("Lidra could not find {python}") } else { format!("Lidra could not start Python: {why}") })?;
    let _ = fs::remove_file(place);
    Ok(if done.status.success() { Ok(String::from_utf8_lossy(&done.stdout).into_owned()) } else { Err(String::from_utf8_lossy(&done.stderr).trim_end().to_string()) })
}

// ---- The lock ----

/// A package that was fetched, directly or because another needs it.
#[derive(Debug, Clone, PartialEq)]
struct Locked {
    name: String,
    version: String,
    /// One for each file of it that there is, since each system has its own.
    prints: Vec<String>,
    features: Vec<String>,
    needs: Vec<String>,
    /// The systems it is for, where not all, in Python's own words.
    when: String,
}

impl Locked {
    fn line(&self) -> String {
        let mut line = format!("python \"{}\" {}", self.name, self.version);
        for (word, of) in [("", &self.prints), ("features ", &self.features), ("needs ", &self.needs)] {
            line.extend(of.iter().map(|one| format!(" {word}\"{one}\"")));
        }
        if !self.when.is_empty() {
            line += &format!(" when \"{}\"", self.when);
        }
        line + "\n"
    }

    fn read(line: &str) -> Option<Locked> {
        let words: Vec<&str> = packages::words(line).into_iter().map(|(_, word)| word).collect();
        let ["python", name, version, rest @ ..] = &words[..] else { return None };
        let mut locked = Locked { name: quoted(name)?.into(), version: version.to_string(), prints: vec![], features: vec![], needs: vec![], when: String::new() };
        let mut rest = rest.iter();
        while let Some(word) = rest.next() {
            if let Some(print) = quoted(word) {
                locked.prints.push(print.into());
                continue;
            }
            let of = quoted(rest.next()?)?.to_string();
            match *word {
                "features" => locked.features.push(of),
                "needs" => locked.needs.push(of),
                _ => locked.when = of,
            }
        }
        Some(locked)
    }
}

/// A name as registries compare them: `Foo_Bar` and `foo.bar` are `foo-bar`.
fn plain(name: &str) -> String {
    let parts: Vec<&str> = name.split(['-', '_', '.']).filter(|part| !part.is_empty()).collect();
    parts.join("-").to_lowercase()
}

/// How many of these packages the wanted ones need, directly or not.
// @spec PKG-005
fn needed(locked: &[Locked], wanted: &[&Package]) -> usize {
    let mut names: Vec<String> = wanted.iter().map(|package| plain(&package.name)).collect();
    let mut at = 0;
    while at < names.len() {
        let needs = locked.iter().filter(|known| known.name == names[at]).flat_map(|known| &known.needs);
        let more: Vec<String> = needs.filter(|need| !names.contains(need)).cloned().collect();
        names.extend(more);
        at += 1;
    }
    locked.iter().filter(|known| names.contains(&known.name)).count()
}

/// What stands for a folder, or for a file with a package in it.
fn print_of(place: &Path) -> Result<String, String> {
    if place.is_dir() {
        return packages::print_of(place);
    }
    fs::read(place).map(|bytes| format!("lidra-{}", fingerprint(bytes))).map_err(|why| format!("Lidra could not read {}: {why}", place.display()))
}

// ---- Fetching ----

/// The packages as the script that fetches them reads them.
fn asked(wanted: &[&Package], folder: &Path) -> Result<String, String> {
    let mut lines = String::new();
    for package in wanted {
        let place = match &package.from {
            Some(from) => crate::languages::imports::packages::real_path(folder.join(from)).map_err(|why| format!("Lidra could not find {from}, where a package comes from: {why}"))?.display().to_string(),
            None => String::new(),
        };
        lines += &format!("{}\t{}\t{}\t{place}\t{}\n", package.name, package.version, package.features.join(","), u8::from(package.scripts.is_some()));
    }
    Ok(lines)
}

/// What to say where uv or pip could not do its part.
// @spec PKG-009, PY-014
fn failed(why: &str, wanted: &[&Package]) -> String {
    let said = why.to_lowercase();
    if said.contains("hash mismatch") || said.contains("do not match the hashes") || said.contains("hashes are required") {
        let of = said.split(['`', ' ', '\n']).find_map(|word| word.split_once("==")).map(|(name, version)| format!("{name} {}", version.trim_end_matches([',', ':', '.'])));
        return format!("{} is not what it was when {LOCK} was written, so it is not used.", of.unwrap_or_else(|| "A Python package".into()));
    }
    if ["no wheels", "no usable wheels", "no binary", "building from source is disabled", "building source distributions", "no matching distribution"].iter().any(|word| said.contains(word)) {
        if let Some(package) = wanted.iter().find(|package| said.contains(&plain(&package.name)) || said.contains(&package.name.to_lowercase())) {
            return format!("{}\n{}", no_wheel(package, "has no ready-made build for this system"), why.trim_end());
        }
    }
    format!("{} could not do its part:\n{}", fetcher(), why.trim_end())
}

fn no_wheel(package: &Package, why: &str) -> String {
    let from = package.from.as_ref().map_or(String::new(), |from| format!(" from \"{from}\""));
    format!("{} {why}, so its own code has to run to build it.\n  try: in {}:\n    python \"{}\" {}{from}\n      scripts \"why it may run\"", package.name, packages::FILE, package.name, package.version)
}

fn resolve(work: &Path, wanted: &[&Package], known: &[Locked], folder: &Path) -> Result<Vec<Locked>, String> {
    let (_, version) = command()?;
    let known: String = known.iter().map(|package| format!("{}=={}\n", package.name, package.version)).collect();
    fs::write(work.join("wanted.txt"), asked(wanted, folder)?).and_then(|()| fs::write(work.join("known.txt"), known)).map_err(cannot(work))?;
    let said = script(work, FETCH, &["resolve", fetcher(), &short(&version)])?.map_err(|why| failed(&why, wanted))?;
    let mut locked = Vec::new();
    for line in said.lines() {
        let [name, version, prints, when, needs] = line.split('\t').collect::<Vec<_>>()[..] else { continue };
        let own = wanted.iter().find(|package| plain(&package.name) == name);
        let mut one = Locked { name: name.into(), version: version.into(), prints: prints.split_whitespace().map(str::to_string).collect(), features: own.map(|own| own.features.clone()).unwrap_or_default(), needs: needs.split_whitespace().map(str::to_string).collect(), when: when.replace('"', "'") };
        if let Some((own, from)) = own.and_then(|own| Some((own, own.from.as_ref()?))) {
            let found = version_in(&folder.join(from))?;
            if found != own.version {
                return Err(format!("{} in {from} is version {found}, not {}", own.name, own.version));
            }
            one.version = found;
            one.prints = vec![print_of(&folder.join(from))?];
        }
        locked.push(one);
    }
    Ok(locked)
}

/// Sees to it that the Python packages are on this machine, and gives a folder for the
/// Python that runs them: its helper, the packages or where they are, and these files,
/// which are the program's own.
// @spec PKG-007, PKG-008, PKG-010, PKG-014, PKG-035, PY-011, PY-014
pub fn fetch(packages: &Packages, folder: &Path, files: &[&str]) -> Result<PathBuf, String> {
    let wanted: Vec<&Package> = packages.packages.iter().filter(|package| package.language == "python").collect();
    // Making a package from its source runs what the source says.
    let source = |package: &&&Package| package.scripts.is_none() && package.from.as_ref().is_some_and(|from| folder.join(from).is_dir());
    if let Some(package) = wanted.iter().find(source) {
        return Err(no_wheel(package, "comes as source"));
    }
    let lock_file = folder.join(LOCK);
    let whole = fs::read_to_string(&lock_file).unwrap_or_default();
    // The lines of other languages stay where they are.
    let old: String = whole.split_inclusive('\n').filter(|line| line.starts_with("python ")).collect();
    let known: Vec<Locked> = old.lines().filter_map(Locked::read).collect();
    let mut fits = known.len() == old.lines().count() && needed(&known, &wanted) == known.len();
    for package in &wanted {
        let print = package.from.as_ref().map(|from| print_of(&folder.join(from))).transpose()?;
        fits &= known.iter().any(|known| known.name == plain(&package.name) && known.version == package.version && known.features == package.features && print.as_ref().is_none_or(|print| known.prints == [print.clone()]));
    }
    let base = packages::cache().join("python");
    let work = base.join(format!("work-{}-{}", std::process::id(), &fingerprint(folder.to_string_lossy().as_bytes())[..8]));
    let locked = if fits {
        known
    } else if wanted.is_empty() {
        vec![]
    } else {
        fs::create_dir_all(&work).map_err(cannot(&work))?;
        let found = resolve(&work, &wanted, &known, folder);
        let _ = fs::remove_dir_all(&work);
        found?
    };
    let (_, version) = command()?;
    let lock: String = locked.iter().map(Locked::line).collect();
    let scripts: String = wanted.iter().filter(|package| package.scripts.is_some()).map(|package| package.name.as_str()).collect::<Vec<_>>().join(" ");
    let print = fingerprint(format!("{lock}{scripts}{HELPER}{FETCH}{WRITER}{}{}{}", short(&version), std::env::consts::OS, std::env::consts::ARCH));
    let home = base.join(&print[..16]);
    seal::filled(&home, |half| {
        if !wanted.is_empty() {
            eprintln!("Fetching {}", wanted.iter().map(|package| format!("{} {}", package.name, package.version)).collect::<Vec<_>>().join(", "));
            let line = |package: &Locked| {
                let when = if package.when.is_empty() { String::new() } else { format!(" ; {}", package.when) };
                format!("{}=={}{when}{}\n", package.name, package.version, package.prints.iter().map(|print| format!(" --hash={print}")).collect::<String>())
            };
            let from_registry = |package: &&Locked| !wanted.iter().any(|own| own.from.is_some() && plain(&own.name) == package.name);
            fs::write(half.join("requirements.txt"), locked.iter().filter(from_registry).map(line).collect::<String>()).map_err(cannot(half))?;
            fs::write(half.join("wanted.txt"), asked(&wanted, folder)?).map_err(cannot(half))?;
            if let Err(why) = script(half, FETCH, &["install", fetcher(), INSIDE])? {
                return Ok(Err(failed(&why, &wanted)));
            }
            for left in ["requirements.txt", "wanted.txt"] {
                let _ = fs::remove_file(half.join(left));
            }
        }
        fs::write(half.join(HELPER_FILE), HELPER).and_then(|()| fs::write(half.join(MADE_FOR), short(&version))).and_then(|()| fs::write(half.join(LOCAL), wanted.iter().filter(|package| package.from.is_some()).map(|package| plain(&package.name) + "\n").collect::<String>())).map_err(cannot(half))?;
        Ok(Ok(()))
    })??;
    if lock != old {
        let others: String = whole.split_inclusive('\n').filter(|line| !line.starts_with("python ")).collect();
        fs::write(&lock_file, others + &lock).map_err(|why| format!("Lidra could not write {}: {why}", lock_file.display()))?;
    }
    let home = crate::languages::imports::packages::real_path(&home).map_err(|why| why.to_string())?;
    with_files(&base, home, folder, files)
}

/// A folder for the Python of a program that has files of its own, which are kept apart
/// from its packages.
// @spec IMP-046
fn with_files(base: &Path, home: PathBuf, folder: &Path, files: &[&str]) -> Result<PathBuf, String> {
    let mut own: Vec<(String, Vec<u8>)> = Vec::new();
    let mut names: Vec<String> = files.iter().filter(|name| is_file(name)).map(|name| name.to_string()).collect();
    while let Some(name) = names.pop() {
        if own.iter().any(|(known, _)| *known == name) {
            continue;
        }
        let Ok(text) = fs::read(folder.join(&name)) else { continue };
        // A file may import another that is beside it.
        for line in String::from_utf8_lossy(&text).lines().map(str::trim_start).filter(|line| line.starts_with("import ") || line.starts_with("from ")) {
            names.extend(line.split(|letter: char| !letter.is_alphanumeric() && letter != '_').skip(1).filter(|word| !word.is_empty()).map(|word| format!("{word}.py")).filter(|name| folder.join(name).is_file()));
        }
        own.push((name, text));
    }
    if own.is_empty() {
        return Ok(home);
    }
    own.sort();
    let mut all = home.to_string_lossy().into_owned().into_bytes();
    own.iter().for_each(|(name, text)| all.extend([name.as_bytes(), b"\0", text, b"\0"].concat()));
    let place = base.join(format!("own-{}", &fingerprint(all)[..16]));
    seal::filled(&place, |half| {
        fs::create_dir(half.join(OWN)).map_err(cannot(half))?;
        for (name, text) in &own {
            fs::write(half.join(OWN).join(name), text).map_err(cannot(half))?;
        }
        for name in [HELPER_FILE, MADE_FOR, LOCAL] {
            fs::copy(home.join(name), half.join(name)).map_err(cannot(half))?;
        }
        fs::write(half.join(ELSEWHERE), home.join(INSIDE).to_string_lossy().as_bytes()).map_err(cannot(half))?;
        Ok(Ok::<(), String>(()))
    })??;
    crate::languages::imports::packages::real_path(&place).map_err(|why| why.to_string())
}

/// Puts the packages into a copy of a folder that only says where they are.
pub fn copy_packages(from: &Path, to: &Path, copy: fn(&Path, &Path) -> std::io::Result<()>) -> std::io::Result<()> {
    let Ok(place) = fs::read_to_string(from.join(ELSEWHERE)) else { return Ok(()) };
    fs::remove_file(to.join(ELSEWHERE))?;
    if Path::new(&place).is_dir() { copy(Path::new(&place), &to.join(INSIDE)) } else { Ok(()) }
}

/// The folders that Python finds modules in, for a folder that `fetch` gave.
pub fn folders(home: &Path) -> Vec<PathBuf> {
    let inside = fs::read_to_string(home.join(ELSEWHERE)).map_or_else(|_| home.join(INSIDE), PathBuf::from);
    [home.join(OWN), inside].into_iter().filter(|folder| folder.is_dir()).collect()
}

/// Where the code of a package is.
pub fn home_of(home: &Path, library: &str) -> Result<PathBuf, String> {
    let first = module_of(library).split('.').next().unwrap_or_default().to_string();
    let all = folders(home);
    let found = all.iter().flat_map(|folder| [folder.join(&first), folder.join(format!("{first}.py"))]).find(|place| place.exists());
    Ok(found.or_else(|| all.first().cloned()).unwrap_or_else(|| home.into()))
}

/// Runs one of the scripts that ask about a package, in a folder of its own.
fn ask(wanted: &str, words: &[&str]) -> Result<Result<String, String>, String> {
    let work = packages::cache().join("python").join(format!("ask-{}", std::process::id()));
    fs::create_dir_all(&work).and_then(|()| fs::write(work.join("wanted.txt"), wanted)).map_err(cannot(&work))?;
    let said = script(&work, FETCH, words);
    let _ = fs::remove_dir_all(&work);
    said
}

/// The newest version of a package, or this one if there is one.
// @spec PKG-004, PKG-006
pub fn version_of(name: &str, wanted: Option<&str>) -> Result<String, String> {
    let (_, version) = command()?;
    let of_source = |version_wanted: &str, source: u8| ask(&format!("{name}\t{version_wanted}\t\t\t{source}\n"), &["newest", fetcher(), &short(&version)]);
    let of = |version_wanted: &str| of_source(version_wanted, 0);
    let newest = of("")?.map(|said| said.trim().to_string());
    match (wanted, newest) {
        (None, Ok(newest)) => Ok(newest),
        (Some(wanted), Ok(newest)) if wanted == newest || of(wanted)?.is_ok() => Ok(wanted.into()),
        (Some(wanted), Ok(newest)) => Err(format!("{name} has no version {wanted} that fits Python {}. The newest is {newest}.", short(&version))),
        (_, Err(why)) if why.contains("not found in the package registry") || why.contains("from versions: none") => Err(format!("PyPI has no package called {name}.")),
        (_, Err(why)) => Err(failed(&why, &[&Package { span: Default::default(), language: "python".into(), name: name.into(), version: wanted.map(str::to_string).or(of_source("", 1)?.ok()).unwrap_or_default().trim().into(), from: None, system: false, features: vec![], scripts: None }])),
    }
}

/// The version of a package in a folder, or in a file of its own.
pub fn version_in(place: &Path) -> Result<String, String> {
    let whole = crate::languages::imports::packages::real_path(place).map_err(|why| format!("Lidra could not read {}: {why}", place.display()))?;
    ask("", &["version", &whole.to_string_lossy()])?.map(|said| said.trim().to_string()).map_err(|_| format!("{} does not say which version it is", place.display()))
}

// ---- Types ----

/// The folder with what reads Python's types in it, fetched once for the machine.
// @spec PY-001
pub fn tools() -> Result<PathBuf, String> {
    let (_, version) = command()?;
    let home = packages::cache().join("types").join(format!("mypy-{MYPY}-{}", short(&version)));
    if !home.exists() {
        eprintln!("Fetching mypy, to read types");
    }
    seal::filled(&home, |half| {
        fs::write(half.join("wanted.txt"), format!("mypy\t{MYPY}\t\t\t0\n")).map_err(cannot(half))?;
        Ok(script(half, FETCH, &["tool", fetcher(), "."])?.map(drop).map_err(|why| format!("{} could not do its part:\n{why}", fetcher())))
    })??;
    Ok(home)
}

/// Asks what a library offers, in the lines that `typer.py` describes.
pub fn types(tools: &Path, home: &Path, library: &str, words: &[String]) -> Result<String, String> {
    // Reading a big package takes seconds, and an answer about more has this one inside.
    static KNOWN: Mutex<Vec<Asked>> = Mutex::new(Vec::new());
    let of = |at: usize| words[at].split(',').filter(|word| !word.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let (names, called) = (of(0), of(1));
    let mut known = KNOWN.lock().unwrap_or_else(|broken| broken.into_inner());
    let has = |all: &[String], some: &[String]| if some.is_empty() { all.is_empty() } else { some.iter().all(|one| all.contains(one)) };
    let same = |asked: &&Asked| asked.home == home && asked.library == library && asked.guess == words[4] && has(&asked.names, &names) && (asked.called.is_empty() || called.is_empty() && !names.is_empty() || has(&asked.called, &called));
    if let Some(asked) = known.iter().find(same) {
        return Ok(asked.said.clone());
    }
    let said = asked_of(tools, home, library, words)?;
    // The types that these name are described too.
    let held = said.lines().filter_map(|line| line.strip_prefix("held\t").or(line.strip_prefix("record\t")).or(line.strip_prefix("cases\t"))).filter_map(|rest| rest.split('\t').next());
    let names = if names.is_empty() { names } else { names.iter().map(String::as_str).chain(held).map(str::to_string).collect() };
    known.push(Asked { home: home.into(), library: library.into(), names, called, guess: words[4].clone(), said: said.clone() });
    Ok(said)
}

/// What was asked about a package, and what came back.
struct Asked {
    home: PathBuf,
    library: String,
    names: Vec<String>,
    called: Vec<String>,
    guess: String,
    said: String,
}

fn asked_of(tools: &Path, home: &Path, library: &str, words: &[String]) -> Result<String, String> {
    let work = tools.join(format!("ask-{}.py", std::process::id()));
    fs::write(&work, TYPER).map_err(cannot(tools))?;
    let (python, _) = command()?;
    let done = Command::new(python).args(["-I", "-S", "-B", "-Xutf8"]).arg(&work).arg(tools).arg(community(home, library)?).arg(library.split('/').next().unwrap_or_default()).arg(module_of(library)).arg(u8::from(library.contains('/')).to_string()).args(words).args(folders(home)).output();
    let _ = fs::remove_file(work);
    let done = done.map_err(|why| format!("Lidra could not start Python: {why}"))?;
    if done.status.success() { Ok(String::from_utf8_lossy(&done.stdout).into_owned()) } else { Err(format!("Lidra could not read the types of {library}:\n{}", String::from_utf8_lossy(&done.stderr).trim_end())) }
}

/// The folder with the types that typeshed has for a package without its own, or an
/// empty path.
// @spec PY-001, TYPING-002
fn community(home: &Path, library: &str) -> Result<PathBuf, String> {
    let name = plain(library.split('/').next().unwrap_or_default());
    let inside = folders(home);
    // Nobody else has heard of a package that comes from no registry.
    let is_local = fs::read_to_string(home.join(LOCAL)).unwrap_or_default().lines().any(|known| known == name);
    if is_local || is_file(library) || is_standard(library) || typed(&inside, &name) {
        return Ok(PathBuf::new());
    }
    let (_, version) = command()?;
    let folder = packages::cache().join("types").join(format!("types-{name}-{}", short(&version)));
    seal::filled(&folder, |half| {
        eprintln!("Fetching types-{name}, if there is one");
        fs::write(half.join("wanted.txt"), format!("types-{name}\t\t\t\t0\n")).map_err(cannot(half))?;
        match script(half, FETCH, &["tool", fetcher(), "."])? {
            Err(why) if why.contains("not found") || why.contains("No matching distribution") || why.contains("no versions") => Ok(Ok(())),
            Err(why) => Ok(Err(failed(&why, &[]))),
            Ok(_) => Ok(Ok(())),
        }
    })??;
    Ok(folder)
}

/// Whether a package says that its code has its types: it brings a file `py.typed`.
fn typed(folders: &[PathBuf], name: &str) -> bool {
    let of_it = |folder: &PathBuf| {
        let about = fs::read_dir(folder).into_iter().flatten().flatten().find(|entry| {
            let file = entry.file_name().to_string_lossy().into_owned();
            file.strip_suffix(".dist-info").and_then(|file| file.rsplit_once('-')).is_some_and(|(known, _)| plain(known) == name)
        });
        about.is_some_and(|about| fs::read_to_string(about.path().join("RECORD")).unwrap_or_default().lines().any(|line| line.contains("py.typed,") || line.contains(".pyi,")))
    };
    folders.iter().any(of_it)
}
