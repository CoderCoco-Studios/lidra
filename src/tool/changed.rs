//! The lines of a program that differ from the main branch in Git.

use crate::compiler::ast::source::Files;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

pub struct Changed(BTreeMap<usize, BTreeSet<usize>>);

impl Changed {
    /// Asks Git about every file of the program, saved or not yet committed.
    // @spec COVER-022
    pub fn of(path: &Path, files: &Files, asked: impl Iterator<Item = usize>) -> Result<Changed, String> {
        let folder = path.with_file_name("");
        let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { &folder };
        let git = |args: &[&str]| {
            let done = Command::new("git").arg("-C").arg(folder).args(args).output().map_err(|why| format!("Lidra could not run Git, which says what changed: {why}"))?;
            Ok::<_, String>(done.status.success().then(|| String::from_utf8_lossy(&done.stdout).into_owned()))
        };
        if git(&["rev-parse", "--git-dir"])?.is_none() {
            return Err("--changed needs Git, and this folder is in no Git repository.".into());
        }
        let known = |name: &str| git(&["rev-parse", "--verify", "--quiet", &format!("{name}^{{commit}}")]);
        let mut main = None;
        for name in ["refs/remotes/origin/HEAD", "refs/heads/main", "refs/remotes/origin/main", "refs/heads/master", "refs/remotes/origin/master"] {
            if known(name)?.is_some() {
                main = Some(name);
                break;
            }
        }
        let main = main.ok_or("--changed compares with the main branch, and Git knows none called main or master here.")?;
        // What others did there since does not count as a change here.
        let from = git(&["merge-base", "HEAD", main])?.map_or(main.to_string(), |from| from.trim().to_string());
        let mut changed = BTreeMap::new();
        for file in asked {
            let name = &files.0[file].name;
            let lines: BTreeSet<usize> = if git(&["ls-files", "--error-unmatch", "--", name])?.is_none() {
                (1..=files.0[file].text.lines().count()).collect()
            } else {
                let told = git(&["diff", "--unified=0", "--no-color", "--no-ext-diff", "--no-textconv", &from, "--", name])?.ok_or(format!("Git could not compare {name} with the main branch."))?;
                told.lines().filter_map(new_lines).flatten().collect()
            };
            changed.insert(file, lines);
        }
        for (file, lines) in &mut changed {
            // A line with only brackets says nothing of its own.
            let count = files.0[*file].text.lines().count();
            lines.retain(|line| *line <= count && files.0[*file].line(*line).chars().any(|letter| letter.is_alphanumeric()));
        }
        Ok(Changed(changed))
    }

    /// The changed lines of a file between two, with both.
    pub fn lines(&self, file: usize, first: usize, last: usize) -> impl Iterator<Item = usize> + '_ {
        self.0.get(&file).into_iter().flat_map(move |lines| lines.range(first..=last)).copied()
    }
}

/// The lines that a part of a diff leaves, from `@@ -3,2 +4,5 @@`.
fn new_lines(line: &str) -> Option<std::ops::Range<usize>> {
    let after = line.strip_prefix("@@ -")?.split(' ').nth(1)?.strip_prefix('+')?;
    let (from, count) = after.split_once(',').unwrap_or((after, "1"));
    let (from, count) = (from.parse::<usize>().ok()?, count.parse::<usize>().ok()?);
    Some(from..from + count)
}
