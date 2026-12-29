//! Java libraries: fetches them with Maven, and puts them where the JVM that runs beside
//! the program finds them.

pub mod classes;
mod kotlin;
pub mod types;

use crate::languages::imports::packages::{self, quoted, Package, Packages, LOCK};
use crate::shared::fingerprint::{fingerprint, sha256};
use crate::languages::c::seal;
use classes::Zip;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

/// What the helper is called where the packages are.
pub const HELPER_FILE: &str = "lidra-helper.jar";
/// The lowest version that the helper runs in.
pub const LOWEST: &str = "17";

const HELPER: &str = include_str!("helper/Helper.java");
/// What the folders of the cache are made by. A change of it makes them anew.
const WRITER: &str = include_str!("mod.rs");
/// The names in a folder of the cache: the program's own classes, the packages, and where
/// the packages are if they are elsewhere.
const OWN: &str = "own";
const INSIDE: &str = "packages";
const ELSEWHERE: &str = "packages.txt";
/// Which package each jar is, and its version if the registry has it.
const NAMES: &str = "names.txt";

/// Whether an import names a file of Java, which is beside the program.
pub fn is_file(library: &str) -> bool {
    library.ends_with(".java")
}

/// Whether a library is a package of Java's own classes, such as `java.util`.
// @spec JAVA-007
pub fn is_standard(library: &str) -> bool {
    !is_file(library) && !library.contains(':') && ["java", "javax", "jdk"].contains(&library.split('.').next().unwrap_or_default()) && library.contains('.')
}

fn cannot(place: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |why| format!("Lidra could not write in {}: {why}", place.display())
}

// ---- Java and its tools ----

/// The Java on this machine.
#[derive(Clone)]
pub struct Jdk {
    pub home: PathBuf,
    pub version: String,
}

impl Jdk {
    fn feature(&self) -> u32 {
        self.version.split('.').next().and_then(|part| part.parse().ok()).unwrap_or_default()
    }
}

/// The first Java on the path. It says in a file which version it is, so it need not start.
// @spec JAVA-001, PKG-012
pub fn found() -> Result<Jdk, String> {
    static FOUND: OnceLock<Option<Jdk>> = OnceLock::new();
    let look = || {
        let name = if cfg!(windows) { "java.exe" } else { "java" };
        let paths = std::env::var_os("PATH")?;
        let mut all = std::env::split_paths(&paths).map(|folder| folder.join(name)).filter(|file| file.is_file());
        all.find_map(|file| {
            let home = crate::languages::imports::packages::real_path(&file).ok()?.parent()?.parent()?.to_path_buf();
            if home.join("release").is_file() {
                return of_home(home);
            }
            // Some systems have a small program there that finds the real one.
            let said = Command::new(&file).args(["-XshowSettings:properties", "-version"]).output().ok()?;
            let said = String::from_utf8_lossy(&said.stderr).into_owned();
            of_home(said.lines().find_map(|line| line.trim().strip_prefix("java.home = "))?.into())
        })
    };
    FOUND.get_or_init(look).clone().ok_or_else(|| "Lidra needs Java for Java libraries, and it is not installed.\n  try: install a JDK from adoptium.net".into())
}

fn of_home(home: PathBuf) -> Option<Jdk> {
    let about = fs::read_to_string(home.join("release")).ok()?;
    let version = about.lines().find_map(|line| line.strip_prefix("JAVA_VERSION="))?.trim_matches('"').to_string();
    Some(Jdk { home, version })
}

/// Runs a tool of the JDK, such as `javac`.
// @spec JAVA-016
pub fn jdk_tool(name: &str, words: &[&str], folder: &Path) -> Result<Output, String> {
    let jdk = found()?;
    let missing = || format!("Lidra needs a whole JDK for this, and {} has no {name}.\n  try: install a JDK from adoptium.net", jdk.home.display());
    let file = jdk.home.join("bin").join(if cfg!(windows) { format!("{name}.exe") } else { name.into() });
    if !file.is_file() {
        return Err(missing());
    }
    Command::new(file).args(words).current_dir(folder).output().map_err(|_| missing())
}

/// Runs Maven in a folder. Gives what it prints, or what went wrong.
// @spec JAVA-016
fn maven(folder: &Path, words: &[&str]) -> Result<Result<String, String>, String> {
    found()?;
    let done = Command::new(if cfg!(windows) { "mvn.cmd" } else { "mvn" }).args(["-B", "-q", "-ntp"]).args(words).current_dir(folder).output();
    let done = done.map_err(|why| match why.kind() {
        ErrorKind::NotFound => "Lidra needs Maven to fetch Java libraries, and it is not installed.\n  try: install Maven from maven.apache.org".to_string(),
        _ => format!("Lidra could not start Maven: {why}"),
    })?;
    let said = String::from_utf8_lossy(&done.stdout).into_owned();
    if done.status.success() {
        return Ok(Ok(said));
    }
    let wrong: Vec<&str> = said.lines().filter_map(|line| line.strip_prefix("[ERROR] ")).filter(|line| !line.trim().is_empty() && !line.contains("-e switch") && !line.contains("-X switch") && !line.contains("[Help 1]") && !line.starts_with("For more information about") || line.contains("Could not")).collect();
    Ok(Err(if wrong.is_empty() { said + &String::from_utf8_lossy(&done.stderr) } else { wrong.join("\n") }))
}

// ---- The lock ----

/// A package that was fetched, directly or because another needs it.
#[derive(Debug, Clone, PartialEq)]
struct Locked {
    /// Its group and its own name, as in `org.jsoup:jsoup`, and what sets this file of it
    /// apart if it has several.
    name: String,
    version: String,
    print: String,
    needs: Vec<String>,
}

impl Locked {
    fn line(&self) -> String {
        format!("java \"{}\" {} \"{}\"{}\n", self.name, self.version, self.print, self.needs.iter().map(|need| format!(" needs \"{need}\"")).collect::<String>())
    }

    fn read(line: &str) -> Option<Locked> {
        let words: Vec<&str> = packages::words(line).into_iter().map(|(_, word)| word).collect();
        let ["java", name, version, print, rest @ ..] = &words[..] else { return None };
        let needs = rest.chunks(2).map(|pair| if let ["needs", name] = pair { quoted(name).map(str::to_string) } else { None }).collect::<Option<Vec<_>>>()?;
        Some(Locked { name: quoted(name)?.into(), version: version.to_string(), print: quoted(print)?.into(), needs })
    }

    /// Its file, as Maven names it here.
    fn file(&self) -> String {
        let parts: Vec<&str> = self.name.split(':').collect();
        let more = parts.get(2).map_or(String::new(), |more| format!("-{more}"));
        format!("{}.{}-{}{more}.jar", parts[0], parts.get(1).unwrap_or(&""), self.version)
    }
}

/// How many of these packages the wanted ones need, directly or not.
// @spec PKG-005
fn needed(locked: &[Locked], wanted: &[&Package]) -> usize {
    let mut names: Vec<&str> = wanted.iter().map(|package| package.name.as_str()).collect();
    let mut at = 0;
    while at < names.len() {
        let name = names[at];
        for need in locked.iter().filter(|known| known.name == name).flat_map(|known| &known.needs) {
            if !names.contains(&need.as_str()) {
                names.push(need);
            }
        }
        at += 1;
    }
    locked.iter().filter(|known| names.contains(&known.name.as_str())).count()
}

fn print_of(file: &Path) -> Result<String, String> {
    fs::read(file).map(|bytes| format!("sha256:{}", sha256(&bytes))).map_err(|why| format!("Lidra could not read {}: {why}", file.display()))
}

// ---- Fetching ----

/// A file for Maven that wants these packages. With `alone`, only these, and nothing that
/// they need.
fn pom<'p>(all: impl Iterator<Item = (&'p str, &'p str)>, alone: bool) -> String {
    let mut text = String::from("<project xmlns=\"http://maven.apache.org/POM/4.0.0\"><modelVersion>4.0.0</modelVersion><groupId>lidra</groupId><artifactId>lidra</artifactId><version>1</version><dependencies>\n");
    for (name, version) in all {
        let parts: Vec<&str> = name.split(':').collect();
        text += &format!("<dependency><groupId>{}</groupId><artifactId>{}</artifactId><version>{version}</version>", parts[0], parts.get(1).unwrap_or(&""));
        if let Some(more) = parts.get(2) {
            text += &format!("<classifier>{more}</classifier>");
        }
        if alone {
            text += "<exclusions><exclusion><groupId>*</groupId><artifactId>*</artifactId></exclusion></exclusions>";
        }
        text += "</dependency>\n";
    }
    text + "</dependencies></project>\n"
}

/// What Maven worked out, from the tree that it draws: each package under the one that
/// needs it, three letters further in.
fn drawn(tree: &str) -> Vec<Locked> {
    let mut all: Vec<Locked> = Vec::new();
    let mut above: Vec<usize> = Vec::new();
    for line in tree.lines().skip(1) {
        let Some(start) = line.find(|letter: char| letter.is_alphanumeric()) else { continue };
        let words: Vec<&str> = line[start..].split(' ').next().unwrap_or_default().split(':').collect();
        let (name, version) = match words[..] {
            [group, own, _, version, _] => (format!("{group}:{own}"), version),
            [group, own, _, more, version, _] => (format!("{group}:{own}:{more}"), version),
            _ => continue,
        };
        above.truncate(start / 3 - 1);
        if let Some(by) = above.last() {
            all[*by].needs.push(name.clone());
        }
        above.push(all.len());
        all.push(Locked { name, version: version.into(), print: String::new(), needs: vec![] });
    }
    all
}

/// What to say where Maven could not do its part.
fn failed(why: &str, wanted: &[(&str, &str)]) -> String {
    let lacks = wanted.iter().find(|(name, version)| why.contains(name) && why.contains(version) && (why.contains("was not found") || why.contains("Could not find")));
    match lacks {
        Some((name, version)) => format!("Maven's registry has no {name} {version}."),
        None => format!("Maven could not do its part:\n{}", why.trim_end()),
    }
}

fn names_of(all: &[Locked]) -> Vec<String> {
    all.iter().map(|one| one.name.clone()).collect()
}

/// Fetches packages into a folder, and gives all that came.
fn install(half: &Path, wanted: &[&Package], known: Option<&[Locked]>, folder: &Path) -> Result<Vec<Locked>, String> {
    let inside = half.join(INSIDE);
    fs::create_dir_all(&inside).map_err(cannot(half))?;
    let of_registry: Vec<(&str, &str)> = wanted.iter().filter(|package| package.from.is_none()).map(|package| (package.name.as_str(), package.version.as_str())).collect();
    let is_local = |name: &str| wanted.iter().any(|package| package.from.is_some() && package.name == name);
    let mut all = Vec::new();
    if !of_registry.is_empty() {
        let text = match known {
            Some(known) => pom(known.iter().filter(|one| !is_local(&one.name)).map(|one| (one.name.as_str(), one.version.as_str())), true),
            None => pom(of_registry.iter().copied(), false),
        };
        fs::write(half.join("pom.xml"), text).map_err(cannot(half))?;
        let words = ["dependency:tree", "-DoutputFile=tree.txt", "-Dscope=runtime", "dependency:copy-dependencies", "-DoutputDirectory=packages", "-DincludeScope=runtime", "-Dmdep.prependGroupId=true"];
        maven(half, &words)?.map_err(|why| failed(&why, &of_registry))?;
        all = drawn(&fs::read_to_string(half.join("tree.txt")).map_err(cannot(half))?);
        // What is no library of classes, such as a list of versions, brings no file.
        all.retain(|one| inside.join(one.file()).is_file());
        for name in ["pom.xml", "tree.txt"] {
            let _ = fs::remove_file(half.join(name));
        }
    }
    for package in wanted {
        let Some(from) = &package.from else { continue };
        let found = version_in(&folder.join(from))?;
        if found != package.version {
            return Err(format!("{} in {from} is version {found}, not {}", package.name, package.version));
        }
        let one = Locked { name: package.name.clone(), version: package.version.clone(), print: String::new(), needs: vec![] };
        fs::copy(folder.join(from), inside.join(one.file())).map_err(cannot(half))?;
        all.push(one);
    }
    // @spec JAVA-020
    for one in all.iter().filter(|one| wanted.iter().any(|package| package.name == one.name) && !names_of(&all).contains(&format!("{}-jvm", one.name))) {
        let zip = Zip::open(&inside.join(one.file()))?;
        if zip.names().any(|name| name == "META-INF/kotlin-project-structure-metadata.json") && !zip.names().any(|name| name.ends_with(".class")) {
            return Err(format!("{} has no classes for Java. Kotlin keeps these in a package of their own.\n  try: lidra add java {}-jvm", one.name, one.name));
        }
    }
    let names = names_of(&all);
    for one in &mut all {
        one.print = print_of(&inside.join(one.file()))?;
        one.needs.retain(|need| names.contains(need));
        one.needs.sort();
        // @spec PKG-009
        if let Some(old) = known.and_then(|known| known.iter().find(|old| old.name == one.name)) {
            if old.print != one.print {
                return Err(format!("{} {} is not what it was when {LOCK} was written, so it is not used.", one.name, one.version));
            }
        }
    }
    all.sort_by(|one, other| one.name.cmp(&other.name));
    let line = |one: &Locked| format!("{}\t{}\t{}\n", one.file(), one.name, if is_local(&one.name) { "" } else { &one.version });
    fs::write(half.join(NAMES), all.iter().map(line).collect::<String>()).map_err(cannot(half))?;
    Ok(all)
}

/// The helper, compiled once for the machine.
fn helper() -> Result<PathBuf, String> {
    let home = packages::cache().join("java").join(format!("helper-{}", &fingerprint(HELPER)[..16]));
    seal::filled(&home, |half| {
        fs::write(half.join("Helper.java"), HELPER).map_err(cannot(half))?;
        for (name, words) in [("javac", &["--release", LOWEST, "-encoding", "UTF-8", "-d", "classes", "Helper.java"][..]), ("jar", &["--create", "--file", HELPER_FILE, "--main-class", "lidra.Helper", "-C", "classes", "."])] {
            let done = jdk_tool(name, words, half)?;
            if !done.status.success() {
                return Ok(Err(format!("Lidra's own Java part does not compile here:\n{}", String::from_utf8_lossy(&done.stderr))));
            }
        }
        Ok(Ok(()))
    })??;
    Ok(home.join(HELPER_FILE))
}

/// Sees to it that the Java packages are on this machine, and gives a folder for the JVM
/// that runs them: its helper, the packages or where they are, and the classes of these
/// files, which are the program's own.
// @spec PKG-007, PKG-008, PKG-010, PKG-035, JAVA-015
pub fn fetch(packages: &Packages, folder: &Path, files: &[&str]) -> Result<PathBuf, String> {
    let wanted: Vec<&Package> = packages.packages.iter().filter(|package| package.language == "java").collect();
    let lock_file = folder.join(LOCK);
    let whole = fs::read_to_string(&lock_file).unwrap_or_default();
    // The lines of other languages stay where they are.
    let old: String = whole.split_inclusive('\n').filter(|line| line.starts_with("java ")).collect();
    let known: Vec<Locked> = old.lines().filter_map(Locked::read).collect();
    let mut fits = known.len() == old.lines().count() && needed(&known, &wanted) == known.len();
    for package in &wanted {
        let print = package.from.as_ref().map(|from| print_of(&folder.join(from))).transpose()?;
        fits &= known.iter().any(|known| known.name == package.name && known.version == package.version && print.as_ref().is_none_or(|print| known.print == *print));
    }
    let base = packages::cache().join("java");
    fs::create_dir_all(&base).map_err(cannot(&base))?;
    let home_of = |lock: &str| base.join(&fingerprint(format!("{lock}{HELPER}{WRITER}"))[..16]);
    let named = || wanted.iter().map(|package| format!("{} {}", package.name, package.version)).collect::<Vec<_>>().join(", ");
    let fill = |half: &Path, known: Option<&[Locked]>| -> Result<Vec<Locked>, String> {
        fs::copy(helper()?, half.join(HELPER_FILE)).map_err(cannot(half))?;
        if wanted.is_empty() {
            return Ok(vec![]);
        }
        eprintln!("Fetching {}", named());
        install(half, &wanted, known, folder)
    };
    let (home, lock) = if fits {
        let home = home_of(&old);
        seal::filled(&home, |half| Ok(fill(half, Some(&known)).map(drop)))??;
        (home, old.clone())
    } else {
        let half = base.join(format!("work-{}-{}", std::process::id(), &fingerprint(folder.to_string_lossy().as_bytes())[..8]));
        fs::create_dir_all(&half).map_err(cannot(&half))?;
        let made = fill(&half, None).map(|all| all.iter().map(Locked::line).collect::<String>());
        let done = made.map(|lock| (home_of(&lock), lock));
        // Another Lidra may have been quicker.
        if !done.as_ref().is_ok_and(|(home, _)| !home.exists() && crate::shared::names::moved(&half, home).is_ok()) {
            let _ = fs::remove_dir_all(&half);
        }
        done?
    };
    if lock != old {
        let others: String = whole.split_inclusive('\n').filter(|line| !line.starts_with("java ")).collect();
        fs::write(&lock_file, others + &lock).map_err(|why| format!("Lidra could not write {}: {why}", lock_file.display()))?;
    }
    let home = crate::languages::imports::packages::real_path(&home).map_err(|why| why.to_string())?;
    let release = packages.needs.iter().find(|need| need.runtime == "java").and_then(|need| need.version.split('.').next()?.parse::<u32>().ok());
    with_files(&base, home, folder, files, release)
}

/// A folder for the JVM of a program that has files of its own, which are compiled and
/// kept apart from its packages.
// @spec IMP-046, JAVA-016
fn with_files(base: &Path, home: PathBuf, folder: &Path, files: &[&str], release: Option<u32>) -> Result<PathBuf, String> {
    let own: Vec<&str> = files.iter().copied().filter(|name| is_file(name)).collect();
    if own.is_empty() {
        return Ok(home);
    }
    // A file may use others that are beside it.
    let mut near: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|end| end == "java")).collect();
    near.sort();
    let mut all = format!("{}\0{}\0{release:?}\0", home.display(), own.join(" ")).into_bytes();
    for file in &near {
        all.extend([file.file_name().unwrap_or_default().as_encoded_bytes(), b"\0", &fs::read(file).unwrap_or_default(), b"\0"].concat());
    }
    let place = base.join(format!("own-{}", &fingerprint(all)[..16]));
    let whole = crate::languages::imports::packages::real_path(folder).map_err(|why| format!("Lidra could not read {}: {why}", folder.display()))?;
    seal::filled(&place, |half| {
        let to = crate::languages::imports::packages::real_path(half).map_err(cannot(half))?.join(OWN);
        let (to, with) = (to.to_string_lossy(), home.join(INSIDE).join("*"));
        let with = with.to_string_lossy();
        let release = release.unwrap_or(u32::MAX).min(found()?.feature()).to_string();
        let words = [&["-parameters", "-encoding", "UTF-8", "--release", &release, "-d", &to, "-cp", &with, "-sourcepath", "."][..], &own].concat();
        let done = jdk_tool("javac", &words, &whole)?;
        if !done.status.success() {
            let said = String::from_utf8_lossy(&done.stderr).lines().filter(|line| !line.starts_with("Picked up ")).collect::<Vec<_>>().join("\n");
            return Ok(Err(format!("{} does not compile:\n{said}", own.join(", "))));
        }
        fs::copy(home.join(HELPER_FILE), half.join(HELPER_FILE)).map_err(cannot(half))?;
        fs::write(half.join(ELSEWHERE), home.join(INSIDE).to_string_lossy().as_bytes()).map_err(cannot(half))?;
        Ok(Ok(()))
    })??;
    crate::languages::imports::packages::real_path(&place).map_err(|why| why.to_string())
}

fn inside(home: &Path) -> PathBuf {
    fs::read_to_string(home.join(ELSEWHERE)).map_or_else(|_| home.join(INSIDE), PathBuf::from)
}

/// The package of a jar, and its version if the registry has it.
fn named(jar: &Path) -> Option<(String, String)> {
    let all = fs::read_to_string(jar.parent()?.with_file_name(NAMES)).ok()?;
    all.lines().find_map(|line| {
        let [file, name, version] = line.split('\t').collect::<Vec<_>>()[..] else { return None };
        (*file == *jar.file_name()?.to_string_lossy()).then(|| (name.into(), version.into()))
    })
}

/// The jars of a folder that `fetch` gave.
pub fn jars(home: &Path) -> Vec<PathBuf> {
    let inside = inside(home);
    let mut all: Vec<PathBuf> = fs::read_dir(inside).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|end| end == "jar")).collect();
    all.sort();
    all
}

/// Where the program's own classes are.
pub fn own_classes(home: &Path) -> PathBuf {
    home.join(OWN)
}

/// Whether other Java code finds this package by itself, as it does a driver for a
/// database: the jar then lists what it has for them.
// @spec JAVA-018
pub fn is_found_by_others(home: &Path, name: &str) -> bool {
    let of_it = |jar: &PathBuf| named(jar).is_some_and(|(known, _)| known == name);
    jars(home).iter().filter(|jar| of_it(jar)).filter_map(|jar| Zip::open(jar).ok()).any(|zip| zip.names().any(|name| name.starts_with("META-INF/services/") && !name.ends_with('/')))
}

// ---- Versions ----

/// Whether a version is one to try out, and not yet for everybody.
fn is_early(version: &str) -> bool {
    let low = version.to_lowercase();
    let parts = low.split(['-', '.', '_', '+']).map(|part| part.trim_end_matches(|letter: char| letter.is_ascii_digit()));
    parts.into_iter().any(|part| ["alpha", "beta", "rc", "cr", "m", "ea", "snapshot", "pre", "preview", "dev", "milestone", "b", "incubating"].contains(&part))
}

fn numbers(version: &str) -> Vec<u64> {
    version.split(|letter: char| !letter.is_ascii_digit()).filter_map(|part| part.parse().ok()).collect()
}

/// The newest version of a package, or this one if there is one.
// @spec PKG-004, PKG-006
pub fn version_of(name: &str, wanted: Option<&str>) -> Result<String, String> {
    let parts: Vec<&str> = name.split(':').collect();
    let [group, own, ..] = parts[..] else {
        return Err(format!("A Java package has two names with a colon between them, as in org.jsoup:jsoup, and {name} has one."));
    };
    let work = packages::cache().join("java").join(format!("ask-{}", std::process::id()));
    fs::create_dir_all(&work).map_err(cannot(&work))?;
    let of = |version: &str| maven(&work, &["-U", "dependency:copy", &format!("-Dartifact={group}:{own}:{version}:pom"), "-DoutputDirectory=got"]);
    let done = (|| {
        if let Some(wanted) = wanted {
            if of(wanted)?.is_ok() {
                return Ok(wanted.to_string());
            }
        }
        match of("RELEASE")? {
            Ok(_) => {}
            Err(why) if why.contains("Could not find") || why.contains("resolve version") => return Err(format!("Maven's registry has no package called {name}.")),
            Err(why) => return Err(failed(&why, &[])),
        }
        // The file that came has the version in its name.
        let mut came = fs::read_dir(work.join("got")).into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned());
        let mut newest = came.find_map(|file| file.strip_prefix(&format!("{own}-"))?.strip_suffix(".pom").map(str::to_string)).ok_or_else(|| format!("Maven found {name}, and not which versions it has."))?;
        if is_early(&newest) {
            // Maven leaves the list of versions where it keeps all that it fetched.
            let said = maven(&work, &["help:evaluate", "-Dexpression=settings.localRepository", "-DforceStdout"])?.map_err(|why| failed(&why, &[]))?;
            let place = Path::new(said.lines().last().unwrap_or_default().trim()).join(group.replace('.', "/")).join(own);
            let lists = fs::read_dir(&place).into_iter().flatten().flatten().filter(|entry| entry.file_name().to_string_lossy().starts_with("maven-metadata-")).filter_map(|entry| fs::read_to_string(entry.path()).ok());
            let all: Vec<String> = lists.flat_map(|text| text.split("<version>").skip(1).filter_map(|part| part.split('<').next().map(str::to_string)).collect::<Vec<_>>()).collect();
            newest = all.into_iter().filter(|version| !is_early(version)).max_by_key(|version| numbers(version)).unwrap_or(newest);
        }
        match wanted {
            Some(wanted) => Err(format!("{name} has no version {wanted}. The newest is {newest}.")),
            None => Ok(newest),
        }
    })();
    let _ = fs::remove_dir_all(&work);
    done
}

/// The version of a package in a jar.
pub fn version_in(jar: &Path) -> Result<String, String> {
    let zip = Zip::open(jar)?;
    let about = zip.names().find(|name| name.starts_with("META-INF/maven/") && name.ends_with("/pom.properties")).map(str::to_string);
    let said = |name: &str, start: &str| zip.read(name).ok().and_then(|bytes| String::from_utf8_lossy(&bytes).lines().find_map(|line| line.strip_prefix(start).map(|rest| rest.trim().to_string())));
    let named = || {
        let name = jar.file_stem()?.to_string_lossy().into_owned();
        name.match_indices('-').find(|(at, _)| name[at + 1..].starts_with(|letter: char| letter.is_ascii_digit())).map(|(at, _)| name[at + 1..].to_string())
    };
    about.and_then(|name| said(&name, "version=")).or_else(|| said("META-INF/MANIFEST.MF", "Implementation-Version:")).or_else(named).ok_or_else(|| format!("{} does not say which version it is", jar.display()))
}

/// The source of a package, where Maven has it: a jar with the files.
// @spec JAVA-003
pub fn source(name: &str, version: &str) -> Option<PathBuf> {
    if version.is_empty() {
        return None;
    }
    let home = packages::cache().join("types").join(format!("source-{}-{version}", packages::file_name(name)));
    seal::filled(&home, |half| {
        eprintln!("Fetching the source of {name}, for the names of its inputs");
        // One that has none is asked for only once.
        let _ = maven(half, &["dependency:copy", &format!("-Dartifact={name}:{version}:jar:sources"), "-DoutputDirectory=."])?;
        Ok(Ok::<(), String>(()))
    })
    .ok()?
    .ok()?;
    fs::read_dir(home).ok()?.flatten().map(|entry| entry.path()).find(|path| path.extension().is_some_and(|end| end == "jar"))
}
