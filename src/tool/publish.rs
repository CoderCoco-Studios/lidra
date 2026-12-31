//! `lidra publish` and `lidra find`: sharing a package written in Lidra through the Git
//! repository that it lives in. Its design is in docs/intent/publishing.

use crate::shared::data::Data;
use crate::tool::differ::{changes, lowest, Offer};
use crate::languages::imports::lidra::gits::{self, git, Contents, Home};
use crate::languages::imports::packages::{Packages, Publishes, Version, FILE, LIDRA};
use crate::languages::imports::lidra::packs::{described, file_of, offered};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The word that repositories on GitHub are marked with, so that others find them.
const TOPIC: &str = "lidra-package";

pub fn run(words: &[&str], usage: &str) -> Result<String, String> {
    let here = Path::new(".");
    let all = crate::languages::imports::packages::open(here)?;
    let publishes = all.publishes.as_ref().ok_or_else(|| format!("This folder holds no package: its {FILE} has no line with publishes.\n  try: publishes \"owner/repository\" 0.1.0"))?;
    match words {
        [] => ready(here, &all, publishes, false),
        ["--now"] => ready(here, &all, publishes, true),
        ["--withdraw", version, why] => withdraw(here, &all, publishes, version, why),
        ["--withdraw", ..] => Err("Say which version, and why.\n  try: lidra publish --withdraw 1.3.0 \"It loses the last color.\"".into()),
        _ => Err(usage.into()),
    }
}

/// The repository on this machine that a package is in, and where it is online.
struct Repository {
    /// Its name for the place online, such as `origin`.
    remote: String,
    home: Home,
    commit: String,
}

fn ask(folder: &Path, words: &[&str]) -> Result<String, String> {
    let said = git(folder, words, None)?.map_err(|says| format!("Git could not do its part:\n{says}"))?;
    Ok(String::from_utf8_lossy(&said).trim_end().to_string())
}

impl Repository {
    fn of(folder: &Path, publishes: &Publishes) -> Result<Repository, String> {
        let Ok(within) = git(folder, ["rev-parse", "--show-prefix"], None)? else {
            return Err("This folder is in no Git repository, and a package is published from one.\n  try: git init".into());
        };
        let within = String::from_utf8_lossy(&within).trim().trim_end_matches('/').to_string();
        let mut parts = publishes.name.splitn(3, '/');
        let repository = format!("{}/{}", parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
        let folder_said = parts.next().unwrap_or_default();
        if !within.eq_ignore_ascii_case(folder_said) {
            let should = if within.is_empty() { repository } else { format!("{repository}/{}", within.to_ascii_lowercase()) };
            return Err(format!("{} would be in {}, and this folder is {}.\n  try: publishes \"{should}\" {}", publishes.name, if folder_said.is_empty() { "the repository's own folder".into() } else { format!("the folder {folder_said}") }, if within.is_empty() { "the repository's own".into() } else { within }, publishes.version));
        }
        let commit = git(folder, ["rev-parse", "HEAD"], None)?.map_err(|_| "Nothing is committed here yet.\n  try: git add . and then git commit".to_string())?;
        // The addresses as they are written, such as git@github.com:ann/colors.git.
        let addresses = git(folder, ["config", "--get-regexp", r"^remote\..*\.url$"], None)?.unwrap_or_default();
        let addresses = String::from_utf8_lossy(&addresses).into_owned();
        let same = |address: &str| {
            let address = address.trim_end_matches('/').to_ascii_lowercase();
            address.trim_end_matches(".git").rsplit_once("github.com").is_some_and(|(_, rest)| rest.trim_start_matches([':', '/']) == repository)
        };
        let found = addresses.lines().filter_map(|line| line.split_once(' ')).find(|(_, address)| same(address));
        let (key, address) = found.ok_or_else(|| format!("This repository is not known to be github.com/{repository}, where {} would be fetched from.\n  try: git remote add origin https://github.com/{repository}", publishes.name))?;
        let remote = key.trim_start_matches("remote.").trim_end_matches(".url").to_string();
        Ok(Repository { remote, home: Home { address: address.into(), within }, commit: String::from_utf8_lossy(&commit).trim().to_string() })
    }

    /// Whether the commit is in a branch online.
    // @spec PUB-041
    fn is_online(&self, folder: &Path) -> Result<bool, String> {
        let heads = git(folder, ["ls-remote", "--heads", "--", &self.home.address], None)?.map_err(|says| format!("Git could not reach {}:\n{says}", gits::plain(&self.home.address)))?;
        for head in String::from_utf8_lossy(&heads).lines().filter_map(|line| line.split_whitespace().next()) {
            if head == self.commit || git(folder, ["merge-base", "--is-ancestor", &self.commit, head], None)?.is_ok() {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// Finds out whether a version can be published, says so, and publishes it if that is asked.
// @spec PUB-040, PUB-045
fn ready(folder: &Path, all: &Packages, publishes: &Publishes, now: bool) -> Result<String, String> {
    let (name, version) = (&publishes.name, publishes.version);
    let repository = Repository::of(folder, publishes)?;
    let short = &repository.commit[..7];
    let tag = repository.home.tag(version);
    let mut wrong = unfit(all, publishes);
    // @spec PUB-041
    let open = ask(folder, &["status", "--porcelain", "--untracked-files=all", "--", "."])?;
    let open: Vec<&str> = open.lines().map(|line| line.get(3..).unwrap_or(line)).filter(|path| !path.split('/').any(|part| part == ".lidra")).collect();
    if !open.is_empty() {
        wrong.push(format!("not committed: {}\n  try: git add and git commit", few(&open)));
    } else if !repository.is_online(folder)? {
        wrong.push(format!("the commit {short} is not online yet\n  try: git push"));
    }
    let versions = gits::versions_at(name, &repository.home)?;
    // @spec PUB-043
    if versions.iter().any(|(known, _)| *known == version) {
        wrong.push(format!("{version} is published already, and a version never changes\n  try: a higher version in {FILE}"));
    }
    let last = versions.iter().rev().map(|(known, _)| *known).find(|known| *known < version);
    if last.is_none() && !versions.is_empty() && !versions.iter().any(|(known, _)| *known == version) {
        wrong.push(format!("{version} is lower than the first one, {}", versions[0].0));
    }
    let contents = gits::contents(folder, &repository.commit, &repository.home.within).map_err(|why| format!("{name} {why}"))?;
    wrong.extend(unfit_files(&contents));
    if !wrong.is_empty() {
        return Err(refused(publishes, &wrong));
    }

    let copy = Copy::of(&contents)?;
    let mut lines = Vec::new();
    // @spec PUB-030
    if let Some(last) = last {
        let (old, _) = gits::fetch_at(name, last, &repository.home, None)?;
        let before = described(&old, &format!("{name} {last}"), &format!("{name} {last}"))?;
        let changes = changes(&Offer::of(&old, &before), &Offer::of(&copy.0, all));
        let lowest = lowest(last, &changes);
        if version < lowest {
            let most = changes.iter().map(|change| change.weight).max();
            let reasons: String = changes.iter().filter(|change| Some(change.weight) == most).map(|change| format!("\n    {}", change.says)).collect();
            return Err(refused(publishes, &[format!("after {last} the version must be {lowest} or higher, since:{reasons}")]));
        }
        lines.extend(changes.iter().map(|change| format!("  {}", change.says)));
        if lines.is_empty() {
            lines.push("  nothing that it offers changed, only what is inside".into());
        }
    }
    copy.passes(all).map_err(|why| refused(publishes, &[why]))?;

    let size: usize = contents.values().map(Vec::len).sum();
    let files = if contents.len() == 1 { "1 file".to_string() } else { format!("{} files", contents.len()) };
    lines.push(format!("  {files}, {} KB, from {} at {short}:", size.div_ceil(1000), gits::plain(&repository.home.address)));
    lines.extend(contents.keys().map(|path| format!("    {path}")));
    let from = last.map_or(String::new(), |last| format!("{last} -> "));
    let mut says = format!("{name} {from}{version} is ready{}.\n{}\n", if last.is_none() { ", its first version" } else { "" }, lines.join("\n"));
    // @spec PUB-056
    let copies = format!("Others may keep copies of it, as its license ({}) allows, so it cannot be taken back.", publishes.license.as_deref().unwrap_or_default());
    if !now {
        return Ok(format!("{says}{copies}\nNothing is sent yet. Publish it: lidra publish --now"));
    }
    git(folder, ["push", "-q", &repository.remote, &format!("{}:refs/tags/{tag}", repository.commit)], None)?.map_err(|why| format!("Git could not send {tag}, so nothing is published:\n{why}"))?;
    says = says.replacen(" is ready", " is published", 1);
    if last.is_none() {
        says += &format!("So that others find it, give the repository the topic {TOPIC} on its page at GitHub.\n");
    }
    Ok(format!("{says}{copies}\nUse it: lidra add {LIDRA} {name}"))
}

fn refused(publishes: &Publishes, wrong: &[String]) -> String {
    format!("{} {} cannot be published:\n  {}", publishes.name, publishes.version, wrong.join("\n  ").replace("\n  try", "\n    try"))
}

/// The first few of many names.
fn few(names: &[&str]) -> String {
    let more = names.len().saturating_sub(5);
    names[..names.len() - more].join(", ") + &if more > 0 { format!(" and {more} more") } else { String::new() }
}

/// What is wrong with the project's file for others.
// @spec PUB-043, PUB-048
fn unfit(all: &Packages, publishes: &Publishes) -> Vec<String> {
    let mut wrong = Vec::new();
    if publishes.license.is_none() {
        wrong.push("no license says what others may do with it\n  try: a line under publishes: license \"MIT\"".into());
    }
    if all.lidra.is_none() {
        wrong.push(format!("{FILE} does not say which Lidra it needs\n  try: needs {LIDRA} {}", env!("CARGO_PKG_VERSION")));
    }
    for package in &all.packages {
        if let Some(from) = package.from.as_ref().filter(|from| !from.contains("://")) {
            wrong.push(format!("{} comes from the folder {from}, which others do not have", package.name));
        }
    }
    wrong
}

/// What is wrong with the files for others.
// @spec PUB-044
fn unfit_files(contents: &Contents) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut known: BTreeMap<String, &str> = BTreeMap::new();
    for (path, bytes) in contents {
        if let Some(why) = secret(path, bytes) {
            wrong.push(format!("{path} {why}, and everyone could read it"));
        }
        if let Some((before, _)) = format!("/{path}").split_once("/.lidra/").filter(|_| !wrong.iter().any(|one: &String| one.contains("Lidra's own note"))) {
            let own = format!("{before}/.lidra");
            wrong.push(format!("{path} is Lidra's own note. Take it out with: git rm -r --cached {}\n    and write .lidra/ in .gitignore", &own[1..]));
        }
        if let Some(part) = path.split('/').find(|part| !is_name_everywhere(part)) {
            wrong.push(format!("Windows cannot hold a file called {part}{}", if part == path { String::new() } else { format!(", in {path}") }));
        }
        // Each folder on the way counts too.
        for end in path.match_indices('/').map(|(at, _)| at).chain([path.len()]) {
            let part = &path[..end];
            match known.insert(part.to_lowercase(), part) {
                Some(other) if other != part => wrong.push(format!("{other} and {part} are one name on macOS and Windows")),
                _ => {}
            }
        }
    }
    wrong
}

fn is_name_everywhere(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    let numbered = |start: &str| stem.strip_prefix(start).is_some_and(|rest| matches!(rest.as_bytes(), [b'1'..=b'9']));
    !(name.ends_with(['.', ' ']) || name.contains(|letter: char| "<>:\"|?*\\".contains(letter) || letter.is_control()) || ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT"))
}

/// Why a file looks like something that only its author should have.
fn secret(path: &str, bytes: &[u8]) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let example = [".example", ".sample", ".template"].iter().any(|end| name.ends_with(end));
    if (name == ".env" || name.starts_with(".env.")) && !example || [".netrc", ".pypirc", ".git-credentials", "id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].contains(&name.as_str()) {
        return Some("is a file that usually holds secrets".into());
    }
    if [".p12", ".pfx", ".jks", ".keystore"].iter().any(|end| name.ends_with(end)) {
        return Some("is a store of keys".into());
    }
    let text = String::from_utf8_lossy(bytes);
    if text.lines().any(|line| line.trim_start().starts_with("-----BEGIN ") && line.contains("PRIVATE KEY-----")) {
        return Some("holds a private key".into());
    }
    // How the keys of well-known services start, and how much follows at least.
    const KEYS: [(&str, usize, &str); 10] = [("ghp_", 36, "GitHub"), ("gho_", 36, "GitHub"), ("github_pat_", 60, "GitHub"), ("npm_", 36, "npm"), ("AKIA", 16, "Amazon"), ("AIza", 35, "Google"), ("sk-ant-", 40, "Anthropic"), ("sk-proj-", 40, "OpenAI"), ("sk_live_", 24, "Stripe"), ("xoxb-", 40, "Slack")];
    let is_part = |letter: char| letter.is_ascii_alphanumeric() || letter == '_' || letter == '-';
    KEYS.iter().find(|(start, count, _)| text.split(|letter| !is_part(letter)).any(|word| word.strip_prefix(start).is_some_and(|rest| rest.len() >= *count))).map(|(_, _, of)| format!("holds what looks like a key for {of}"))
}

/// The files of a commit in a folder of their own, so that nothing only this machine has
/// takes part.
struct Copy(PathBuf);

impl Copy {
    fn of(contents: &Contents) -> Result<Copy, String> {
        let copy = Copy(std::env::temp_dir().join(format!("lidra-published-{}", std::process::id())));
        let _ = fs::remove_dir_all(&copy.0);
        gits::written(contents, &copy.0).map_err(|why| format!("Lidra could not write in {}: {why}", copy.0.display()))?;
        Ok(copy)
    }

    /// Runs every test of what the package offers.
    // @spec PUB-042, PUB-049
    fn passes(&self, all: &Packages) -> Result<(), String> {
        let program = std::env::current_exe().map_err(|why| format!("Lidra could not find itself: {why}"))?;
        for module in offered(all) {
            let done = Command::new(&program).current_dir(&self.0).args(["test", "--all", &file_of(module)]).output().map_err(|why| format!("Lidra could not start itself: {why}"))?;
            if !done.status.success() {
                return Err(format!("its tests do not pass: lidra test --all {}\n{}", file_of(module), String::from_utf8_lossy(&done.stderr).trim_end()));
            }
        }
        Ok(())
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Writes that nobody should take a version any more.
// @spec PUB-047
fn withdraw(folder: &Path, all: &Packages, publishes: &Publishes, version: &str, why: &str) -> Result<String, String> {
    let name = &publishes.name;
    let gone = Version::read(version).ok_or_else(|| format!("A version of a package has three numbers, such as 1.2.0, and {version} does not."))?;
    if why.trim().is_empty() || why.contains(['"', '\n']) {
        return Err("The reason is one line of words, without quotes in it.".into());
    }
    if publishes.withdrawn.iter().any(|(known, _)| *known == gone) {
        return Err(format!("{name} {gone} is withdrawn already."));
    }
    let repository = Repository::of(folder, publishes)?;
    if !gits::versions_at(name, &repository.home)?.iter().any(|(known, _)| *known == gone) {
        return Err(format!("{name} {gone} was never published."));
    }
    let mut all = all.clone();
    if let Some(publishes) = &mut all.publishes {
        publishes.withdrawn.push((gone, why.trim().into()));
        publishes.withdrawn.sort();
    }
    crate::tool::add::save(folder, &all)?;
    Ok(format!("Wrote in {FILE} that {gone} is withdrawn. Others learn of it from the next version:\n  give it a higher version, commit, push, and lidra publish"))
}

// ---- Finding a package ----

/// Lists the packages on GitHub that fit these words.
// @spec PUB-015
pub fn find(words: &[String]) -> Result<String, String> {
    // Another place to ask, for tests.
    let place = std::env::var("LIDRA_GITHUB").unwrap_or_else(|_| "https://api.github.com".into());
    let asked = format!("q=topic:{TOPIC} {}", words.join(" "));
    let done = Command::new("curl").args(["-fsS", "--max-time", "60", "-H", "Accept: application/vnd.github+json", "-A", "lidra", "-G", "--data-urlencode", &asked, "--data", "per_page=20", "--"]).arg(format!("{place}/search/repositories")).output();
    let done = done.map_err(|_| "Searching needs curl, and it is not installed.\n  try: install curl".to_string())?;
    if !done.status.success() {
        return Err(format!("GitHub did not answer: {}", String::from_utf8_lossy(&done.stderr).trim().trim_start_matches("curl: ")));
    }
    let said = Data::read(&String::from_utf8_lossy(&done.stdout)).filter(|said| matches!(said.get("items"), Some(Data::Items(_)))).ok_or("GitHub answered something that Lidra cannot read.")?;
    let Some(Data::Items(items)) = said.get("items") else { return Ok(String::new()) };
    let found: Vec<(String, String)> = items.iter().filter_map(|item| Some((item.get("full_name")?.text()?.to_ascii_lowercase(), item.get("description").and_then(Data::text).unwrap_or_default().chars().filter(|letter| !letter.is_control()).collect()))).collect();
    // Each is asked for its versions at the same time as the others.
    let lines: Vec<String> = std::thread::scope(|all| {
        let asked: Vec<_> = found.iter().map(|(name, says)| {
            all.spawn(move || {
                let versions = gits::all_in(&format!("https://github.com/{name}")).unwrap_or_default();
                let more = if says.is_empty() { String::new() } else { format!("\n  {says}") };
                versions.into_iter().map(|(within, version)| if within.is_empty() { format!("{name} {version}{more}") } else { format!("{name}/{within} {version}{more}") }).collect::<Vec<_>>()
            })
        }).collect();
        asked.into_iter().flat_map(|one| one.join().unwrap_or_default()).collect()
    });
    Ok(match lines.is_empty() {
        true => format!("No package on GitHub fits {}.", words.join(" ")),
        false => format!("{}\nSee what one offers: lidra add {LIDRA} name, then lidra guide {LIDRA} name", lines.join("\n")),
    })
}
