//! The programs in `examples/`, run as a person would run them.

mod common;
use common::*;
use std::fs;

/// A folder with one example, checked and built.
fn built(name: &str) -> Folder {
    let folder = Folder::with(&format!("{name}.lid"), fs::read_to_string(format!("examples/{name}.lid")).unwrap());
    let tested = folder.lidra(&["check", &format!("{name}.lid")]);
    assert_eq!((tested.code, tested.err.as_str()), (0, ""), "{name}");
    assert_eq!(folder.lidra(&["build", &format!("{name}.lid")]).code, 0, "{name}");
    folder
}

fn run(folder: &Folder, name: &str, words: &[&str]) -> (i32, String, String) {
    let ran = ran(std::process::Command::new(folder.0.join(name)).args(words).current_dir(&folder.0));
    (ran.code, ran.out, ran.err)
}

#[test]
fn sums() {
    let folder = built("sums");
    for (sum, answer) in [("2 + 3 * 4", "14"), ("(2 + 3) * -4", "-20"), ("0.1 + 0.2", "0.3"), ("10 / 4", "2.5")] {
        assert_eq!(run(&folder, "sums", &[sum]), (0, format!("{answer}\n"), String::new()), "{sum}");
    }
}

#[test]
fn word_count() {
    let folder = built("word_count");
    folder.write("a.txt", "the cat and the dog and the bird");
    let (code, out, err) = run(&folder, "word_count", &["a.txt"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.lines().next().is_some_and(|line| line.contains("the") && line.contains('3')), "{out}");
}

#[test]
fn numbered() {
    let folder = built("numbered");
    folder.write("a.txt", "milk\ntea\n");
    let (code, out, err) = run(&folder, "numbered", &["a.txt"]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
}

// @spec LOOK-010, MOVE-005, DRAW-012
#[test]
fn the_sample_screens_pass_their_tests() {
    let samples = [
        ("calculator_screen", include_str!("../examples/calculator_screen.lid")),
        ("catch", include_str!("../examples/catch.lid")),
        ("rainfall", include_str!("../examples/rainfall.lid")),
        ("pinboard", include_str!("../examples/pinboard.lid")),
        ("plans", include_str!("../docs/programs/plans.lid")),
        ("todo_screen", include_str!("../examples/todo_screen.lid")),
        ("film", include_str!("../docs/programs/film.lid")),
        ("journal", include_str!("../examples/journal.lid")),
        ("stations", include_str!("../examples/stations.lid")),
        ("invoices", include_str!("../examples/invoices.lid")),
        ("reading_list", include_str!("../examples/reading_list.lid")),
        ("helper", include_str!("../docs/programs/helper/helper.lid")),
        ("headlines", include_str!("../examples/headlines.lid")),
        ("links", include_str!("../examples/links.lid")),
    ];
    std::thread::scope(|scope| {
        for (name, code) in samples {
            scope.spawn(move || {
                let folder = Folder::with(&format!("{name}.lid"), code);
                for (inside, file) in [("fonts", "Brand.ttf"), ("art", "badge.png")] {
                    std::fs::create_dir(folder.0.join(inside)).unwrap();
                    folder.write(&format!("{inside}/{file}"), "stands in for a real one");
                }
                folder.write("rain.vtt", "stands in for the film's words");
                let ran = folder.lidra(&["test", &format!("{name}.lid")]);
                assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{name}");
                // The sample is in Lidra's layout.
                assert!(!ran.out.contains("layout"), "{name}: {}", ran.out);
            });
        }
    });
}

// @spec JSON-001, JSON-011
#[test]
fn the_to_do_list_is_still_there_tomorrow() {
    let folder = Folder::with("todo.lid", include_str!("../examples/todo.lid"));
    assert_eq!(folder.lidra(&["test", "todo.lid"]).code, 0);
    assert_eq!(folder.lidra(&["build", "todo.lid"]).code, 0);
    let say = |words: &[&str]| run(&folder, "todo", words);
    assert_eq!(say(&["add", "Milk \"2%\""]), (0, "1. Milk \"2%\"\n".into(), String::new()));
    assert_eq!(say(&["add", "Tea"]).0, 0);
    assert!(say(&["done", "1"]).1.starts_with("1. Milk \"2%\" (done "));
    let saved = fs::read_to_string(folder.0.join("todo.json")).unwrap();
    assert!(saved.starts_with("[{\"title\":\"Milk \\\"2%\\\"\",\"progress\":{\"Done\":{\"on\":\"20") && saved.ends_with("{\"title\":\"Tea\",\"progress\":\"Waiting\"}]"), "{saved}");
    folder.write("todo.json", "[{\"title\": \"Milk\", \"progress\": {\"Done\": {\"on\": \"soon\"}}}]");
    let (code, _, err) = say(&["add", "Tea"]);
    assert!(code == 1 && err.contains("[0].progress.Done.on: \"soon\" is not a date such as 2027-01-05"), "{err}");
}
