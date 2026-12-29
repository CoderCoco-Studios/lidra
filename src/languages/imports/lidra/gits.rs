//! Fetches packages written in Lidra from the Git repositories that they live in. Nothing
//! of a package runs here: its files are read out of Git and written down.

use crate::languages::imports::packages::{self, Version, FILE};
use crate::shared::fingerprint::{fingerprint, sha256};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

/// How the fingerprint of a package is made. Another way would have another number.
// @spec PUB-055
const METHOD: &str = "1";

/// The files of a package in one version, as Git holds them.
pub type Contents = BTreeMap<String, Vec<u8>>;

/// Runs Git, and gives what it writes, or what it says is wrong.
// @spec PUB-052
pub fn git<S: AsRef<OsStr>>(folder: &Path, words: impl IntoIterator<Item = S>, input: Option<&Path>) -> Result<Result<Vec<u8>, String>, String> {
    let mut command = Command::new("git");
    command.args(words).current_dir(if folder.as_os_str().is_empty() { Path::new(".") } else { folder });
    // It must not wait for a password that nobody types.
    command.env("GIT_TERMINAL_PROMPT", "0").env("LC_ALL", "C");
    for own in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX"] {
        command.env_remove(own);
    }
    if let Some(input) = input {
        command.stdin(fs::File::open(input).map_err(|why| format!("Lidra could not read {}: {why}", input.display()))?);
    }
    match command.output() {
        Ok(done) if done.status.success() => Ok(Ok(done.stdout)),
        Ok(done) => Ok(Err(String::from_utf8_lossy(&done.stderr).trim_end().to_string())),
        Err(why) if why.kind() == ErrorKind::NotFound => Err("Lidra needs Git for packages written in Lidra, and it is not installed.\n  try: install it from git-scm.com".into()),
        Err(why) => Err(format!("Lidra could not start Git: {why}")),
    }
}

/// Where a package is, and the folder of it there.
pub struct Home {
    pub address: String,
    pub within: String,
}

impl Home {
    /// The tag of a version there.
    pub fn tag(&self, version: Version) -> String {
        if self.within.is_empty() { format!("v{version}") } else { format!("{}/v{version}", self.within) }
    }
}

/// The one place that knows where a name is kept.
// @spec PUB-010, PUB-014
fn home(name: &str, from: Option<&str>) -> Home {
    if let Some(from) = from {
        return Home { address: from.into(), within: String::new() };
    }
    let mut parts = name.splitn(3, '/');
    let (owner, repository) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
    Home { address: format!("https://github.com/{owner}/{repository}"), within: parts.next().unwrap_or_default().into() }
}

/// The published versions of a package, the oldest first, each with its tag.
pub fn versions(name: &str, from: Option<&str>) -> Result<Vec<(Version, String)>, String> {
    let home = home(name, from);
    let all = versions_at(name, &home)?;
    if all.is_empty() {
        return Err(format!("{name} has no version yet: {} has no tag such as {}.", plain(&home.address), home.tag(Version([1, 0, 0]))));
    }
    Ok(all)
}

pub fn versions_at(name: &str, home: &Home) -> Result<Vec<(Version, String)>, String> {
    let said = git(Path::new("."), ["ls-remote", "--tags", "--", &home.address], None)?.map_err(|says| unreached(name, home, &says))?;
    let before = if home.within.is_empty() { "v".to_string() } else { format!("{}/v", home.within) };
    let said = String::from_utf8_lossy(&said).into_owned();
    let tags = said.lines().filter_map(|line| line.split_once("\trefs/tags/")).map(|(_, tag)| tag);
    let mut all: Vec<(Version, String)> = tags.filter_map(|tag| Some((Version::read(tag.to_ascii_lowercase().strip_prefix(&before)?)?, tag.to_string()))).collect();
    all.sort();
    Ok(all)
}

/// Every package in a repository, by the folder that it is in, with its newest version.
pub fn all_in(address: &str) -> Result<BTreeMap<String, Version>, String> {
    let said = git(Path::new("."), ["ls-remote", "--tags", "--", address], None)?.map_err(|says| format!("Git could not reach {}:\n{says}", plain(address)))?;
    let mut all = BTreeMap::new();
    for tag in String::from_utf8_lossy(&said).lines().filter_map(|line| Some(line.split_once("\trefs/tags/")?.1.to_ascii_lowercase())) {
        let (within, last) = tag.rsplit_once('/').unwrap_or(("", &tag));
        let Some(version) = last.strip_prefix('v').and_then(Version::read) else { continue };
        let newest = all.entry(within.to_string()).or_insert(version);
        *newest = version.max(*newest);
    }
    Ok(all)
}

/// An address without the name and key that some write before the host.
pub fn plain(address: &str) -> String {
    match address.split_once("://") {
        Some((way, rest)) => {
            let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
            format!("{way}://{}/{path}", host.rsplit('@').next().unwrap_or(host))
        }
        None => address.into(),
    }
}

fn unreached(name: &str, home: &Home, says: &str) -> String {
    if ["not found", "could not read Username", "does not exist", "Authentication failed", "does not appear to be a git repository"].iter().any(|part| says.contains(part)) {
        return format!("There is no package {name} that you can read at {}.\n  try: for a private one, sign Git in there first", plain(&home.address));
    }
    format!("Git could not reach {}:\n{says}", plain(&home.address))
}

/// The newest version of a package that is not withdrawn, and the withdrawn ones, each
/// with the reason.
// @spec PUB-010, PUB-047
pub fn newest(name: &str, from: Option<&str>) -> Result<(Version, Vec<(Version, String)>), String> {
    let all = versions(name, from)?;
    let last = all[all.len() - 1].0;
    let (folder, _) = fetch(name, last, from, None)?;
    let withdrawn = crate::languages::imports::lidra::packs::described(&folder, &format!("{name} {last}"), &format!("{name} {last}"))?.publishes.map_or(vec![], |publishes| publishes.withdrawn);
    let good = all.iter().rev().map(|(version, _)| *version).find(|version| !withdrawn.iter().any(|(gone, _)| gone == version));
    Ok((good.ok_or_else(|| format!("Every version of {name} is withdrawn."))?, withdrawn))
}

/// The folder with a package on this machine, and its fingerprint. `known` is the one in
/// the lock.
// @spec PUB-022, PUB-050, PUB-051
pub fn fetch(name: &str, version: Version, from: Option<&str>, known: Option<&str>) -> Result<(PathBuf, String), String> {
    fetch_at(name, version, &home(name, from), known)
}

pub fn fetch_at(name: &str, version: Version, home: &Home, known: Option<&str>) -> Result<(PathBuf, String), String> {
    let cache = packages::cache().join(packages::LIDRA);
    let place = |print: &str| cache.join(print.split_once(':').map_or("other", |(_, print)| &print[..print.len().min(32)]));
    if let Some(print) = known.filter(|print| print.starts_with(&format!("{METHOD}:")) && place(print).join(FILE).exists()) {
        return Ok((place(print), print.into()));
    }
    let all = versions_at(name, home)?;
    let Some((_, tag)) = all.iter().find(|(known, _)| *known == version) else {
        return Err(match all.last() {
            Some((newest, _)) => format!("{name} has no version {version}. The newest is {newest}."),
            None => format!("{name} has no version yet: {} has no tag such as {}.", plain(&home.address), home.tag(version)),
        });
    };
    eprintln!("Fetching {name} {version}");
    let half = cache.join(format!("half-{}-{}", std::process::id(), &fingerprint(format!("{name} {version}"))[..8]));
    let cannot = |why: std::io::Error| format!("Lidra could not write in {}: {why}", half.display());
    let _ = fs::remove_dir_all(&half);
    fs::create_dir_all(half.join("git")).map_err(cannot)?;
    let done = (|| {
        let bare = half.join("git");
        git(&bare, ["init", "-q", "--bare", "--template="], None)?.map_err(|says| format!("Git could not do its part:\n{says}"))?;
        git(&bare, ["fetch", "-q", "--depth", "1", "--no-tags", "--", &home.address, &format!("refs/tags/{tag}")], None)?.map_err(|says| unreached(name, home, &says))?;
        let contents = contents(&bare, "FETCH_HEAD", &home.within).map_err(|why| format!("{name} {version} {why}"))?;
        let print = print(&contents);
        // @spec PUB-051
        if known.is_some_and(|known| known != print) {
            return Err(format!("{name} {version} is not what it was when {} was written, so it is not used.\n  Somebody moved its tag. Ask its author, and take another version", packages::LOCK));
        }
        written(&contents, &half.join("files")).map_err(cannot)?;
        Ok(print)
    })();
    let placed = done.and_then(|print| {
        let there = place(&print);
        // Another Lidra may have been quicker.
        match crate::shared::names::moved(half.join("files"), &there) {
            Err(why) if !there.join(FILE).exists() => Err(cannot(why)),
            _ => Ok((there, print)),
        }
    });
    let _ = fs::remove_dir_all(&half);
    placed
}

/// Writes the files of a package into a folder.
pub fn written(contents: &Contents, folder: &Path) -> std::io::Result<()> {
    for (path, bytes) in contents {
        let path = folder.join(path);
        fs::create_dir_all(path.with_file_name(""))?;
        fs::write(&path, bytes)?;
    }
    Ok(())
}

/// What stands for the names and contents of a package's files, the same on every system.
// @spec PUB-050, PUB-055
pub fn print(contents: &Contents) -> String {
    let whole: Vec<u8> = contents.iter().flat_map(|(name, bytes)| [name.as_bytes(), b"\0", &(bytes.len() as u64).to_be_bytes(), bytes].concat()).collect();
    format!("{METHOD}:{}", sha256(&whole))
}

/// The files of one folder in a commit, by their names in that folder.
// @spec PUB-058
pub fn contents(repository: &Path, commit: &str, within: &str) -> Result<Contents, String> {
    let failed = |says: String| format!("could not be read by Git:\n{says}");
    let listed = git(repository, ["ls-tree", "-r", "-z", "--full-tree", commit], None)?.map_err(failed)?;
    let mut files: Vec<(String, String)> = Vec::new();
    for entry in listed.split(|byte| *byte == 0).filter(|entry| !entry.is_empty()) {
        let entry = std::str::from_utf8(entry).map_err(|_| "has a file whose name is not UTF-8 text".to_string())?;
        let Some((about, path)) = entry.split_once('\t') else { continue };
        let before = if within.is_empty() { 0 } else { within.len() + 1 };
        if before > 0 && !path.get(..before).is_some_and(|start| start.eq_ignore_ascii_case(&format!("{within}/"))) {
            continue;
        }
        let path = &path[before..];
        let about: Vec<&str> = about.split(' ').collect();
        let [mode, _, id] = about[..] else { continue };
        match mode {
            "120000" => return Err(format!("holds the link {path}, and not every system has links")),
            "160000" => return Err(format!("holds another repository in {path}, which Lidra does not fetch")),
            _ => {}
        }
        if path.split('/').any(|part| ["", ".", ".."].contains(&part) || part.eq_ignore_ascii_case(".git")) || path.contains(['\\', ':']) {
            return Err(format!("holds a file called {path}, which would lead out of it"));
        }
        files.push((path.into(), id.into()));
    }
    if files.is_empty() {
        return Err(format!("holds nothing{}", if within.is_empty() { String::new() } else { format!(" in the folder {within}") }));
    }
    let asked = std::env::temp_dir().join(format!("lidra-asked-{}-{}", std::process::id(), &fingerprint(format!("{}{commit}{within}", repository.display()))[..12]));
    fs::write(&asked, files.iter().map(|(_, id)| format!("{id}\n")).collect::<String>()).map_err(|why| format!("could not be read: {why}"))?;
    let told = git(repository, ["cat-file", "--batch"], Some(&asked));
    let _ = fs::remove_file(&asked);
    let told = told?.map_err(failed)?;
    // Each file is a line that ends with its size, its bytes, and a line break.
    let mut contents = Contents::new();
    let mut at = 0;
    for (path, _) in files {
        let short = || failed(format!("it gave too little of {path}"));
        let end = told[at..].iter().position(|byte| *byte == b'\n').ok_or_else(short)? + at;
        let size: usize = std::str::from_utf8(&told[at..end]).ok().and_then(|line| line.rsplit(' ').next()?.parse().ok()).ok_or_else(short)?;
        let bytes = told.get(end + 1..end + 1 + size).ok_or_else(short)?.to_vec();
        at = end + size + 2;
        contents.insert(path, bytes);
    }
    Ok(contents)
}

// ---- The lock ----

/// What the lock says of the packages written in Lidra: each name, version and fingerprint.
pub fn locked(folder: &Path) -> Vec<(String, Version, String)> {
    let lock = fs::read_to_string(folder.join(packages::LOCK)).unwrap_or_default();
    let read = |line: &str| {
        let words: Vec<&str> = packages::words(line).into_iter().map(|(_, word)| word).collect();
        let [packages::LIDRA, name, version, print] = words[..] else { return None };
        Some((packages::quoted(name)?.to_string(), Version::read(version)?, packages::quoted(print)?.to_string()))
    };
    lock.lines().filter_map(read).collect()
}

/// Puts these packages in the lock, in place of those written in Lidra that it has.
// @spec PUB-050
pub fn lock(folder: &Path, all: &[(String, Version, String)]) -> Result<(), String> {
    let path = folder.join(packages::LOCK);
    let old = fs::read_to_string(&path).unwrap_or_default();
    let others = old.lines().filter(|line| !line.starts_with("lidra ")).map(str::to_string);
    let own = all.iter().map(|(name, version, print)| format!("{} \"{name}\" {version} \"{print}\"", packages::LIDRA));
    let text: String = others.chain(own).map(|line| line + "\n").collect();
    if text == old {
        return Ok(());
    }
    fs::write(&path, text).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))
}
