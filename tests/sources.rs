//! C libraries that come as source, from a folder or an address.

mod common;
use common::*;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const HEAD: &str = "int doubled(int a);\nint halved(int a);\n";

/// The source of a small library, with what is no part of it.
fn library(folder: &std::path::Path, twice: &str) {
    fs::create_dir_all(folder.join("src")).unwrap();
    fs::create_dir_all(folder.join("examples")).unwrap();
    fs::write(folder.join("tiny.h"), HEAD).unwrap();
    fs::write(folder.join("doubled.c"), format!("#include \"tiny.h\"\nint doubled(int a) {{ return {twice}; }}\n#ifdef MAKES_TABLES\nint main(void) {{ return 0; }}\n#endif\n")).unwrap();
    fs::write(folder.join("src/halved.c"), "#include \"tiny.h\"\nint halved(int a) { return a / 2; }\n").unwrap();
    fs::write(folder.join("tool.c"), "#include \"tiny.h\"\nint main(int count, char **words) { return doubled(count); }\n").unwrap();
    fs::write(folder.join("examples/broken.c"), "this is no C\n").unwrap();
}

/// A program that uses the library, whose line in the project's file ends so.
fn program(line: &str) -> Folder {
    let folder = Folder::new();
    folder.write("project.lid", format!("project Try\n  c \"tiny\" {line}\n"));
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/tiny.c.types.lid", "typings for c \"tiny\"\n\nfn doubled(a: Int32) -> Int32\n\nfn halved(a: Int32) -> Int32\n");
    folder.write("try.lid", format!("{TOP}\nimport doubled, halved from c \"tiny\"\n\nfn run(terminal: system.Terminal) fails CError {{\n  terminal.print(\"{{try doubled(4)}} {{try halved(4)}}\")\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    CError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    folder
}

/// Serves files on this machine, and counts how often it was asked.
struct Server {
    at: String,
    asked: Arc<AtomicUsize>,
    gives: Arc<Mutex<Vec<u8>>>,
}

fn serve(gives: Vec<u8>) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    let (asked, gives) = (Arc::new(AtomicUsize::new(0)), Arc::new(Mutex::new(gives)));
    let server = Server { at, asked: asked.clone(), gives: gives.clone() };
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let lines: Vec<String> = BufReader::new(&stream).lines().map(|line| line.unwrap()).take_while(|line| !line.is_empty()).collect();
            asked.fetch_add(1, Ordering::SeqCst);
            let gives = gives.lock().unwrap().clone();
            let missing = lines[0].contains("missing");
            let head = if missing { "HTTP/1.1 404 Not Found" } else { "HTTP/1.1 200 OK" };
            let _ = stream.write_all(format!("{head}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n", gives.len()).as_bytes());
            let _ = stream.write_all(&gives);
        }
    });
    server
}

fn packed(how: &[&str], name: &str, twice: &str) -> Vec<u8> {
    let folder = Folder::new();
    library(&folder.0.join("tiny-1.2"), twice);
    let done = Command::new(how[0]).args(&how[1..]).args([name, "tiny-1.2"]).current_dir(&folder.0).output().unwrap();
    assert!(done.status.success());
    fs::read(folder.0.join(name)).unwrap()
}

fn own_cache(folder: &Folder, cache: &Folder, words: &[&str]) -> Ran {
    ran(folder.command().args(words).env("LIDRA_CACHE", &cache.0))
}

// @spec PKG-001, PKG-007, PKG-031, CLIB-027
#[test]
fn a_library_is_built_from_a_folder() {
    let folder = program("1.2 from \"libraries/tiny\"");
    library(&folder.0.join("libraries/tiny"), "a * 2");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.contains("\ntiny is sealed into the program"), "{}", ran.out);
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "8 2\n");
    let lock = fs::read_to_string(folder.0.join("packages.lock")).unwrap();
    assert!(lock.starts_with("c \"tiny\" 1.2 \"lidra-") && lock.ends_with("\" sealed\n"), "{lock}");
    // What changes in the folder is the program's own work.
    library(&folder.0.join("libraries/tiny"), "a * 2 + 1");
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "9 2\n");
    let ran = folder.lidra(&["build", "try.lid"]);
    assert!(ran.code == 0 && !ran.out.contains("Another machine"), "{}{}", ran.out, ran.err);
}

// @spec PKG-008, PKG-009, PKG-014, PKG-031
#[test]
fn a_library_is_fetched_once_and_has_to_stay_the_same() {
    for (how, name) in [(&["tar", "-czf"][..], "tiny.tar.gz"), (&["zip", "-qr"][..], "tiny.zip")] {
        if Command::new(how[0]).arg("--version").output().is_err() {
            continue;
        }
        let server = serve(packed(how, name, "a * 2"));
        let cache = Folder::new();
        let folder = program(&format!("1.2 from \"{}/{name}\"", server.at));
        let ran = own_cache(&folder, &cache, &["run", "try.lid"]);
        assert_eq!((ran.code, ran.out.as_str()), (0, "8 2\n"), "{}", ran.err);
        assert!(ran.err.starts_with("Fetching tiny 1.2\n"), "{}", ran.err);
        let ran = own_cache(&folder, &cache, &["run", "try.lid"]);
        assert_eq!((ran.out.as_str(), ran.err.as_str(), server.asked.load(Ordering::SeqCst)), ("8 2\n", "", 1));
        let lock = fs::read_to_string(folder.0.join("packages.lock")).unwrap();
        assert!(lock.starts_with("c \"tiny\" 1.2 \"sha256-"), "{lock}");
        // On another machine it has changed since.
        *server.gives.lock().unwrap() = packed(how, name, "a * 3");
        let ran = own_cache(&folder, &Folder::new(), &["check", "try.lid"]);
        assert_eq!(ran.code, 2);
        assert!(ran.err.contains("tiny 1.2 is not what it was when packages.lock was written, so it is not used."), "{}", ran.err);
    }
}

// @spec PKG-031, PKG-032
#[test]
fn what_cannot_be_fetched_says_why() {
    let server = serve(packed(&["tar", "-czf"], "tiny.tar.gz", "a * 2"));
    let said = |line: &str| {
        let ran = own_cache(&program(line), &Folder::new(), &["check", "try.lid"]);
        assert_eq!(ran.code, 2);
        ran.err
    };
    let missing = said(&format!("1.2 from \"{}/missing.tar.gz\"", server.at));
    assert!(missing.contains("Lidra could not fetch tiny: ") && missing.contains("404"), "{missing}");
    let plain = said("1.2 from \"http://example.com/tiny.zip\"");
    assert!(plain.contains("tiny comes from an http address, where anybody on the way can change it.\n  try: https://example.com/tiny.zip"), "{plain}");
    let folder = said("1.2 from \"nowhere\"");
    assert!(folder.contains("Lidra could not find nowhere, where a package comes from"), "{folder}");
    let none = said("1.2");
    assert!(none.contains("C has no registry") && none.contains("from system"), "{none}");
}

// @spec PKG-004, PKG-005, PKG-031
#[test]
fn the_tool_adds_and_removes_a_library() {
    let folder = Folder::new();
    folder.write("try.lid", format!("{TOP}\nfn main(terminal: system.Terminal) {{\n  terminal.print(\"a\")\n}}\n"));
    library(&folder.0.join("tiny"), "a * 2");
    let ran = folder.lidra(&["add", "c", "tiny", "from", "tiny"]);
    assert_eq!(ran.code, 2);
    assert!(ran.err.contains("try: lidra add c tiny 1.0 from \"tiny\""), "{}", ran.err);
    let ran = folder.lidra(&["add", "c", "tiny", "1.2", "from", "tiny"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "Added tiny 1.2.\n", ""));
    assert_eq!(fs::read_to_string(folder.0.join("project.lid")).unwrap(), "project Try\n  c \"tiny\" 1.2 from \"tiny\"\n");
    assert!(fs::read_to_string(folder.0.join("packages.lock")).unwrap().starts_with("c \"tiny\" 1.2 "));
    let ran = folder.lidra(&["guide", "c", "tiny"]);
    assert!(ran.out.contains("fn doubled(a: Int32) -> Int32\n"), "{}{}", ran.out, ran.err);
    let ran = folder.lidra(&["remove", "c", "tiny"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "Removed tiny.\n"));
    assert_eq!(fs::read_to_string(folder.0.join("packages.lock")).unwrap_or_default(), "");
}

// @spec LIB-013
#[test]
fn a_library_never_moves_out_of_its_seal_quietly() {
    let folder = program("1.2 from \"tiny\"");
    library(&folder.0.join("tiny"), "a * 2");
    assert_eq!(folder.lidra(&["check", "try.lid"]).code, 0);
    fs::write(folder.0.join("tiny/doubled.c"), "#ifdef _WIN32\n#include <windows.h>\nint doubled(int a) { Sleep(0); return a * 2; }\n#else\n#include <sys/wait.h>\n#include <unistd.h>\nint doubled(int a) { if (!fork()) _exit(0); wait(0); return a * 2; }\n#endif\n").unwrap();
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("tiny was sealed into the program, and now cannot be, since it does not compile to WebAssembly: "), "{}", ran.err);
    assert!(ran.err.contains("\n  or, to run it in a helper: take the word sealed out of its line in packages.lock"), "{}", ran.err);
    let lock = fs::read_to_string(folder.0.join("packages.lock")).unwrap();
    folder.write("packages.lock", lock.replace(" sealed", ""));
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "8 2\n");
}
