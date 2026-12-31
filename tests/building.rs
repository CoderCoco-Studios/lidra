//! What `lidra build` makes, as the project's file says: docs/intent/packages.

mod common;
use common::*;

/// An app that a phone, a page and this computer all take.
const APP: &str = "goal Try \"Try something.\"

app Try for Try on page, phone
  state total: Int = 0

view Front(now: Try) { Words(\"{now.total}\") }

fn main(screen: Screen) { screen.run(Front) }
";
const NAMED: &str = "  app \"com.example.try\" 1.0.0\n    name \"Try\"\n";
const HERE: &str = if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "mac" } else { "linux" };
const ELSEWHERE: [&str; 2] = if cfg!(windows) { ["linux", "mac"] } else if cfg!(target_os = "macos") { ["linux", "windows"] } else { ["mac", "windows"] };

/// A program with these lines in its project's file.
fn with(code: &str, name: &str, lines: &str) -> Folder {
    let folder = Folder::with("try.lid", code);
    folder.write("project.lid", format!("project {name}\n{lines}"));
    folder
}

/// A program for the terminal.
fn plain_program() -> String {
    HELLO.replace("module Hello ", "module Try ")
}

fn hello(builds: &str) -> Folder {
    with(&plain_program(), "Try", &format!("  builds {builds}\n"))
}

/// Builds with no Android SDK in reach.
fn build(folder: &Folder, flags: &[&str]) -> Ran {
    let mut command = folder.command();
    command.args(["build", "try.lid"]).args(flags).env_remove("ANDROID_HOME").env_remove("ANDROID_SDK_ROOT");
    ran(command.env("HOME", &folder.0).env("LOCALAPPDATA", &folder.0).env("LIDRA_ANDROID_KEY", folder.0.join("key.jks")))
}

/// What a build put beside the program.
fn made(folder: &Folder) -> Vec<String> {
    let had = ["try.lid", "project.lid", ".lidra"];
    let names = std::fs::read_dir(&folder.0).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<String> = names.filter(|name| !had.contains(&name.as_str())).collect();
    names.sort();
    names
}

fn check(folder: &Folder) -> Ran {
    folder.lidra(&["check", "try.lid"])
}

#[track_caller]
fn says(all: &str, words: &str) {
    assert!(all.contains(words), "no {words:?} in:\n{all}");
}

// @spec PKG-040
#[test]
fn everything_in_the_line_is_made() {
    let folder = hello("native, wasm");
    let ran = build(&folder, &[]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, format!("Built {PROGRAM}\nBuilt try.wasm\n").as_str(), ""));
    assert_eq!(made(&folder), [PROGRAM, "try.wasm"]);
    let shown = common::ran(&mut std::process::Command::new(folder.0.join(PROGRAM)));
    assert_eq!(shown.out, folder.lidra(&["run", "try.lid"]).out);
}

// @spec PKG-040
#[test]
fn a_page_and_a_program_are_made_from_one_app() {
    let folder = with(APP, "Try", "  builds page, native\n");
    let ran = build(&folder, &[]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(made(&folder), [PROGRAM, "try_page"]);
    let held = |folder: &Folder| std::fs::read(folder.0.join("try_page/program.wasm")).unwrap().len();
    assert!(folder.0.join("try_page/index.html").exists());
    // It is the page that the flag makes.
    let alone = with(APP, "Try", "");
    assert_eq!(build(&alone, &["--page"]).code, 0);
    assert_eq!(held(&folder), held(&alone));
}

// @spec PKG-040
#[test]
fn with_no_line_a_build_is_for_this_computer() {
    let none = Folder::with("try.lid", plain_program());
    assert_eq!(build(&none, &[]).out, format!("Built {PROGRAM}\n"));
    // Nor does the line of another program count.
    let other = with(&plain_program(), "Other", "  builds wasm\n");
    assert_eq!(build(&other, &[]).out, format!("Built {PROGRAM}\n"));
}

// @spec PKG-041, PKG-048
#[test]
fn a_flag_replaces_the_line() {
    let folder = hello("wasm");
    assert_eq!(build(&folder, &["--native"]).out, format!("Built {PROGRAM}\n"));
    assert_eq!(made(&folder), [PROGRAM]);
    let folder = hello("native");
    assert_eq!(build(&folder, &["--wasm"]).out, "Built try.wasm\n");
    assert_eq!(made(&folder), ["try.wasm"]);
    let folder = hello("wasm");
    assert_eq!(build(&folder, &["--debug"]).out, format!("Built {PROGRAM}\n"));
    assert_eq!(made(&folder), [PROGRAM]);
}

// @spec PKG-042
#[test]
fn nothing_is_written_unless_all_can_be_made() {
    let folder = with(APP, "Try", &format!("{NAMED}  builds native, page, android\n"));
    let ran = build(&folder, &[]);
    assert_eq!(ran.code, 2, "{}", ran.out);
    says(&ran.err, "What builds an app for Android is not on this machine.");
    assert_eq!((made(&folder), ran.out.as_str()), (vec![], ""));
    // What the program itself cannot be is known before anything is made.
    let folder = hello("native, page");
    let ran = build(&folder, &[]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    says(&ran.err, "a web page shows a Screen, and this program has none");
    assert_eq!(made(&folder), Vec::<String>::new());
}

// @spec PKG-043
#[test]
fn other_systems_are_left_to_be_built_there() {
    let folder = hello(&format!("{HERE}, {}", ELSEWHERE.join(", ")));
    let ran = build(&folder, &[]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(ran.out, format!("Built {PROGRAM}\nStill to be built: {} and {}. Run lidra build try.lid there.\n", ELSEWHERE[0], ELSEWHERE[1]));
    // What is no system's own is built on any.
    let folder = hello(&format!("{}, wasm", ELSEWHERE[0]));
    let ran = build(&folder, &[]);
    assert_eq!(ran.out, format!("Built try.wasm\nStill to be built: {}. Run lidra build try.lid there.\n", ELSEWHERE[0]));
}

// @spec PKG-044
#[test]
fn a_line_with_nothing_for_this_system_is_an_error() {
    let folder = hello(&ELSEWHERE.join(", "));
    let ran = build(&folder, &[]);
    assert_eq!((ran.code, ran.out.as_str()), (1, ""));
    assert_eq!(ran.err, format!("project.lid lists only {} and {}, and this is {HERE}, so there is nothing to build here.\n  try: lidra build try.lid --native\n", ELSEWHERE[0], ELSEWHERE[1]));
    assert_eq!(made(&folder), Vec::<String>::new());
}

// @spec PKG-045
#[test]
fn native_does_not_stand_beside_a_system() {
    for line in ["native, linux", "linux, native", "linux\n  builds native"] {
        let ran = check(&hello(line));
        assert_eq!(ran.code, 1, "{line}");
        says(&ran.err, "linux says more than native, so the line has only one of them");
    }
    let ran = check(&hello("phone"));
    says(&ran.err, "project.lid:2:10: expected native, linux, mac, windows, page, wasm or android, with commas between them, but found phone");
}

// @spec PKG-046
#[test]
fn a_program_for_android_is_checked_for_it() {
    let fine = check(&with(APP, "Try", &format!("{NAMED}  builds android\n")));
    assert_eq!((fine.code, fine.err.as_str()), (0, ""));
    let nameless = with(APP, "Try", "  builds android\n");
    for ran in [check(&nameless), build(&nameless, &[])] {
        assert_eq!(ran.code, 1, "{}", ran.out);
        says(&ran.err, "An app that is handed out needs an identity of its own");
        says(&ran.err, "app \"com.example.try\" 1.0.0");
    }
    let page = check(&with(&APP.replace("page, phone", "page"), "Try", &format!("{NAMED}  builds android\n")));
    assert_eq!(page.code, 1);
    says(&page.err, "this app does not say that it runs on a phone");
}

/// The words come in one order and on one line.
#[test]
fn the_check_puts_the_line_in_order() {
    let folder = with(APP, "Try", &format!("{NAMED}  builds android\n  builds page, native\n"));
    assert_eq!(check(&folder).code, 0);
    assert_eq!(std::fs::read_to_string(folder.0.join("project.lid")).unwrap(), format!("project Try\n{NAMED}  builds native, page, android\n"));
}
