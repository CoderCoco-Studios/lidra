//! The agent kit: the guide, and what `lidra guide` finds.

mod common;
use common::*;
use std::fs;

fn asked(words: &[&str]) -> Ran {
    let folder = Folder::new();
    ran(folder.command().arg("guide").args(words).env("PATH", ""))
}

/// What `lidra guide` prints for a word it knows.
#[track_caller]
fn found(word: &str) -> String {
    let ran = asked(&[word]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{word}");
    ran.out
}

// @spec KIT-001, KIT-002, KIT-004, KIT-005, KIT-006, KIT-007
#[test]
fn the_tool_prints_its_guide() {
    let ran = asked(&[]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(ran.out, fs::read_to_string("kit/guide.md").unwrap());
    assert!(ran.out.len() <= 7000, "{} bytes", ran.out.len());
    assert_eq!(found("screens"), fs::read_to_string("kit/screens.md").unwrap());
    assert_eq!(found("tests"), fs::read_to_string("kit/tests.md").unwrap());
    assert_eq!(found("libraries"), fs::read_to_string("kit/libraries.md").unwrap());
    assert_eq!(found("packages"), fs::read_to_string("kit/packages.md").unwrap());
}

// @spec KIT-003
#[test]
fn the_programs_in_the_guide_work() {
    let mut names = vec![];
    for page in ["kit/guide.md", "kit/screens.md", "kit/libraries.md"] {
        let page = fs::read_to_string(page).unwrap();
        for code in page.split("```\n").skip(1).step_by(2) {
            let folder = Folder::with("try.lid", code);
            if code.contains(" from js ") {
                folder.write("project.lid", "project Names\n  needs node 22.0\n");
            }
            let name = code.lines().find_map(|line| line.strip_prefix("module ").or(line.strip_prefix("app "))).unwrap();
            let name = name.split(' ').next().unwrap();
            let file = format!("{}.lid", name.chars().enumerate().map(|(at, letter)| match letter {
                'A'..='Z' if at > 0 => format!("_{}", letter.to_ascii_lowercase()),
                _ => letter.to_ascii_lowercase().to_string(),
            }).collect::<String>());
            fs::rename(folder.0.join("try.lid"), folder.0.join(&file)).unwrap();
            let checked = folder.lidra(&["check", &file]);
            assert_eq!((checked.code, checked.err.as_str()), (0, ""), "{name}");
            assert_eq!(fs::read_to_string(folder.0.join(&file)).unwrap(), code, "{name} is not in Lidra's layout");
            assert_eq!(folder.lidra(&["test", &file]).code, 0, "{name}");
            names.push(name.to_string());
        }
    }
    assert_eq!(names, ["LateFees", "Piggy", "Shopping", "Names"]);
}

// @spec KIT-003
#[test]
fn the_tests_in_the_guide_work_and_notice_what_breaks() {
    let page = fs::read_to_string("kit/tests.md").unwrap();
    let codes: Vec<&str> = page.split("```\n").skip(1).step_by(2).collect();
    let folder = Folder::with("kettle.lid", codes[0]);
    folder.write("kettle.tests.lid", codes[1]);
    let checked = folder.lidra(&["check", "kettle.lid"]);
    assert_eq!((checked.code, checked.err.as_str()), (0, ""));
    assert!(!checked.out.contains("in Lidra's layout"), "{}", checked.out);
    assert_eq!(folder.lidra(&["test", "kettle.lid"]).code, 0);
    let broken = folder.lidra(&["cover", "kettle.lid", "--break"]);
    assert!(broken.out.contains("The tests noticed 1."), "{}", broken.out);
}

// @spec KIT-010
#[test]
fn a_type_is_shown_with_all_it_can_do() {
    let set = found("Set");
    assert!(set.starts_with("export type Set<T: Equal>\n  .count -> Int\n  .is_empty() -> Bool\n  .contains(item: T) -> Bool\n"), "{set}");
    let list = found("List");
    assert!(list.contains("\n  .sorted_by<K: Ordered, E>(key: fn(T) -> K fails E, largest_first: Bool = false, stable: Bool = true) -> List<T> fails E\n"), "{list}");
    // One that works for every kind of item is the one to show, and otherwise its kind is named.
    assert!(list.contains("\n  .largest<T: Ordered>() -> Option<T>\n") && !list.contains("Option<Float>"), "{list}");
    assert!(list.contains("\n  List<Int>.sum() -> Int\n") && list.matches(".sum()").count() == 1, "{list}");
    let date = found("Date");
    assert!(date.starts_with("export type Date {\n  year: Int\n"), "{date}");
    assert!(date.contains("\n  Date.read(text: Text, as: Text = \"\") -> Date fails NotADate\n"), "{date}");
    let files = found("Files");
    assert!(files.contains("\n  system.Files.mock(files: Map<Text, Text> = [:], full: Bool = false) -> system.Files\n"), "{files}");
    assert!(files.contains("\n  .read_text(name: Text) -> Text fails NoSuchFile, FileError\n"), "{files}");
    // The basic types are Lidra's own, and declared nowhere.
    let text = found("Text");
    assert!(text.starts_with("type Text\n  .characters -> List<Text>\n"), "{text}");
    for shown in [set, list, date, files, text] {
        assert!(!shown.contains("native") && !shown.contains("self"), "{shown}");
    }
}

// @spec KIT-011
#[test]
fn a_name_is_shown_as_declared() {
    let button = found("Button");
    assert!(button.starts_with("export view Button(label: Text, press: Action, tone: Tone = Plain, "), "{button}");
    assert!(button.ends_with("look: List<Trait> = [])\n"), "{button}");
    assert_eq!(found("NoSuchFile"), "export error NoSuchFile(name: Text) \"There is no file called {name}.\"\n");
    assert_eq!(found("most"), "export fn most<T: Ordered>(a: T, b: T) -> T\n");
    let step = found("Step");
    assert!(step.starts_with("export type Step =\n  Press(label: Text)\n") && step.ends_with("  | Wait(time: Duration)\n  | SetAside\n"), "{step}");
}

// @spec KIT-012
#[test]
fn an_example_is_shown_whole() {
    for name in names(std::path::Path::new("examples")) {
        let Some(word) = name.strip_suffix(".lid") else { continue };
        assert_eq!(found(word), fs::read_to_string(format!("examples/{name}")).unwrap());
    }
}

// @spec KIT-013, KIT-014
#[test]
fn a_word_that_is_not_there_gets_the_closest() {
    let ran = asked(&["Buton"]);
    assert_eq!((ran.code, ran.out.as_str()), (2, ""));
    assert!(ran.err.starts_with("Lidra has nothing called Buton.\n  try: lidra guide Button\n"), "{}", ran.err);
    for word in ["Memo", "read_int", "files_read", "native", ""] {
        let ran = asked(&[word]);
        assert_eq!((ran.code, ran.out.as_str()), (2, ""), "{word}");
        assert!(ran.err.contains("Types: ") && ran.err.contains("List") && ran.err.contains("Examples: ") && ran.err.contains("word_count"), "{}", ran.err);
        assert!(!ran.err.contains("Memo ") && !ran.err.contains("Crew"), "{}", ran.err);
    }
}

// @spec KIT-015, KIT-016
#[test]
fn a_word_of_the_language_or_one_function_can_be_looked_up() {
    let map = found("map_together");
    assert!(map.contains("List<T>.map_together<R, E>(do: fn(T) -> R fails E"), "{map}");
    assert!(map.contains("order"), "{map}");
    assert_eq!(found("List.map_together"), map);
    let contains = found("contains");
    assert!(contains.contains("Text.contains(part: Text) -> Bool\n") && contains.contains("Set<T>.contains(item: T) -> Bool\n"), "{contains}");
    // What Lidra itself makes stands with the type.
    for (word, part) in [
        ("Int", "Int(text: Text) -> Int fails NotANumber"),
        ("Decimal", "Decimal(text: Text) -> Decimal fails NotANumber"),
        ("Duration", "5.seconds"),
        ("Locked", "Locked(start: "),
        ("Queue", "Queue(limit: "),
        ("Terminal", ".run(read, show"),
        ("Screen", ".run("),
        ("words", "split"),
    ] {
        assert!(found(word).contains(part), "{word}: {}", found(word));
    }
    // Every word of the language is there.
    let lex = fs::read_to_string("src/compiler/ast/lex.rs").unwrap();
    let words = lex.split("\"goal\", \"rule\"").nth(1).unwrap().split(']').next().unwrap();
    let words: Vec<&str> = words.split('"').skip(1).step_by(2).collect();
    assert!(words.len() > 25, "{words:?}");
    // `native` is one only in the library.
    for word in words.into_iter().filter(|word| *word != "native") {
        let shown = found(word);
        assert!(shown.contains(word), "{word}: {shown}");
    }
}
