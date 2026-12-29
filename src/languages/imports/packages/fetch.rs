//! Fetches the JavaScript packages, and keeps the lock of what was fetched.

use super::*;

/// A package that was fetched, directly or because another needs it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Locked {
    name: String,
    version: String,
    fingerprint: String,
    /// Where npm put it, if that is not the usual place.
    place: Option<String>,
    needs: Vec<String>,
    /// The systems it is for, where not all: `os linux`, `cpu x64`.
    only: Vec<(String, String)>,
}

impl Locked {
    fn line(&self) -> String {
        let mut line = format!("js \"{}\" {} \"{}\"", self.name, self.version, self.fingerprint);
        if let Some(place) = &self.place {
            line += &format!(" in \"{place}\"");
        }
        for need in &self.needs {
            line += &format!(" needs \"{need}\"");
        }
        for (what, of) in &self.only {
            line += &format!(" {what} \"{of}\"");
        }
        line + "\n"
    }

    fn read(line: &str) -> Option<Locked> {
        let words: Vec<&str> = words(line).into_iter().map(|(_, word)| word).collect();
        let ["js", name, version, print, rest @ ..] = &words[..] else { return None };
        let mut locked = Locked { name: quoted(name)?.into(), version: version.to_string(), fingerprint: quoted(print)?.into(), place: None, needs: vec![], only: vec![] };
        for pair in rest.chunks(2) {
            let [what, of] = pair else { return None };
            let of = quoted(of)?.to_string();
            match *what {
                "in" => locked.place = Some(of),
                "needs" => locked.needs.push(of),
                what => locked.only.push((what.into(), of)),
            }
        }
        Some(locked)
    }

    fn place(&self) -> String {
        self.place.clone().unwrap_or_else(|| format!("node_modules/{}", self.name))
    }
}

/// Sees to it that the JavaScript packages are on this machine, and gives the
/// folder that holds them.
// @spec PKG-007, PKG-008, PKG-009, PKG-010, PKG-014, JS-006
pub fn fetch(packages: &Packages, folder: &Path) -> Result<PathBuf, String> {
    let wanted: Vec<&Package> = packages.packages.iter().filter(|package| package.language == "js").collect();
    let whole = |path: &str| real_path(folder.join(path)).map_err(|why| format!("Lidra could not find {path}, where a package comes from: {why}"));
    let mut prints = BTreeMap::new();
    for package in &wanted {
        if let Some(from) = &package.from {
            prints.insert(package.name.clone(), print_of(&whole(from)?)?);
        }
    }
    let lock_file = folder.join(LOCK);
    let old = fs::read_to_string(&lock_file).unwrap_or_default();
    // The lines of other languages stay as they are, after these.
    let (old, others): (String, String) = old.split_inclusive('\n').partition(|line| line.starts_with("js "));
    let locked: Option<Vec<Locked>> = old.lines().map(Locked::read).collect();
    let fits = |locked: &Vec<Locked>| {
        wanted.iter().all(|package| {
            locked.iter().any(|known| known.name == package.name && known.version == package.version && known.place.is_none() && prints.get(&package.name).is_none_or(|print| *print == known.fingerprint))
        }) && needed(locked, &wanted) == locked.len()
    };
    let locked = locked.filter(fits);
    let scripts: String = wanted.iter().filter(|package| package.scripts.is_some()).map(|package| package.name.as_str()).collect::<Vec<_>>().join(" ");
    let home = |lock: &str| cache().join("js").join(&fingerprint(format!("{lock}{scripts}{HELPER}{}", std::env::consts::OS))[..16]);
    if let Some(locked) = &locked {
        let there = home(&lines(locked));
        if there.join(HELPER_FILE).exists() {
            return real_path(&there).map_err(|why| why.to_string());
        }
    }

    // Made beside and then renamed, so that nobody uses half of it.
    let half = cache().join("js").join(format!("half-{}-{}", std::process::id(), &fingerprint(folder.to_string_lossy().as_bytes())[..8]));
    let cannot = |why: std::io::Error| format!("Lidra could not write in {}: {why}", half.display());
    let _ = fs::remove_dir_all(&half);
    fs::create_dir_all(&half).map_err(cannot)?;
    let made = (|| {
        let mut locked = locked.unwrap_or_default();
        if !wanted.is_empty() {
            let names: Vec<String> = wanted.iter().map(|package| format!("{} {}", package.name, package.version)).collect();
            eprintln!("Fetching {}", names.join(", "));
            let mut wants = Vec::new();
            for package in &wanted {
                let from = match &package.from {
                    Some(from) => format!("file:{}", whole(from)?.display()),
                    None => package.version.clone(),
                };
                wants.push(format!("{}: {}", json(&package.name), json(&from)));
            }
            let wants = wants.join(", ");
            fs::write(half.join("package.json"), format!("{{\"private\": true, \"dependencies\": {{{wants}}}}}")).map_err(cannot)?;
            // npm keeps no fingerprint of a folder, so with one it works the whole out anew.
            let known = !locked.is_empty() && prints.is_empty();
            if known {
                fs::write(half.join("package-lock.json"), npm_lock(&locked, &wants)).map_err(cannot)?;
            }
            npm(&half, if known { &["ci"] } else { &["install", "--install-links"] }).map_err(|why| {
                // @spec PKG-009
                match locked.iter().find(|package| why.contains("EINTEGRITY") && why.contains(&package.fingerprint)) {
                    Some(other) => format!("{} {} is not what it was when {LOCK} was written, so it is not used.", other.name, other.version),
                    None => why,
                }
            })?;
            if !known {
                locked = locked_by_npm(&half, &prints)?;
            }
            for package in &wanted {
                let found = locked.iter().find(|known| known.name == package.name && known.place.is_none());
                if let Some(found) = found.filter(|found| found.version != package.version) {
                    return Err(format!("{} in {} is version {}, not {}", package.name, package.from.as_deref().unwrap_or("the registry"), found.version, package.version));
                }
            }
            for package in wanted.iter().filter(|package| package.scripts.is_some()) {
                npm(&half, &["rebuild", &package.name])?;
            }
        }
        fs::write(half.join(HELPER_FILE), HELPER).map_err(cannot)?;
        Ok(lines(&locked))
    })();
    let lock = match made {
        Ok(lock) => lock,
        Err(why) => {
            let _ = fs::remove_dir_all(&half);
            return Err(why);
        }
    };
    if lock != old {
        fs::write(&lock_file, format!("{lock}{others}")).map_err(|why| format!("Lidra could not write {}: {why}", lock_file.display()))?;
    }
    let home = home(&lock);
    if let Err(why) = moved(&half, &home) {
        let _ = fs::remove_dir_all(&half);
        // Another Lidra may have been quicker.
        if !home.join(HELPER_FILE).exists() {
            return Err(format!("Lidra could not write {}: {why}", home.display()));
        }
    }
    real_path(&home).map_err(|why| why.to_string())
}

pub(super) fn lines(locked: &[Locked]) -> String {
    locked.iter().map(Locked::line).collect()
}

/// How many of these packages the wanted ones need, directly or not.
// @spec PKG-005
pub(super) fn needed(locked: &[Locked], wanted: &[&Package]) -> usize {
    let mut reached: Vec<usize> = Vec::new();
    let mut names: Vec<(String, String)> = wanted.iter().map(|package| (String::new(), package.name.clone())).collect();
    while let Some((from, name)) = names.pop() {
        // Node looks in each folder above the one that asks.
        let mut above = from;
        let found = loop {
            let place = if above.is_empty() { format!("node_modules/{name}") } else { format!("{above}/node_modules/{name}") };
            if let Some(at) = locked.iter().position(|known| known.place() == place) {
                break Some(at);
            }
            if above.is_empty() {
                break None;
            }
            above = above.rfind("/node_modules/").map_or(String::new(), |at| above[..at].to_string());
        };
        let Some(at) = found.filter(|at| !reached.contains(at)) else { continue };
        reached.push(at);
        names.extend(locked[at].needs.iter().map(|need| (locked[at].place(), need.clone())));
    }
    reached.len()
}

pub(super) fn json(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

pub(super) fn npm_lock(locked: &[Locked], wants: &str) -> String {
    let entries = locked.iter().map(|known| {
        // Without `hasInstallScript`, `npm rebuild` would not look for the scripts of
        // one that may run them. No others run.
        let needs: Vec<String> = known.needs.iter().map(|need| format!("{}: \"*\"", json(need))).collect();
        let list = |what: &str| {
            let of: Vec<String> = known.only.iter().filter(|(known, _)| known == what).map(|(_, of)| json(of)).collect();
            if of.is_empty() { String::new() } else { format!(", \"{what}\": [{}]", of.join(", ")) }
        };
        let optional = if known.only.is_empty() { "" } else { ", \"optional\": true" };
        // One that is only for another system may be missing.
        let part = if locked.iter().any(|other| known.needs.contains(&other.name) && !other.only.is_empty()) { "optionalDependencies" } else { "dependencies" };
        format!("{}: {{\"version\": {}, \"integrity\": {}, \"hasInstallScript\": true, \"{part}\": {{{}}}{}{}{}{optional}}}", json(&known.place()), json(&known.version), json(&known.fingerprint), needs.join(", "), list("os"), list("cpu"), list("libc"))
    });
    format!("{{\"lockfileVersion\": 3, \"requires\": true, \"packages\": {{\"\": {{\"dependencies\": {{{wants}}}}}, {}}}}}", entries.collect::<Vec<_>>().join(", "))
}

/// What npm fetched, from the lock it wrote.
pub(super) fn locked_by_npm(folder: &Path, prints: &BTreeMap<String, String>) -> Result<Vec<Locked>, String> {
    const READ: &str = r#"
const all = JSON.parse(require('fs').readFileSync('package-lock.json', 'utf8')).packages;
for (const [place, it] of Object.entries(all)) {
  if (!place) continue;
  const name = place.slice(place.lastIndexOf('node_modules/') + 13);
  const line = [name, it.version, it.integrity ?? '', place === 'node_modules/' + name ? '' : place];
  const there = (need) => Object.keys(all).some((other) => other.endsWith('node_modules/' + need));
  const needs = Object.keys({ ...it.dependencies, ...it.optionalDependencies, ...it.peerDependencies }).filter(there);
  const only = ['os', 'cpu', 'libc'].flatMap((what) => (it[what] ?? []).map((of) => what + ' ' + of));
  console.log([...line, needs.join(' '), only.join(',')].join('\t'));
}"#;
    let said = tool(Command::new("node").arg("-e").arg(READ).current_dir(folder), "node")?;
    let locked = said.lines().filter_map(|line| {
        let [name, version, integrity, place, needs, only] = line.split('\t').collect::<Vec<_>>()[..] else { return None };
        let only = only.split(',').filter_map(|one| one.split_once(' ')).map(|(what, of)| (what.to_string(), of.to_string())).collect();
        let print = prints.get(name).filter(|_| place.is_empty()).cloned().unwrap_or_else(|| integrity.to_string());
        Some(Locked { name: name.into(), version: version.into(), fingerprint: print, place: (!place.is_empty()).then(|| place.to_string()), needs: needs.split_whitespace().map(str::to_string).collect(), only })
    });
    Ok(locked.collect())
}

pub fn npm(folder: &Path, words: &[&str]) -> Result<String, String> {
    let mut command = Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" });
    command.args(words).args(["--no-audit", "--no-fund", "--loglevel=error"]).current_dir(folder);
    if words[0] != "rebuild" {
        command.arg("--ignore-scripts");
    }
    tool(&mut command, "npm")
}

/// Runs a tool of another language, and gives what it prints.
// @spec PKG-012
pub fn tool(command: &mut Command, name: &str) -> Result<String, String> {
    match command.output() {
        Ok(done) if done.status.success() => Ok(String::from_utf8_lossy(&done.stdout).into_owned()),
        Ok(done) => Err(format!("{name} could not do its part:\n{}", String::from_utf8_lossy(&done.stderr).trim_end())),
        Err(why) if why.kind() == ErrorKind::NotFound => Err(format!("Lidra needs {name} for JavaScript packages, and it is not installed.\n  try: install Node from nodejs.org")),
        Err(why) => Err(format!("Lidra could not start {name}: {why}")),
    }
}

/// The version of a runtime on this machine, such as 22.13.1.
pub fn version_here(runtime: &str) -> Option<String> {
    if runtime == "python" {
        return python::command().map(|(_, version)| version).ok();
    }
    if runtime == "java" {
        return java::found().map(|jdk| jdk.version).ok();
    }
    let said = Command::new(runtime).arg("--version").output().ok()?;
    let said = String::from_utf8_lossy(&said.stdout).trim().trim_start_matches('v').to_string();
    is_version(&said).then_some(said)
}

/// Whether npm would leave this package out on a system, going by the lock.
pub fn is_kept_from(folder: &Path, name: &str, system: &str) -> bool {
    let Some(npm) = SYSTEMS.iter().find(|(known, _)| *known == system).map(|(_, npm)| *npm) else { return false };
    let lock = fs::read_to_string(folder.join(LOCK)).unwrap_or_default();
    let Some(locked) = lock.lines().filter_map(Locked::read).find(|known| known.name == name && known.place.is_none()) else { return false };
    let of: Vec<&str> = locked.only.iter().filter(|(what, _)| what == "os").map(|(_, of)| of.as_str()).collect();
    let (not, only): (Vec<&str>, Vec<&str>) = of.iter().partition(|of| of.starts_with('!'));
    not.iter().any(|of| of[1..] == *npm) || (!only.is_empty() && !only.contains(&npm))
}

/// How many packages of a language the lock of a folder holds.
pub fn locked_count(folder: &Path, language: &str) -> usize {
    fs::read_to_string(folder.join(LOCK)).unwrap_or_default().lines().filter(|line| line.split(' ').next() == Some(language)).count()
}
