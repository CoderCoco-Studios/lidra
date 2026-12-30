//! An app in a window of its own on Windows, by WebView2: docs/intent/window. The part
//! for Linux is in window.rs.
#![cfg(windows)]

mod common;
use common::*;
use std::io::{Read, Write};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const NOTES: &str = include_str!("window/notes.lid");
const FILM: &str = include_str!("window/film.lid");

/// The small program that does with a window what a person would.
fn person(words: &[&str]) -> String {
    let done = tried(words);
    assert!(done.status.success(), "person {words:?}: {}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8(done.stdout).unwrap().trim().replace('\r', "")
}
fn tried(words: &[&str]) -> Output {
    static MADE: OnceLock<Folder> = OnceLock::new();
    let folder = MADE.get_or_init(|| {
        let folder = Folder::with("person.c", include_str!("window/person.c"));
        let done = Command::new("clang").current_dir(&folder.0).args(["-municode", "-w", "-static", "person.c", "-o", "person.exe", "-luser32", "-lgdi32", "-liphlpapi", "-lws2_32"]).output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        folder
    });
    Command::new(folder.0.join("person.exe")).args(words).output().unwrap()
}

/// A person has one keyboard, so one test at a time shows its window.
fn alone() -> std::sync::MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|broken| broken.into_inner())
}

/// The app while it runs. Its window is found by its title, which says what the app holds.
struct App {
    runs: Child,
    window: String,
}

impl App {
    fn new(folder: &Folder) -> App {
        let runs = Command::new(folder.0.join(PROGRAM))
            .current_dir(&folder.0)
            .env("LOCALAPPDATA", &folder.0)
            .env_remove("LIDRA_ON")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        App { runs, window: String::new() }
    }
    fn titled(&mut self, title: &str) {
        self.window = person(&["window", title]);
    }
    fn does(&self, what: &str, with: &[&str]) -> String {
        person(&[&[what, &self.window], with].concat())
    }
    fn closes(mut self) -> Ran {
        self.does("close", &[]);
        let start = Instant::now();
        while self.runs.try_wait().unwrap().is_none() {
            assert!(start.elapsed() < Duration::from_secs(15), "the program goes on after its window was closed");
            std::thread::sleep(Duration::from_millis(20));
        }
        let mut ran = Ran { code: self.runs.wait().unwrap().code().unwrap_or(-1), out: String::new(), err: String::new() };
        self.runs.stdout.take().unwrap().read_to_string(&mut ran.out).unwrap();
        self.runs.stderr.take().unwrap().read_to_string(&mut ran.err).unwrap();
        ran
    }
}
impl Drop for App {
    fn drop(&mut self) {
        let _ = self.runs.kill();
    }
}

fn built(code: &str) -> Folder {
    let folder = Folder::with("try.lid", code);
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}{}", built.out, built.err);
    folder
}

/// Whoever uses this computer has other windows, which must not get what is typed here.
#[test]
fn nothing_is_typed_once_the_window_is_gone() {
    let _one = alone();
    let folder = built(NOTES);
    let mut app = App::new(&folder);
    app.titled("Empty");
    app.runs.kill().unwrap();
    app.runs.wait().unwrap();
    for with in [&["type", "stray"], &["key", "Enter"], &["mouse-back", ""]] {
        let done = tried(&[with[0], &app.window, with[1]]);
        assert_eq!((done.status.code(), String::from_utf8_lossy(&done.stderr).trim()), (Some(1), "another window is in front"), "{with:?}");
    }
}

/// The same while the words are on their way: they stop at the letter where another window comes.
#[test]
fn typing_stops_when_another_window_comes_to_the_front() {
    let _one = alone();
    let folder = built(NOTES);
    let mut app = App::new(&folder);
    app.titled("Empty");
    let theirs = built(&NOTES.replace("\"Empty\"", "\"Other\""));
    let words = "a".repeat(3000);
    let typed = std::thread::scope(|both| {
        let typing = both.spawn(|| tried(&["type", &app.window, &words]));
        std::thread::sleep(Duration::from_secs(1));
        assert!(!typing.is_finished(), "the words were typed before another window came");
        let mut other = App::new(&theirs);
        other.titled("Other");
        typing.join().unwrap()
    });
    assert_eq!((typed.status.code(), String::from_utf8_lossy(&typed.stderr).trim()), (Some(1), "another window is in front"));
}

// @spec WINDOW-005, WINDOW-010, WINDOW-020, WINDOW-021, WINDOW-023, WINDOW-024
#[test]
fn an_app_has_a_window_of_its_own() {
    let _one = alone();
    let folder = built(NOTES);
    let mut app = App::new(&folder);
    app.titled("Empty");
    assert_eq!(person(&["port", &app.runs.id().to_string()]), "", "a port is open");
    app.does("key", &["Tab"]);
    app.does("key", &["Tab"]);
    app.does("type", &["Milk ✓"]);
    app.does("key", &["Enter"]);
    app.titled("Kept 1");
    app.does("type", &["Eggs"]);
    app.does("key", &["Enter"]);
    app.titled("Kept 2");
    app.does("key", &["Back"]);
    app.titled("Empty");
    app.does("type", &["Bread"]);
    app.does("key", &["Enter"]);
    app.titled("Kept 1");
    app.does("mouse-back", &[]);
    app.titled("Empty");
    app.does("put", &["60", "40", "720", "520"]);
    let ran = app.closes();
    assert_eq!((ran.code, ran.out.as_str()), (0, "saved 1\nsaved 2\nsaved 0\nsaved 1\nsaved 0\nover\n"), "{}", ran.err);

    let mut again = App::new(&folder);
    again.titled("Empty");
    assert_eq!(again.does("place", &[]), "60 40 720 520");
    assert_eq!(again.closes().out, "over\n");
}

// @spec WINDOW-011, WINDOW-026
#[test]
fn a_window_shows_packed_files_and_only_the_addresses_allowed() {
    let _one = alone();
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = door.local_addr().unwrap().port().to_string();
    let asked = Arc::new(Mutex::new(vec![]));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for mut line in door.incoming().flatten() {
            let mut room = [0; 4000];
            let size = line.read(&mut room).unwrap_or(0);
            let first = String::from_utf8_lossy(&room[..size]).split(' ').nth(1).unwrap_or("").to_string();
            heard.lock().unwrap().push(first);
            let _ = line.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
    });
    let folder = Folder::with("try.lid", FILM.replace("PORT", &port));
    folder.write("film.webm", std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/page/film.webm")).unwrap());
    let made = folder.lidra(&["build", "try.lid"]);
    assert_eq!(made.code, 0, "{}{}", made.out, made.err);
    let mut app = App::new(&folder);
    app.titled("ready 3");
    for key in ["Tab", "Space", "Tab", "Paste"] {
        app.does("key", &[key]);
    }
    app.titled("a word");
    app.does("key", &["Tab"]);
    app.does("key", &["Space"]);
    app.titled("ended");
    app.closes();
    let asked = asked.lock().unwrap().iter().filter(|one| !one.is_empty()).cloned().collect::<Vec<_>>();
    assert_eq!(asked, ["/near.png"]);
}

// @spec WINDOW-025
#[test]
fn a_bug_that_ends_the_program_stays_in_the_window_until_it_is_closed() {
    let _one = alone();
    let folder = built(&NOTES.replace("Adder()\n    for", "Words(broken(0))\n    for").replace("fn main", "fn broken(n: Int) -> Text {\n  if n == 0 { bug \"zero is bad\" }\n  \"fine\"\n}\n\nfn main"));
    let mut app = App::new(&folder);
    app.titled("Try");
    std::thread::sleep(Duration::from_millis(1500));
    assert!(app.runs.try_wait().unwrap().is_none(), "the window went away by itself");
    let ran = app.closes();
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("zero is bad"), "{}", ran.err);
}

// @spec WINDOW-030, WINDOW-034
#[test]
fn an_app_that_names_no_place_opens_in_a_window() {
    let _one = alone();
    let folder = built(&NOTES.replace(" on window", ""));
    assert!(!folder.0.join("try_window").exists(), "the program is one file");
    let mut app = App::new(&folder);
    app.titled("Empty");
    let ran = app.closes();
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    assert!(!ran.out.contains("http://"), "{}", ran.out);
}

// @spec WINDOW-003, WINDOW-004
#[test]
fn with_no_web_view_the_app_opens_in_the_browser() {
    let folder = built(NOTES);
    let mut runs = Command::new(folder.0.join(PROGRAM)).current_dir(&folder.0).env("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", &folder.0).env("BROWSER", "none").env_remove("LIDRA_ON").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut said = std::io::BufRead::lines(std::io::BufReader::new(runs.stderr.take().unwrap()));
    let first = said.next().unwrap().unwrap();
    let _ = runs.kill();
    assert!(first.starts_with("This program shows its window through WebView2, which is not on this system, so it opens in the browser."), "{first}");
}
