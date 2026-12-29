//! Remembers which tests passed, in a `.lidra` folder beside the file. The
//! folder only saves time: without it, every test runs.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Memory {
    file: PathBuf,
    passed: BTreeSet<String>,
}

impl Memory {
    // @spec TOOL-034
    pub fn of(lidra_file: &Path) -> Memory {
        let name = lidra_file.file_stem().unwrap_or_default().to_string_lossy();
        let file = lidra_file.with_file_name(".lidra").join(format!("{name}.passed"));
        let passed = fs::read(&file).unwrap_or_default();
        let passed = String::from_utf8_lossy(&passed).lines().map(str::to_string).collect();
        Memory { file, passed }
    }

    pub fn holds(&self, fingerprint: &str) -> bool {
        self.passed.contains(fingerprint)
    }

    /// All that is remembered about a pass: each line that starts with its fingerprint.
    pub fn about<'m>(&'m self, fingerprint: &'m str) -> impl Iterator<Item = &'m String> {
        self.passed.range(fingerprint.to_string()..).take_while(move |line| line.starts_with(fingerprint))
    }

    /// Remembers these passes in place of the earlier ones.
    // @spec TOOL-030, TOOL-033, TOOL-034
    pub fn keep(&self, passed: BTreeSet<String>) {
        if passed == self.passed {
            return;
        }
        let lines: String = passed.iter().map(|fingerprint| format!("{fingerprint}\n")).collect();
        let _ = fs::create_dir_all(self.file.with_file_name(""));
        // Written beside and then renamed, so that nobody reads half a file.
        let half = self.file.with_extension(format!("{}.half", std::process::id()));
        if fs::write(&half, lines).and_then(|()| crate::shared::names::moved(&half, &self.file)).is_err() {
            let _ = fs::remove_file(&half);
        }
    }
}
