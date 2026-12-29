//! `lidra test --watch`: runs a program's tests again whenever something it is made of
//! is saved.

use crate::{lidra, say, Stop};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Runs the tests, and again after each change, until the tool is stopped. The tests
/// known to pass are remembered, so only those that a change affects run.
// @spec TESTLIB-041
pub fn watch(path: &str, args: &[String]) -> ! {
    let args: Vec<String> = args.iter().filter(|arg| *arg != "--watch").cloned().collect();
    let folder = Path::new(path).with_file_name("");
    let folder = if folder.as_os_str().is_empty() { PathBuf::from(".") } else { folder };
    loop {
        // What is saved while the tests run is a change too.
        let before = files(&folder);
        if let Err(Stop::Problems(why) | Stop::Cannot(why)) = lidra(&args) {
            eprint!("{why}");
        }
        say("Watching for changes. Ctrl+C stops it.");
        let mut now = files(&folder);
        while now == before {
            std::thread::sleep(Duration::from_millis(150));
            now = files(&folder);
        }
        // An editor may save in several steps.
        std::thread::sleep(Duration::from_millis(50));
        let changed = now.iter().find(|(path, about)| before.get(*path) != Some(about)).or_else(|| before.iter().find(|(path, _)| !now.contains_key(*path)));
        if let Some((path, _)) = changed {
            say(&format!("\n{} changed", path.strip_prefix(&folder).unwrap_or(path).display()));
        }
    }
}

/// When each file of the program was changed, and its size. Hidden files and what a
/// package manager brings are not the program's.
fn files(folder: &Path) -> BTreeMap<PathBuf, (Option<SystemTime>, u64)> {
    let mut found = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let Ok(about) = entry.metadata() else { continue };
            if name.to_string_lossy().starts_with('.') || name == "node_modules" || found.len() > 20_000 {
                continue;
            }
            if about.is_dir() {
                folders.push(entry.path());
            } else {
                found.insert(entry.path(), (about.modified().ok(), about.len()));
            }
        }
    }
    found
}
