//! Libraries whose types nobody wrote down: guesses, `Any`, and how both are settled.

mod common;
use common::*;
use std::fs;

const CODE: &str = r#"
export const shout = (text) => text.toUpperCase() + '!';
export const twice = (n) => n + n;
export const read = (text) => JSON.parse(text);
/** @returns {string} */
export const lie = () => [1];
export const label = (it) => typeof it === 'object' ? it.items.join('+') : 'plain ' + it;
class Box { items = ['a', 'b']; }
export const box = () => JSON.parse('0') || new Box();
const made = {};
for (const name of ['one', 'two']) made[name] = (it) => name + it;
export default made;
"#;

fn program(names: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs node 22.0\n  js \"no-types-here\" 1.0.0 from \"kit\"\n");
    fs::create_dir(folder.0.join("kit")).unwrap();
    folder.write("kit/package.json", r#"{"name":"no-types-here","version":"1.0.0","type":"module","exports":"./index.js"}"#);
    folder.write("kit/index.js", CODE);
    folder.write("kit/README.md", "# No types here\n\n`read(text)` gives what a JSON text holds.\n");
    folder.write("try.lid", format!("{TOP}\nimport {names} from js \"no-types-here\"\n\n{code}"));
    folder
}

fn main_of(fails: &str, lines: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("  {line}\n")).collect();
    format!("fn run(terminal: system.Terminal) fails {fails} {{\n{lines}}}\n{}", main_for(fails))
}

const FILE: &str = "typings/no-types-here.js.types.lid";

fn typings(folder: &Folder) -> String {
    let text = fs::read_to_string(folder.0.join(FILE)).unwrap_or_default();
    text.strip_prefix("typings for js \"no-types-here\"\n\n").unwrap_or(&text).to_string()
}

fn checked(folder: &Folder) -> Ran {
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}\n{}", ran.out, ran.err, typings(folder));
    ran
}

fn prints(folder: &Folder) -> String {
    checked(folder);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", typings(folder));
    ran.out
}

// @spec TYPING-003, TYPING-004, TYPING-005
#[test]
fn a_library_without_types_gets_guesses() {
    let folder = program("shout, read, one", &main_of("JSError", "terminal.print(try shout(\"a\"))\nconst _ = try read(\"1\")\nconst _ = try one(\"x\")"));
    assert_eq!(prints(&folder), "A!\n");
    assert_eq!(typings(&folder), "fn shout(text: Text) -> Text\n  guess\n\nfn read(text: Text) -> Any\n  guess\n\nfn one(value_1: Any) -> Any\n  guess\n");
}

// @spec TYPING-021, TYPING-022
#[test]
fn an_any_is_read_as_what_its_place_wants() {
    let code = "\
type Person {
  first_name: Text
  age: Option<Int>
}

fn run(terminal: system.Terminal) fails JSError, WrongKind {
  const person: Person = try Any.read(read(\"\\{\\\"firstName\\\":\\\"Zoë\\\",\\\"more\\\":1\\}\"))
  terminal.print(person.first_name)
  const none: Option<Int> = try Any.read(read(\"null\"))
  terminal.print(\"{none else 7}\")
  const kept = try box()
  terminal.print(try Any.read(label(kept)))
  const number = try read(\"[1, \\\"x\\\"]\")
  const all: List<Int> = match Any.read(number) {
    WrongKind => [9]
    it => it
  }
  terminal.print(\"{all.count}\")
  const sum: Int = try Any.read(number)
  terminal.print(\"{sum}\")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError | WrongKind as problem => system.exit(1, saying: problem.message)
  }
}
";
    let folder = program("read, box, label", code);
    checked(&folder);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "Zoë\n7\na+b\n1\n", "the top: a list is not a number\n"));
}

// @spec TYPING-020, TYPING-021
#[test]
fn an_any_can_do_nothing_else() {
    let problems = |code: &str| {
        let ran = program("read", code).lidra(&["check", "try.lid"]);
        assert_eq!(ran.code, 1, "{}", ran.out);
        ran.err
    };
    let said = problems(&main_of("JSError", "const it = try read(\"1\")\nterminal.print(it.name)"));
    assert!(said.contains("nobody knows yet what this Any is\n") && said.contains("  try: const name: Text = try Any.read(it)\n"), "{said}");
    let said = problems(&main_of("JSError", "const it = try read(\"1\")\nterminal.print(it)"));
    assert!(said.contains("  try: Any.read") || said.contains("try Any.read(it)"), "{said}");
    let said = problems("fn kept(it: Any) -> Text { \"a\" }\n\nconst last = 1\n");
    assert!(said.contains("Any stands only in typings files. Read the value with Any.read, and use the type that it has"), "{said}");
}

// @spec TYPING-010
#[test]
fn a_guess_never_stops_a_call() {
    let folder = program("shout", &main_of("JSError", "terminal.print(try shout(\"a\"))"));
    checked(&folder);
    fs::write(folder.0.join(FILE), "typings for js \"no-types-here\"\n\nfn shout(text: Int) -> Text\n  guess\n").unwrap();
    let ran = checked(&folder);
    assert_eq!(ran.err, format!("{FILE}:3:1: warning: shout's text was a guess, Int, and a call gives something else, so its line now says Any\n  fn shout(text: Int) -> Text\n  ^\n"));
    assert_eq!(typings(&folder), "fn shout(text: Any) -> Text\n  guess\n");
    assert_eq!(prints(&folder), "A!\n");
}

// @spec TYPING-011
#[test]
fn a_wrong_guess_says_that_it_was_one() {
    let folder = program("lie", &main_of("JSError", "terminal.print(try lie())"));
    checked(&folder);
    assert_eq!(typings(&folder), "fn lie() -> Text\n  guess\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (1, "lie: a list is not a text. The typings line is a guess.\n"));
    fs::write(folder.0.join(FILE), "typings for js \"no-types-here\"\n\nfn lie() -> Text\n  ai \"the README\"\n").unwrap();
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (1, "lie: a list is not a text. The typings line came from an AI.\n"));
}

// @spec TYPING-006
#[test]
fn a_better_source_takes_the_place_of_a_guess() {
    let folder = program("shout, twice", &main_of("JSError", "terminal.print(try shout(\"a\"))\nconst _ = try twice(2)"));
    checked(&folder);
    let text = fs::read_to_string(folder.0.join(FILE)).unwrap();
    fs::write(folder.0.join(FILE), text.replacen("guess", "ai \"the README\"", 1)).unwrap();
    folder.write("project.lid", "project Try\n  needs node 22.0\n  js \"no-types-here\" 1.1.0 from \"kit\"\n");
    folder.write("kit/package.json", r#"{"name":"no-types-here","version":"1.1.0","type":"module","exports":{"types":"./index.d.ts","default":"./index.js"}}"#);
    folder.write("kit/index.d.ts", "export function shout(text: string): string;\nexport function twice(n: number): number;\n");
    checked(&folder);
    assert_eq!(typings(&folder), "fn shout(text: Text) -> Text\n  ai \"the README\"\n\nfn twice(n: Int) -> Float\n");
}

// @spec TYPING-030, TYPING-031, TYPING-034
#[test]
fn the_tool_lists_what_is_unsure() {
    let code = "fn kind(text: Text) -> Int fails JSError, WrongKind { try Any.read(read(text)) }\n\ntest kind(\"12\") == 12\ntest kind(\"3\") == 3\n";
    let folder = program("read, shout", &format!("{code}\nfn loud() -> Text fails JSError {{ try shout(\"a\") }}\n"));
    checked(&folder);
    let ran = folder.lidra(&["typings"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "typings/no-types-here.js.types.lid: 2 lines are not sure\n  try: lidra typings js no-types-here\n"));
    let ran = folder.lidra(&["typings", "js", "no-types-here"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(ran.out.starts_with("typings/no-types-here.js.types.lid\n  fn read(text: Text) -> Any\n    guess\n    tests saw: Int, 2 times\n    code: "), "{}", ran.out);
    assert!(ran.out.contains("no-types-here/index.js:4\n    docs: ") && ran.out.contains("no-types-here/README.md:3\n"), "{}", ran.out);
    let said = folder.lidra(&["intent", "try.lid"]).out;
    assert!(said.contains("  js no-types-here 1.0.0 for Try\n    typings: 2 lines guessed, 1 gives Any\n"), "{said}");
}

// @spec TYPING-033
#[test]
fn the_guide_has_the_typings_agent() {
    let folder = Folder::new();
    let ran = folder.lidra(&["guide", "typings"]);
    assert_eq!((ran.code, ran.out), (0, fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/kit/typings-agent.md")).unwrap()));
}
