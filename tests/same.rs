//! What the samples print, which is the same on every system: docs/intent/systems.

mod common;
use common::*;
use std::fs;
use std::path::Path;

/// Compares what was printed with what is kept from Linux in `tests/same`.
/// `LIDRA_SAME=write` keeps it anew.
fn same(name: &str, printed: &str) {
    let kept = Path::new("tests/same").join(format!("{name}.txt"));
    if std::env::var("LIDRA_SAME").is_ok_and(|what| what == "write") {
        fs::create_dir_all("tests/same").unwrap();
        fs::write(&kept, printed).unwrap();
    }
    // Git may have given the kept file the line ends of Windows.
    let expected = fs::read_to_string(&kept).unwrap_or_default().replace("\r\n", "\n");
    let line = printed.split('\n').zip(expected.split('\n')).position(|(one, other)| one != other);
    assert!(printed == expected, "{name}, first at line {:?}:\n{printed}", line.map(|line| line + 1));
}

/// Checks a sample and runs what is given with it, and tells all that was printed.
fn told(name: &str, more: &[&[&str]]) -> String {
    let file = format!("{name}.lid");
    let folder = Folder::with(&file, fs::read_to_string(format!("examples/{file}")).unwrap());
    folder.write("a.txt", "the cat and the dog and the bird\nüber 👋\n");
    let mut told = String::new();
    for words in [&["check"][..]].iter().chain(more) {
        let ran = folder.lidra(&[&words[..1], &[&file], &words[1..]].concat());
        told += &format!("> {}\n{}{}ends with {}\n", words.join(" "), ran.out, ran.err, ran.code);
    }
    told
}

// @spec SYS-051
#[test]
fn programs_print_the_same_on_every_system() {
    let runs: [(&str, &[&[&str]]); 5] = [
        ("hello", &[&["run"], &["intent"]]),
        ("sums", &[&["run", "(2 + 3) * -4"], &["run", "10 / 3"], &["run", "1 / 0"], &["run", "2 +"]]),
        ("word_count", &[&["run", "a.txt"], &["run", "none.txt"], &["run"]]),
        ("numbered", &[&["run", "a.txt"], &["run", "none.txt"]]),
        ("stations", &[&["run"], &["cover"]]),
    ];
    for (name, more) in runs {
        same(name, &told(name, more));
    }
}

// @spec SYS-051
#[test]
fn screens_look_the_same_on_every_system() {
    for name in ["calculator", "calculator_screen", "catch", "journal", "pinboard", "rainfall", "reading_list", "todo", "todo_screen"] {
        same(name, &told(name, &[&["draw"], &["draw", "--columns", "40", "--rows", "12"]]));
    }
}

// @spec SYS-051
#[test]
fn the_other_samples_check_the_same_on_every_system() {
    for name in ["headlines", "invoices", "links"] {
        same(name, &told(name, &[&["intent"]]));
    }
}

// @spec SYS-020
#[test]
fn math_gives_the_same_bits_on_every_system() {
    let lines = "module Try \"Try something.\"\n\nfn main(terminal: system.Terminal) {\n  const some: List<Float> = [0.1, 0.5, 1.0, 2.5, 3.14159, 10.0, 123.456, 0.0000001, 98765.4321]\n  for n in some {\n    const all = [n.sin(), n.cos(), n.tan(), n.exp(), n.log(), n.sqrt(), Float.angle(up: n, across: 3)]\n    terminal.print(all.map(fn(it) { \"{it}\" }).join(\" \"))\n  }\n}\n";
    let folder = Folder::with("try.lid", lines);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    same("math", &ran.out);
}

// @spec SYS-021
#[test]
fn a_file_with_the_line_ends_of_windows_is_tidied() {
    let folder = Folder::with("hello.lid", HELLO.replace('\n', "\r\n"));
    let ran = folder.lidra(&["check", "hello.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(fs::read_to_string(folder.0.join("hello.lid")).unwrap(), HELLO);
}

// @spec SYS-022
#[test]
fn a_folder_lists_its_names_in_one_order() {
    let folder = Folder::with("try.lid", "module Try \"Try something.\"\n\nfn run(terminal: system.Terminal, files: system.Files) fails NoSuchFile, FileError {\n  terminal.print((try files.list(\"all\")).join(\" \"))\n}\n\nfn main(terminal: system.Terminal, files: system.Files) exits 1 {\n  match run(terminal, files) {\n    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    fs::create_dir(folder.0.join("all")).unwrap();
    for name in ["b", "a10", "Z", "a2", "é", "_", "a"] {
        folder.write(&format!("all/{name}"), "");
    }
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("Z _ a a10 a2 b é\n", ""));
}
