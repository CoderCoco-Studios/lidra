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
    loader(&fs::canonicalize("/bin/sh").unwrap()).is_some_and(|loader| loader.contains("musl"))
}

// @spec LINUX-010, LINUX-011
#[test]
fn a_program_brings_its_c_library_along() {
    if !HOLDS_MUSL {
        return;
    }
    let code = format!(
        "{TOP}fn main(terminal: Terminal, files: Files) fails FileError, NoSuchFile {{\n  const all = [1, 2, 3].map_together(fn(n) {{ n * 2 }})\n  try files.write_text(name: \"said.txt\", text: \"{{all.count}}\")\n  terminal.print(try files.read_text(\"said.txt\"))\n}}\n"
    );
    let folder = Folder::with("try.lid", code);
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!((built.code, built.err.as_str(), built.out.as_str()), (0, "", "Built try\n"));
    let program = folder.0.join("try");
    assert_eq!(loader(&program), None);
    assert_eq!(newest_glibc(&program), None);
    assert_eq!(ran(Command::new(&program).current_dir(&folder.0)).out, "3\n");
}

const REACHES: &str = "fn main(terminal: Terminal, net: Network) fails NetworkError {\n  terminal.print(try net.get(\"http://127.0.0.1:1/\"))\n}\n";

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

// @spec LINUX-022
#[test]
fn a_program_with_a_c_library_says_whose_c_library_it_needs() {
    let folder = Folder::new();
    folder.write("own.c", "int add(int a, int b) { return a + b; }\n");
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/own.c.c.types.lid", "typings for c \"own.c\"\n\nfn add(a: Int32, b: Int32) -> Int32\n");
    folder.write("try.lid", format!("{TOP}import add from c \"own.c\" for Try\n  unsafe \"It is tried.\"\n\nfn main(terminal: Terminal, net: Network) fails NetworkError, CError {{\n  terminal.print(\"{{try add(a: 2, b: 3)}}\")\n  terminal.print(try net.get(\"http://127.0.0.1:1/\"))\n}}\n"));
    let built = folder.lidra(&["build", "try.lid"]);
    let library = if has_musl() { "musl" } else { "glibc" };
    assert_eq!(built.code, 0, "{}", built.err);
    assert!(built.out.ends_with(&format!("It uses Network and a library of C, Rust or Go, so it runs on Linux with the {library} of this machine or a newer one.\n")), "{}", built.out);
}

// @spec LINUX-012
#[test]
fn running_and_building_decide_by_the_same_rule() {
    if !HOLDS_MUSL {
        return;
    }
    // A program is told the path of its own file, and copies itself before that is gone.
    let folder = Folder::with("try.lid", format!("{TOP}fn main(files: Files) fails FileError, NoSuchFile {{\n  try files.write_bytes(name: \"own\", bytes: files.read_bytes(\"/proc/self/exe\"))\n}}\n"));
    let run = folder.lidra(&["run", "try.lid"]);
    assert_eq!((run.code, run.err.as_str()), (0, ""));
    assert_eq!(loader(&folder.0.join("own")), None);
}

/// QEMU stands for a chip with no more than ARMv8.0, and for a system with other pages.
// @spec LINUX-014
#[cfg(target_arch = "aarch64")]
#[test]
fn an_old_chip_and_large_pages_run_a_program() {
    if !HOLDS_MUSL {
        return;
    }
    let code = format!(
        "{TOP}fn main(terminal: Terminal) {{\n  const all = [1, 2, 3].map_together(fn(n) {{\n    var made: List<Text> = []\n    for at in 1 to 200000 {{ made = made.add(\"{{at}} {{n}}\") }}\n    made.count\n  }})\n  terminal.print(\"{{all.count}}\")\n}}\n"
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
