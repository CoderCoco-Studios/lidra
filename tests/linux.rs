//! Static programs, and programs that take the system's C library: docs/intent/linux.
#![cfg(target_os = "linux")]

mod common;
use common::*;
use std::fs;
use std::path::Path;
use std::process::Command;

/// Whether the tool holds a runtime for static programs, as a release does.
const HOLDS_MUSL: bool = option_env!("LIDRA_HOLDS").is_some() && option_env!("LIDRA_MUSL").is_some();

/// The loader that a program asks for, if it is not static.
fn loader(program: &Path) -> Option<String> {
    let bytes = fs::read(program).unwrap();
    let number = |at: usize, size: usize| bytes[at..at + size].iter().rev().fold(0usize, |all, byte| all << 8 | usize::from(*byte));
    let at = (0..number(56, 2)).map(|part| number(32, 8) + part * number(54, 2)).find(|at| number(*at, 4) == 3)?;
    let path = &bytes[number(at + 8, 8)..];
    Some(String::from_utf8_lossy(path.split(|byte| *byte == 0).next().unwrap()).into_owned())
}

/// The newest glibc that a program asks for, as the number after `2.`.
fn newest_glibc(program: &Path) -> Option<u32> {
    let bytes = fs::read(program).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    text.split("GLIBC_2.").skip(1).filter_map(|rest| rest.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()).max()
}

fn has_musl() -> bool {
    let in_lib = || fs::read_dir("/lib").unwrap().flatten().any(|entry| entry.file_name().to_string_lossy().starts_with("ld-musl-"));
    // A static shell asks for none.
    loader(&fs::canonicalize("/bin/sh").unwrap()).map_or_else(in_lib, |loader| loader.contains("musl"))
}

// @spec LINUX-010, LINUX-011
#[test]
fn a_program_brings_its_c_library_along() {
    if !HOLDS_MUSL {
        return;
    }
    let code = format!(
        "{TOP}fn run(terminal: system.Terminal, files: system.Files) fails FileError, NoSuchFile {{\n  const all = [1, 2, 3].map_together(fn(n) {{ n * 2 }})\n  try files.write_text(name: \"said.txt\", text: \"{{all.count}}\")\n  terminal.print(try files.read_text(\"said.txt\"))\n}}\n\nfn main(terminal: system.Terminal, files: system.Files) exits 1 {{\n  match run(terminal, files) {{\n    FileError | NoSuchFile as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"
    );
    let folder = Folder::with("try.lid", code);
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!((built.code, built.err.as_str(), built.out.as_str()), (0, "", "Built try\n"));
    let program = folder.0.join("try");
    assert_eq!(loader(&program), None);
    assert_eq!(newest_glibc(&program), None);
    assert_eq!(ran(Command::new(&program).current_dir(&folder.0)).out, "3\n");
}

const REACHES: &str = "fn run(terminal: system.Terminal, net: system.Network) fails NetworkError {\n  terminal.print(try net.get(\"http://127.0.0.1:1/\"))\n}\n\nfn main(terminal: system.Terminal, net: system.Network) exits 1 {\n  match run(terminal, net) {\n    NetworkError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";

// @spec LINUX-020, LINUX-021, LINUX-022
#[test]
fn a_program_that_loads_a_library_of_the_system_takes_its_c_library_too() {
    if !HOLDS_MUSL {
        return;
    }
    let folder = Folder::with("try.lid", format!("{TOP}{REACHES}"));
    let built = folder.lidra(&["build", "try.lid"]);
    let library = if has_musl() { "musl 1.2" } else { "glibc 2.17" };
    assert_eq!((built.code, built.err.as_str()), (0, ""));
    assert_eq!(built.out, format!("Built try\nIt uses Network, so it runs on Linux with {library} or newer.\n"));
    let program = folder.0.join("try");
    let loader = loader(&program).unwrap();
    assert_eq!(loader.contains("musl"), has_musl(), "{loader}");
    assert!(newest_glibc(&program).is_none_or(|newest| newest <= 17));
}

// @spec LINUX-012
#[test]
fn running_and_building_decide_by_the_same_rule() {
    if !HOLDS_MUSL {
        return;
    }
    // A program is told the path of its own file, and copies itself before that is gone.
    let folder = Folder::with("try.lid", format!("{TOP}fn run(files: system.Files) fails FileError, NoSuchFile {{\n  try files.write_bytes(name: \"own\", bytes: files.read_bytes(\"/proc/self/exe\"))\n}}\n\nfn main(files: system.Files) exits 1 {{\n  match run(files) {{\n    FileError | NoSuchFile as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    let run = folder.lidra(&["run", "try.lid"]);
    assert_eq!((run.code, run.err.as_str()), (0, ""));
    assert_eq!(loader(&folder.0.join("own")), None);
}

/// QEMU stands for a chip with no more than ARMv8.0, and for a system with other pages.
// @spec LINUX-014
#[cfg(target_arch = "aarch64")]
#[test]
fn an_old_chip_and_large_pages_run_a_program() {
    // A static program is the same wherever it is built, and newer QEMUs, as on Alpine, stand
    // for no other pages.
    if !HOLDS_MUSL || has_musl() {
        return;
    }
    let code = format!(
        "{TOP}fn main(terminal: system.Terminal) {{\n  const all = [1, 2, 3].map_together(fn(n) {{\n    var made: List<Text> = []\n    for at in 1 to 200000 {{ made = made.add(\"{{at}} {{n}}\") }}\n    made.count\n  }})\n  terminal.print(\"{{all.count}}\")\n}}\n"
    );
    let folder = Folder::with("try.lid", code);
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!((built.code, built.err.as_str()), (0, ""));
    let program = folder.0.join("try");
    let usual = ran(&mut Command::new(&program));
    for pages in ["4096", "16384", "65536"] {
        let ran = ran(Command::new("qemu-aarch64-static").args(["-cpu", "cortex-a53", "-p", pages]).arg(&program));
        assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, usual.out.as_str(), ""), "pages of {pages}");
    }
}
