//! The way from a checked program to a built one: docs/intent/llvm.

mod common;

use common::*;
use std::fs;
use std::path::Path;

/// Every line of code in a folder that is not a remark, with where it stands.
fn code_in(folder: &Path, all: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            code_in(&path, all);
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let lines = text.lines().enumerate().filter(|(_, line)| !line.trim_start().starts_with("//"));
        all.extend(lines.map(|(at, line)| (format!("{}:{}", path.display(), at + 1), line.to_string())));
    }
}

/// The texts in quotes on a line.
fn quoted(line: &str) -> Vec<String> {
    let (mut found, mut open, mut skip) = (Vec::new(), None::<String>, false);
    let letters: Vec<char> = line.chars().collect();
    for (at, letter) in letters.iter().enumerate() {
        match &mut open {
            Some(text) if skip || *letter == '\\' => {
                skip = !skip;
                text.push(*letter);
            }
            Some(_) if *letter == '"' => found.extend(open.take()),
            Some(text) => text.push(*letter),
            None if *letter == '"' && letters.get(at.wrapping_sub(1)) != Some(&'\'') => open = Some(String::new()),
            None => {}
        }
    }
    found
}

// @spec LLVM-050
#[test]
fn the_steps_hold_no_c_and_know_no_output() {
    let mut code = Vec::new();
    code_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/compiler/steps"), &mut code);
    assert!(code.len() > 1000, "the steps are somewhere else");
    for (place, line) in &code {
        assert!(!line.contains("compiler::output"), "{place}: a step knows an output: {line}");
        assert!(!line.contains("crate::languages"), "{place}: a step knows a language's libraries: {line}");
        for text in quoted(line) {
            let c = [";", "->", " == ", "&&", "||", "(void", " *", "#define", "alloca", "getelementptr"].into_iter().find(|mark| text.contains(mark));
            assert_eq!(c, None, "{place}: a step holds code of an output: {text}");
        }
    }
}

// @spec LLVM-051
#[test]
fn only_an_output_knows_what_it_is() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let output = source.join("compiler").join("output").display().to_string();
    let mut code = Vec::new();
    code_in(&source, &mut code);
    let outside: Vec<_> = code.iter().filter(|(place, _)| !place.starts_with(&output)).collect();
    assert!(outside.len() > 10_000 && outside.len() < code.len(), "the outputs are somewhere else");
    for (place, line) in outside {
        // The tool only hands over to the LLVM inside it, which runs as a program of its own.
        let hands_over = line.contains("output::llvm::inside::");
        assert!(hands_over || !line.contains("output::llvm"), "{place}: code outside the outputs knows one of them: {line}");
        for text in quoted(line) {
            let llvm = ["getelementptr", "alloca", "define internal", "target triple"].into_iter().find(|mark| text.contains(mark));
            assert_eq!(llvm, None, "{place}: code outside the outputs writes LLVM's form: {text}");
        }
    }
}

// @spec LLVM-020
#[test]
#[cfg(unix)]
fn a_program_is_built_without_its_runtime() {
    use std::os::unix::fs::PermissionsExt;
    // A Clang that writes down what it is asked. It stays in one place, since another one gets
    // a runtime of its own.
    let tools = Path::new(env!("CARGO_TARGET_TMPDIR")).join("telling-clang");
    let clang = tools.join("clang");
    if !clang.exists() {
        fs::create_dir_all(&tools).unwrap();
        let begun = tools.join("begun");
        fs::write(&begun, "#!/bin/sh\necho \"$@\" >> \"$TOLD\"\nPATH=${PATH#*:} exec clang \"$@\"\n").unwrap();
        fs::set_permissions(&begun, fs::Permissions::from_mode(0o755)).unwrap();
        fs::rename(begun, &clang).unwrap();
    }
    let path = format!("{}:{}", tools.display(), std::env::var("PATH").unwrap());
    let folder = Folder::new();
    let told = |says: &str| {
        folder.write("try.lid", format!("{TOP}fn main(terminal: system.Terminal) {{ terminal.print(\"{says}\") }}\n"));
        folder.write("told.txt", "");
        let built = ran(folder.command().args(["build", "try.lid"]).env("PATH", &path).env("TOLD", folder.0.join("told.txt")));
        assert_eq!((built.code, built.err.as_str()), (0, ""));
        assert_eq!(ran(&mut std::process::Command::new(folder.0.join("try"))).out, format!("{says}\n"));
        fs::read_to_string(folder.0.join("told.txt")).unwrap()
    };
    told("one");
    let second = told("two");
    assert!(if HOLDS { second.is_empty() } else { second.contains("program.ll") }, "{second}");
    assert!(!second.contains("runtime.c") && !second.contains(".c "), "{second}");
}

/// Whether this tool was built with LLVM and its runtimes inside: `LIDRA_LLVM` and
/// `LIDRA_HOLDS`, as for a release.
const HOLDS: bool = option_env!("LIDRA_HOLDS").is_some();

/// Lidra on a machine that has nothing installed.
#[cfg(target_os = "linux")]
fn with_nothing(folder: &Folder, words: &[&str]) -> Ran {
    ran(folder.command().args(words).env("PATH", folder.0.join("no-tools")))
}

// @spec LLVM-001
#[test]
#[cfg(target_os = "linux")]
fn nothing_has_to_be_installed() {
    if !HOLDS {
        return;
    }
    let folder = Folder::with("try.lid", format!("{TOP}const big = 3 * 14\nfn half(of: Decimal) -> Decimal {{ of / 2 }}\ntest half(5) == 2.5\nfn main(terminal: system.Terminal) {{ terminal.print(\"{{big}} {{half(3)}}\") }}\n"));
    for words in [&["check", "try.lid"][..], &["test", "try.lid"], &["build", "try.lid"], &["build", "try.lid", "--wasm"]] {
        let ran = with_nothing(&folder, words);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{words:?}");
    }
    assert_eq!(with_nothing(&folder, &["run", "try.lid"]).out, "42 1.5\n");
    assert_eq!(ran(&mut std::process::Command::new(folder.0.join("try"))).out, "42 1.5\n");
}

// @spec LLVM-001, PY-016, PY-019
#[test]
#[cfg(target_os = "linux")]
fn lists_go_to_python_and_back_with_nothing_but_python_installed() {
    if !HOLDS {
        return;
    }
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    folder.write("tools.py", "def twice(all: list[float]) -> list[float]:\n    return [one * 2 for one in all]\n");
    folder.write("try.lid", format!("{TOP}import twice from python \"tools.py\"\n\nfn run(terminal: system.Terminal, files: system.Files) fails PythonError, FileError, NoSuchFile {{\n  var all: List<Float> = []\n  for at in 1 to 20000 {{ all = all.add(Float(at)) }}\n  const seen = try files.read_text(\"/proc/self/maps\")\n  const both = try twice(all)\n  terminal.print(\"{{both.count}} {{both.last() else 0}}\")\n  terminal.print(seen)\n}}\n\nfn main(terminal: system.Terminal, files: system.Files) exits 1 {{\n  match run(terminal, files) {{\n    PythonError | FileError | NoSuchFile as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    let bin = folder.0.join("only-python");
    fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink("/usr/bin/python3", bin.join("python3")).unwrap();
    let ran = ran(folder.command().args(["run", "try.lid"]).env("PATH", &bin));
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(ran.out.contains("\n20000 40000\n"), "{}", ran.out);
    assert!(ran.out.contains("lidra-lists"), "{}", ran.out);
}

// @spec LLVM-003
#[test]
#[cfg(target_os = "linux")]
fn a_fault_of_llvm_is_a_fault_in_lidra() {
    if !HOLDS {
        return;
    }
    let folder = Folder::with("try.lid", format!("{TOP}fn main(terminal: system.Terminal) {{ terminal.print(\"a\") }}\n"));
    let cache = folder.0.join("cache");
    let build = || ran(folder.command().args(["build", "try.lid"]).env("LIDRA_CACHE", &cache));
    assert_eq!(build().code, 0);
    for entry in fs::read_dir(cache.join("runtime/inside")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ending| ending == "o") {
            fs::write(path, "no machine code").unwrap();
        }
    }
    let ran = build();
    assert_eq!(ran.code, 2);
    assert!(ran.err.starts_with("Lidra could not build this. That is a fault in Lidra, not in your file.\n"), "{}", ran.err);
}

// @spec LLVM-002
#[test]
fn an_import_that_needs_clang_is_named() {
    let folder = Folder::with("try.lid", format!("{TOP}\nimport twice from c \"own.h\"\n\nfn run(terminal: system.Terminal) fails CError {{\n  terminal.print(\"{{try twice(n: 4)}}\")\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    CError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    folder.write("own.h", "int twice(int n);\n");
    folder.write("own.c", "int twice(int n) { return n * 2; }\n");
    let ran = ran(folder.command().args(["check", "try.lid"]).env("PATH", folder.0.join("no-tools")));
    assert_eq!(ran.code, 2);
    assert!(ran.err.contains("own.h needs Clang, and it is not installed\n  import twice from c \"own.h\"\n"), "{}", ran.err);
    assert!(ran.err.contains("\n  try: "), "{}", ran.err);
}

/// Whether these bytes hold this text.
fn holds(bytes: &[u8], text: &str) -> bool {
    bytes.windows(text.len()).any(|here| here == text.as_bytes())
}

// @spec LLVM-005
#[test]
fn nothing_names_a_folder_of_the_machine_that_built_the_tool() {
    let Some(llvm) = option_env!("LIDRA_LLVM").filter(|_| HOLDS) else { return };
    let folder = Folder::with("try.lid", format!("{TOP}fn main(terminal: system.Terminal) {{ terminal.print(\"hi\") }}\n"));
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    let built = folder.0.join(format!("try{}", std::env::consts::EXE_SUFFIX));
    for path in [Path::new(env!("CARGO_BIN_EXE_lidra")), &built] {
        let bytes = fs::read(path).unwrap();
        // A tool built for tests holds what a debugger shows of its own Rust.
        let own = [env!("CARGO_MANIFEST_DIR"), env!("CARGO_TARGET_TMPDIR").trim_end_matches("tmp")];
        let own = if cfg!(debug_assertions) && path != built { &[][..] } else { &own[..] };
        for named in [llvm].iter().chain(own) {
            for named in [named.replace('\\', "/"), named.replace('/', "\\")] {
                assert!(!holds(&bytes, &named), "{} names {named}", path.display());
            }
        }
    }
}

/// Values of each kind that a debugger shows, two of them texts.
#[cfg(target_os = "linux")]
const DOUBLED: &str = r#"
fn twice(n: Int, name: Text, price: Decimal, big: Bool) -> Int {
  const more = n * 2
  const sign = "{n}!"
  const words = "{name} has {sign}"
  if big and price > 1 {
    more + words.bytes.count
  } else {
    name.bytes.count
  }
}

fn main(terminal: system.Terminal) {
  const made = twice(n: 21, name: "Ann", price: 12.5, big: true)
  terminal.print("{made}")
}

test twice(n: 1, name: "Bo", price: 1.25, big: false) == 2
"#;

/// Goes on until each program has ended, and says what is at each stop in `twice`.
#[cfg(target_os = "linux")]
const LOOKS: &str = "python
import gdb
while True:
    if gdb.selected_thread() is None:
        live = [one.num for one in gdb.inferiors() if one.pid]
        if not live: break
        gdb.execute(f'inferior {live[0]}')
    elif gdb.selected_frame().name() == 'twice':
        for asked in ['bt 2', 'info args', 'info locals']: gdb.execute(asked)
    gdb.execute('continue')
end
";

/// What a debugger says of each stop at the `if` of [`DOUBLED`], in all that `words` start.
#[cfg(target_os = "linux")]
fn stopped(folder: &Folder, words: &[&str]) -> String {
    let code = fs::read_to_string(folder.0.join("try.lid")).unwrap();
    let line = 1 + code.lines().position(|line| line.contains("if big")).unwrap();
    let settings = ["debuginfod enabled off", "breakpoint pending on", "detach-on-fork off", "schedule-multiple on"];
    let settings: String = settings.iter().map(|one| format!("set {one}\n")).collect();
    folder.write("looks.gdb", format!("{settings}break try.lid:{line}\nrun\n{LOOKS}"));
    // Where one program starts just as another ends, GDB 15 now and then loses the news of the
    // start, and waits for good. Then it begins anew.
    for _ in 0..3 {
        // Tests that passed before it was stuck would not run again.
        let _ = fs::remove_dir_all(folder.0.join(".lidra"));
        let mut gdb = std::process::Command::new("timeout");
        gdb.args(["-k", "5", "60", "gdb", "-q", "-nx", "-batch", "-x", "looks.gdb", "--args"]).args(words);
        let ran = ran(gdb.current_dir(&folder.0).env("LIDRA_CACHE", env!("CARGO_TARGET_TMPDIR")));
        if ran.code != 124 {
            return ran.out + &ran.err;
        }
    }
    panic!("GDB was stuck three times");
}

#[cfg(target_os = "linux")]
#[track_caller]
fn shows(said: &str, wanted: &[&str]) {
    for wanted in wanted {
        assert!(said.contains(wanted), "wanted {wanted:?} in:\n{said}");
    }
}

// @spec LLVM-030, LLVM-031
#[cfg(target_os = "linux")]
#[test]
fn a_debugger_shows_lidra() {
    let folder = Folder::with("try.lid", format!("{TOP}{DOUBLED}"));
    let said = stopped(&folder, &[env!("CARGO_BIN_EXE_lidra"), "run", "try.lid"]);
    // First the tests, which run before the program.
    shows(&said, &["twice (n=1,", " at try.lid:", "name = \"Bo\"", "price = {digits = 125, power = -2, minus = false}", "big = false", "more = 2\n", "words = \"Bo has 1!\"", "sign = \"<used for the last time above>\""]);
    shows(&said, &["twice (n=21,", " in main (", "name = \"Ann\"", "big = true"]);
}

// @spec LLVM-032
#[cfg(target_os = "linux")]
#[test]
fn a_build_holds_what_a_debugger_shows_only_when_asked() {
    let folder = Folder::with("try.lid", format!("{TOP}{DOUBLED}"));
    for (given, holds) in [(&["build", "try.lid"][..], false), (&["build", "try.lid", "--debug"], true)] {
        let built = folder.lidra(given);
        assert_eq!((built.code, built.out.as_str()), (0, "Built try\n"));
        let said = stopped(&folder, &["./try"]);
        assert_eq!(said.contains("twice (n="), holds, "{said}");
        if holds {
            shows(&said, &["twice (n=21,", " in main (", "name = \"Ann\"", "more = 42", "words = \"Ann has 21!\""]);
        }
    }
}

/// A function that is given a value of each kind that holds others.
const SHELF: &str = r#"
type Size = Small | Large

type Shape =
  | Dot
  | Circle(radius: Decimal, name: Text)

type Item {
  name: Text
  price: Decimal
  sizes: List<Size>
}

type Name {
  whole: Text
}

fn look(items: List<Item>, stock: Map<Text, Int>, shape: Shape, note: Option<Text>, seen: Set<Int>, by: Name, small: Float32, shapes: List<Shape>) -> Int {
  const cups = items.count + stock.count + seen.count
  const words = note else by.whole
  const said = "{words} {small}"
  cups + shapes.count + said.bytes.count + (if shape is Dot { 0 } else { 1 })
}

fn main(terminal: system.Terminal, settings: system.Settings) {
  const tea = Item(name: "Tea", price: 2.5, sizes: [Small, Large])
  const made = look(items: [tea, Item(name: "Cup \"A\"", price: 10, sizes: [])], stock: ["Tea": 3, "Cup": 0], shape: Circle(radius: 1.5, name: "big"), note: Some("hi"), seen: Set([4, 5]), by: Name("Ann"), small: 0.1, shapes: [Dot])
  const by = settings.words.join(", ")
  terminal.print("{made} for {by}")
}
"#;

/// The debuggers that a system's own installer brings.
#[cfg(any(target_os = "linux", windows))]
const DEBUGGERS: &[&str] = if cfg!(windows) { &["lldb"] } else { &["gdb", "lldb"] };

// @spec LLVM-033, LLVM-034
#[cfg(any(target_os = "linux", windows))]
#[test]
fn a_debugger_writes_values_as_lidra_does() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let folder = Folder::with("try.lid", format!("{TOP}{SHELF}"));
    let code = fs::read_to_string(folder.0.join("try.lid")).unwrap();
    let line = 1 + code.lines().position(|line| line.contains("const cups")).unwrap();
    for debugger in DEBUGGERS {
        let mut lidra = Command::new(env!("CARGO_BIN_EXE_lidra"));
        lidra.args(["debug", "try.lid", "two", "words"]).current_dir(&folder.0);
        lidra.env("LIDRA_CACHE", env!("CARGO_TARGET_TMPDIR")).env("LIDRA_DEBUGGER", debugger);
        let mut started = lidra.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        write!(started.stdin.take().unwrap(), "b try.lid:{line}\nrun\nbt\nc\n").unwrap();
        let ended = started.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&ended.stdout) + String::from_utf8_lossy(&ended.stderr);
        // GDB breaks long lines between two values.
        let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
        for wanted in [
            r#"items=[Item(name: "Tea", price: 2.5, sizes: [Small, Large]), Item(name: "Cup \"A\"", price: 10, sizes: [])]"#,
            r#"stock=["Tea": 3, "Cup": 0]"#,
            r#"shape=Circle(radius: 1.5, name: "big")"#,
            r#"note=Some("hi")"#,
            "seen=Set([4, 5])",
            r#"by=Name("Ann")"#,
            "small=0.1",
            "shapes=[Dot]",
            &format!("at try.lid:{line}"),
            "for two, words",
        ] {
            assert!(said.contains(wanted), "{debugger}: wanted {wanted} in:\n{said}");
        }
    }
}

// @spec LLVM-034
#[test]
fn a_debugger_that_is_missing_is_named() {
    let folder = Folder::with("try.lid", format!("{TOP}fn main(terminal: system.Terminal) {{ terminal.print(\"hi\") }}\n"));
    let mut lidra = std::process::Command::new(env!("CARGO_BIN_EXE_lidra"));
    let said = ran(lidra.args(["debug", "try.lid"]).current_dir(&folder.0).env("LIDRA_CACHE", env!("CARGO_TARGET_TMPDIR")).env("LIDRA_DEBUGGER", "no_debugger"));
    assert_eq!((said.code, said.out.as_str()), (2, ""));
    assert!(said.err.contains("no_debugger, which is not installed.\n  try: "), "{}", said.err);
}
