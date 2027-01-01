//! Runs the real `lidra` program on files in a folder of their own.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

pub const CALCULATOR: &str = include_str!("../../examples/calculator.lid");
/// Whether the tool has all that it builds programs with, so that nothing has to be installed.
pub const HOLDS_ALL: bool = option_env!("LIDRA_HOLDS").is_some();
pub const HELLO: &str = include_str!("../../examples/hello.lid");

/// What `try.lid` is built as.
pub const PROGRAM: &str = if cfg!(windows) { "try.exe" } else { "try" };

/// A goal and module for tests that only care about what follows them.
/// The first line after it is line 3.
pub const TOP: &str = "module Try \"Try something.\"\n\n";

pub struct Ran {
    pub code: i32,
    pub out: String,
    pub err: String,
}

pub struct Folder(pub PathBuf);

/// Makes a link to a file or a folder.
#[allow(dead_code)]
pub fn link(to: impl AsRef<std::path::Path>, at: impl AsRef<std::path::Path>) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, at).unwrap();
    // Windows follows no link that is written with /.
    #[cfg(windows)]
    let to = to.as_ref().to_string_lossy().replace('/', "\\");
    #[cfg(windows)]
    if at.as_ref().parent().unwrap().join(&to).is_dir() { std::os::windows::fs::symlink_dir(to, at) } else { std::os::windows::fs::symlink_file(to, at) }.unwrap();
}

impl Folder {
    pub fn new() -> Folder {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        loop {
            let name = format!("lidra-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                Ok(()) => return Folder(path),
                // Left by an earlier run, whose number this process got again.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("{}: {error}", path.display()),
            }
        }
    }

    pub fn with(name: &str, code: impl AsRef<[u8]>) -> Folder {
        let folder = Folder::new();
        folder.write(name, code);
        folder
    }

    pub fn write(&self, name: &str, code: impl AsRef<[u8]>) {
        fs::write(self.0.join(name), code).unwrap();
    }

    pub fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_lidra"));
        command.current_dir(&self.0).env("LIDRA_CACHE", env!("CARGO_TARGET_TMPDIR"));
        command
    }

    pub fn lidra(&self, args: &[&str]) -> Ran {
        ran(self.command().args(args))
    }

    /// What Lidra writes for `try.lid` before it is machine code: C, and with LLVM what the
    /// program does in LLVM's form.
    pub fn written(&self) -> String {
        let ran = ran(self.command().args(["build", "try.lid"]).env("LIDRA_KEEP", self.0.join("kept.ll")));
        assert_eq!((ran.code, ran.err.as_str()), (0, ""));
        fs::read_to_string(self.0.join("kept.ll")).unwrap()
    }

    /// What it writes for one function of `try.lid`.
    pub fn body(&self, name: &str) -> String {
        let written = self.written();
        let mut lines = written.lines().skip_while(|line| !(line.contains(&format!("f_Try_{name}(")) && line.ends_with('{')));
        lines.by_ref().take_while(|line| *line != "}").map(|line| format!("{line}\n")).collect()
    }

    /// Runs `lidra run` on the folder's one Lidra file, with these characters as its input.
    pub fn typed(&self, input: impl AsRef<[u8]>) -> Ran {
        self.write("typed.txt", input);
        let input = fs::File::open(self.0.join("typed.txt")).unwrap();
        let file = self.names().into_iter().find(|name| name.len() > 6 && name.ends_with(".lid")).unwrap();
        ran(self.command().args(["run", &file]).stdin(input))
    }

    pub fn names(&self) -> Vec<String> {
        names(&self.0)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn names(path: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        fs::read_dir(path).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

pub fn ran(command: &mut Command) -> Ran {
    let output = command.output().unwrap();
    Ran {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8(output.stdout).unwrap(),
        err: without_tools(&String::from_utf8(output.stderr).unwrap()),
    }
}

/// Leaves out that Lidra fetched a tool of its own, which only the first test to need it sees.
fn without_tools(err: &str) -> String {
    let of = |line: &&str| !["Fetching TypeScript, to ", "Fetching esbuild, to ", "Fetching Porffor, to "].iter().any(|tool| line.starts_with(tool));
    err.split_inclusive('\n').filter(of).collect()
}

/// Problems without the file's name, the position in the line and the line itself,
/// so that a test is about one thing: `3: what is wrong`, then its notes.
pub fn plain(problems: &str) -> String {
    let mut plain = String::new();
    let mut shown = 0;
    for line in problems.lines() {
        if shown > 0 {
            shown -= 1;
            continue;
        }
        let place = line.split_once(".lid:").and_then(|(_, rest)| rest.split_once(':'));
        let parts = place.and_then(|(number, rest)| rest.split_once(": ").map(|(column, what)| (number, column, what)));
        if let (false, Some((number, column, what))) = (line.starts_with(' '), parts) {
            assert!(column.parse::<usize>().is_ok(), "no position in {line:?}");
            plain += &format!("{number}: {what}\n");
            shown = 2;
        } else {
            plain += &format!("{line}\n");
        }
    }
    plain
}

/// The problems in code that follows `TOP`, one to a line, as `3: what is wrong`.
#[track_caller]
pub fn problems(code: &str) -> String {
    whole_file_problems(&format!("{TOP}{code}"))
}

/// The file's name for its module or app, as Lidra wants it.
pub fn name_of(code: &str) -> String {
    let line = code.trim_start_matches('\u{feff}').lines().find(|line| line.starts_with("module ") || line.starts_with("app "));
    let name = line.and_then(|line| line.split(' ').nth(1)).unwrap_or("Try");
    let mut file = String::new();
    for letter in name.chars() {
        if letter.is_ascii_uppercase() && !file.is_empty() {
            file.push('_');
        }
        file.push(letter.to_ascii_lowercase());
    }
    file + ".lid"
}

// `lidra intent` checks and tests a file as `lidra check` does, but never writes
// it in Lidra's layout, so the line numbers here stay as written.
fn checked(code: &str) -> Ran {
    let name = name_of(code);
    Folder::with(&name, code).lidra(&["intent", &name])
}

#[track_caller]
pub fn whole_file_problems(code: &str) -> String {
    let ran = checked(code);
    assert_eq!(ran.code, 1, "expected a problem in {code}\nbut got: {}{}", ran.out, ran.err);
    assert_eq!(ran.out, "");
    plain(&ran.err)
}

#[track_caller]
pub fn passes(code: &str) {
    whole_file_passes(&format!("{TOP}{code}"));
}

/// With LIDRA_WASM=1 the tests in it run as WebAssembly too, to see that both do the same.
#[track_caller]
pub fn whole_file_passes(code: &str) {
    let name = name_of(code);
    let folder = Folder::with(&name, code);
    let ran = folder.lidra(&["intent", &name]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{code}");
    if std::env::var_os("LIDRA_WASM").is_some() && code.contains("\ntest ") {
        let ran = folder.lidra(&["test", &name, "--wasm", "--all"]);
        assert!(ran.code == 0 && ran.out.contains("\nwasm: "), "{code}\n{}{}", ran.err, ran.out);
    }
}

/// With LIDRA_WASM=1, builds a program that has run here as WebAssembly too, runs that in
/// Node, and says that both do the same.
#[allow(dead_code)]
pub fn same_as_wasm(folder: &Folder, native: &Ran) {
    if std::env::var_os("LIDRA_WASM").is_none() {
        return;
    }
    let built = folder.lidra(&["build", "try.lid", "--wasm"]);
    if built.err.contains(" cannot be a part of a .wasm file") {
        return eprintln!("not as WebAssembly: {}", built.err);
    }
    assert_eq!(built.code, 0, "{}", built.err);
    folder.write("wasm_host.mjs", "import { WASI } from 'node:wasi';
import fs from 'node:fs';
const wasi = new WASI({ version: 'preview1', args: process.argv.slice(2), env: process.env, preopens: { '.': '.', '/': '/' }, returnOnExit: true });
const { instance } = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]), wasi.getImportObject());
process.exitCode = wasi.start(instance);
");
    let here = ran(Command::new("node").current_dir(&folder.0).args(["--no-warnings", "wasm_host.mjs", "try.wasm"]));
    assert_eq!((here.code, here.out.as_str(), here.err.as_str()), (native.code, native.out.as_str(), native.err.as_str()), "as WebAssembly, and then native");
}

/// Asserts that each of these holds, given this code.
#[track_caller]
pub fn holds(code: &str, conditions: &[&str]) {
    let tests: String = conditions.iter().map(|condition| format!("test {condition}\n")).collect();
    passes(&format!("{code}\n{tests}"));
}

/// Runs code that follows `TOP`, and gives back what it printed.
#[track_caller]
pub fn printed(code: &str) -> String {
    let ran = Folder::with("try.lid", format!("{TOP}{code}")).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{code}");
    ran.out
}

/// Asserts that this is one of the lines.
#[track_caller]
pub fn has(problems: &str, line: &str) {
    assert!(problems.lines().any(|found| found == line), "no line {line:?} in:\n{problems}");
}

/// An app for tests that need one. The first line after it is line 6.
pub const APP: &str = "\
app Try \"Try something.\"
  state total: Decimal = 0
  state note: Text = \"none\"


";

/// The problems in code that follows `APP`.
#[track_caller]
pub fn app_problems(code: &str) -> String {
    whole_file_problems(&format!("{APP}{code}"))
}

#[track_caller]
pub fn app_passes(code: &str) {
    whole_file_passes(&format!("{APP}{code}"));
}

pub const GOAL: &str = "  module Try: Try something.\n";

/// A `main` that runs `run` and ends with its error's words, for a `run` that lists these errors.
#[allow(dead_code)]
pub fn main_for(errors: &str) -> String {
    let errors = errors.replace(", ", " | ");
    format!("\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    {errors} as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}
