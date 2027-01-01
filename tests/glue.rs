//! Functions of the program that Go libraries run.

mod common;
use common::*;
use std::fs;

const LIST: &str = r##"// Package list works on lists with functions that it is given.
package list

import (
	"errors"
	"fmt"
	"strings"
	"sync"
)

var ErrLate = errors.New("it is late")

// Rename gives another name, or says why not.
type Rename func(name string) (string, error)

type Word struct{ text string }

func NewWord(text string) *Word            { return &Word{text} }
func (w *Word) Text() string               { return w.text }
func (w *Word) Each(do func(string))       { for _, letter := range w.text { do(string(letter)) } }

type Size struct{ Wide, High int }

func Joined(parts []string) string { return strings.Join(parts, "-") }
func Picked(all []string, keep func(string) bool) []string {
	made := []string{}
	for _, one := range all {
		if keep(one) {
			made = append(made, one)
		}
	}
	return made
}
func Renamed(all []string, by Rename) ([]string, error) {
	made := []string{}
	for _, one := range all {
		name, err := by(one)
		if err != nil {
			return nil, fmt.Errorf("renaming %s: %w", one, err)
		}
		made = append(made, name)
	}
	return made, nil
}
func Checked(all []string, check func(string) error) int {
	good := 0
	for _, one := range all {
		if check(one) == nil {
			good++
		}
	}
	return good
}
func First(words []*Word, less func(a, b *Word) bool) *Word {
	first := words[0]
	for _, one := range words[1:] {
		if less(one, first) {
			first = one
		}
	}
	return first
}
func Grown(of Size, by func(Size) Size) Size { return by(by(of)) }
func Swapped(of *Word, by func(*Word) *Word) string { return by(of).text }
func Aside(count int, do func(int) int) int {
	var all sync.WaitGroup
	made := make([]int, count)
	for at := range count {
		all.Go(func() { made[at] = do(at) })
	}
	all.Wait()
	whole := 0
	for _, one := range made {
		whole += one
	}
	return whole
}

var kept func(string) string

func Keep(it func(string) string)   { kept = it }
func UseKept(text string) string    { return kept(text) }
func Hidden(do func(int) int) (out int) {
	defer func() { recover() }()
	return do(1)
}

var lock sync.Mutex

func Locked(do func()) { lock.Lock(); defer lock.Unlock(); do() }
func Counted() int     { lock.Lock(); defer lock.Unlock(); return 1 }

func Visited(path string, visit func(path string, at *Word, err error) error) error {
	return visit(path, nil, ErrLate)
}

// Option changes how something is made.
type Option func(*Word)

func Loud() Option { return func(w *Word) { w.text += "!" } }
func Made(text string, how ...Option) string {
	word := &Word{text}
	for _, one := range how {
		one(word)
	}
	return word.text
}
func Changed(text string, how Option) string { return Made(text, how) }
func Nested(do func(func())) {}
"##;

const NETWORK: &str = "  access Network\n";
const UNSAFE: &str = "  unsafe \"It is tried.\"\n";
/// Sealed into the program, in a helper, and with nothing between.
const PLACES: [&str; 3] = ["", NETWORK, UNSAFE];

fn folder(names: &str, says: &str, code: &str) -> Folder {
    let folder = Folder::new();
    fs::create_dir_all(folder.0.join("list")).unwrap();
    folder.write("list/go.mod", "module example.com/list\n\ngo 1.25\n");
    folder.write("list/list.go", LIST);
    folder.write("project.lid", "project Try\n  go \"example.com/list\" 0.0.0 from \"list\"\n");
    folder.write("try.lid", format!("{TOP}\nimport {names} from go \"example.com/list\"\n{says}\n{code}"));
    folder
}

fn main_of(lines: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("  {line}\n")).collect();
    format!("fn run(terminal: system.Terminal) fails GoError {{\n{lines}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    GoError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

fn typings(folder: &Folder) -> String {
    fs::read_to_string(folder.0.join("typings/example.com-list.go.types.lid")).unwrap_or_default()
}

/// Checks and runs a program, and gives its folder and what it prints.
#[track_caller]
fn runs(names: &str, says: &str, code: &str) -> (Folder, String) {
    let folder = folder(names, says, code);
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{says}{}{}", checked.err, typings(&folder));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!(ran.code, 0, "{says}{}{}", ran.out, ran.err);
    same_as_wasm(&folder, &ran);
    (folder, ran.out)
}

// @spec GLUE-001, GLUE-003
#[test]
fn a_go_library_runs_a_function_of_the_program() {
    for says in PLACES {
        let (folder, out) = runs("picked, first, new_word, grown, ListSize, swapped", says, &main_of("\
const least = 1
const long = try picked(all: [\"a\", \"bcd\", \"ef\"], keep: fn(word) { word.characters.count > least })
terminal.print(long.join(\" \"))
const words = [try new_word(\"pear\"), try new_word(\"fig\"), try new_word(\"plum\")]
const best = try first(words: words, less: fn(a, b) { (try a.text()) < (try b.text()) })
terminal.print(try best.text())
try best.each(fn(letter) { terminal.print(letter) })
const size = try grown(of: ListSize(wide: 1, high: 2), by: fn(it) { ListSize(wide: it.wide * 2, high: it.high + 1) })
terminal.print(\"{size.wide} {size.high}\")
terminal.print(try swapped(of: best, by: fn(it) { try new_word(\"{try it.text()}s\") }))"));
        assert_eq!(out, "bcd ef\nfig\nf\ni\ng\n4 4\nfigs\n", "{says}");
        let typings = typings(&folder);
        for line in ["fn picked(all: List<Text>, keep: fn(Text) -> Bool) -> List<Text>", "fn first(words: List<Word>, less: fn(a: Word, b: Word) -> Bool) -> Word", "fn Word.each(do: fn(Text))", "fn grown(of: ListSize, by: fn(ListSize) -> ListSize) -> ListSize"] {
            assert!(typings.contains(line), "no {line} in {typings}");
        }
    }
}

const LATE: &str = "error TooLate(name: Text) \"{name} is too late.\"\n\n";

// @spec GLUE-006, GLUE-007
#[test]
fn an_error_that_the_library_lets_through_is_the_programs_own() {
    let code = format!("{LATE}fn rename(name: Text) -> Text fails TooLate {{\n  if name == \"b\" {{ fail TooLate(name) }}\n  \"{{name}}{{name}}\"\n}}\n\nfn all(names: List<Text>) -> Text {{\n  match renamed(all: names, by: rename) {{\n    made => made.join(\" \")\n    TooLate as it => \"own: {{it.message}}\"\n    GoError as it => \"go: {{it.message}}\"\n  }}\n}}\n\nfn main(terminal: system.Terminal) {{\n  terminal.print(all([\"a\", \"c\"]))\n  terminal.print(all([\"a\", \"b\", \"c\"]))\n  const good = match checked(all: [\"a\", \"b\", \"c\"], check: fn(name) {{ const _ = try rename(name) }}) {{\n    it => it\n    TooLate => 0\n    GoError => 0\n  }}\n  terminal.print(\"{{good}}\")\n  terminal.print(all([\"d\"]))\n}}\n");
    for says in PLACES {
        assert_eq!(runs("renamed, checked", says, &code).1, "aa cc\nown: b is too late.\n2\ndd\n", "{says}");
    }
}

// @spec GLUE-008
#[test]
fn an_error_that_the_library_has_no_room_for_stops_its_call() {
    let code = format!("{LATE}fn run(terminal: system.Terminal) fails GoError {{\n  const kept = try new_word(\"still here\")\n  match picked(all: [\"a\", \"b\", \"c\"], keep: fn(name) {{\n    terminal.print(name)\n    if name == \"b\" {{ fail TooLate(name) }}\n    true\n  }}) {{\n    made => terminal.print(\"made {{made.count}}\")\n    TooLate as it => terminal.print(it.message)\n  }}\n  match hidden(fn(it) {{ if it == 1 {{ fail TooLate(\"it\") }} else {{ it }} }}) {{\n    made => terminal.print(\"made {{made}}\")\n    TooLate as it => terminal.print(it.message)\n  }}\n  terminal.print(try kept.text())\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    GoError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n").replace("TooLate as it => terminal.print(it.message)\n", "TooLate as it => terminal.print(it.message)\n    GoError as it => terminal.print(\"go: {it.message}\")\n");
    for says in PLACES {
        assert_eq!(runs("picked, hidden, new_word", says, &code).1, "a\nb\nb is too late.\nit is too late.\nstill here\n", "{says}");
    }
}

// @spec GLUE-005
#[test]
fn a_library_that_asks_from_several_goroutines_waits_its_turn() {
    let code = main_of("\
var whole = 0
const made = try aside(count: 50, do: fn(at) { at * 2 })
whole += made
terminal.print(\"{whole}\")");
    for says in PLACES {
        assert_eq!(runs("aside", says, &code).1, "2450\n", "{says}");
    }
}

// @spec GLUE-004
#[test]
fn a_function_that_the_library_kept_runs_in_a_later_call() {
    let code = main_of("\
const end = \"!\"
try keep(fn(text) { \"{text}{end}\" })
terminal.print(try use_kept(\"now\"))
terminal.print(try use_kept(\"then\"))");
    for says in PLACES {
        assert_eq!(runs("keep, use_kept", says, &code).1, "now!\nthen!\n", "{says}");
    }
}

// @spec GLUE-010
#[test]
fn a_function_calls_the_same_library_and_gives_it_functions() {
    let code = main_of("\
const made = try picked(all: [\"ab\", \"cd\", \"xb\"], keep: fn(word) {
  const letters = try picked(all: word.characters, keep: fn(letter) { (try joined([letter, \"b\"])) == \"b-b\" })
  letters.count > 0
})
terminal.print(made.join(\" \"))");
    for says in PLACES {
        assert_eq!(runs("picked, joined", says, &code).1, "ab xb\n", "{says}");
    }
}

// @spec GLUE-013
#[test]
fn a_sealed_library_that_waits_for_itself_is_a_deadlock() {
    let code = "fn main(terminal: system.Terminal) {\n  match locked(fn() { const _ = try counted() }) {\n    GoError as it => terminal.print(it.name)\n  }\n  match counted() {\n    it => terminal.print(\"{it}\")\n    GoError as it => terminal.print(it.message)\n  }\n}\n";
    assert_eq!(runs("locked, counted", "", code).1, "Deadlock\n1\n");
}

// @spec GLUE-001
#[test]
fn a_nil_beside_an_error_ends_the_call_with_that_error() {
    let code = "fn main(terminal: system.Terminal) {\n  match visited(path: \"a\", visit: fn(path, at, _) { terminal.print(\"{path} {try at.text()}\") }) {\n    GoError as it => terminal.print(\"{it.name}: {it.message}\")\n  }\n}\n";
    assert_eq!(runs("visited", "", code).1, "ErrLate: it is late\n");
}

// @spec GLUE-001, GO-002
#[test]
fn an_option_that_the_package_makes_stays_in_it() {
    let (folder, out) = runs("changed, loud", "", &main_of("terminal.print(try changed(text: \"a\", how: loud()))"));
    assert_eq!(out, "a!\n");
    assert!(typings(&folder).contains("fn changed(text: Text, how: Option_) -> Text") || typings(&folder).contains("how: ListOption"), "{}", typings(&folder));
    // It stays there also where the program gives the package functions of its own.
    let (_, out) = runs("changed, loud, picked", "", &main_of("terminal.print(try changed(text: \"a\", how: loud()))\nterminal.print((try picked(all: [\"a\"], keep: fn(_) { true })).join(\"\"))"));
    assert_eq!(out, "a!\na\n");
    let said = self::folder("nested", "", &main_of("try nested(fn(_) { })")).lidra(&["check", "try.lid"]).err;
    assert!(said.contains("example.com/list's nested cannot be called directly: it takes a function that takes a function"), "{said}");
}

// @spec GLUE-018, GLUE-019, GLUE-020
#[test]
fn glue_is_written_only_for_what_the_program_calls() {
    let line = "Writing glue for example.com/list";
    let plain = folder("joined", "", &main_of("terminal.print(try joined([\"a\"]))"));
    let ran = plain.lidra(&["check", "try.lid"]);
    assert!(ran.code == 0 && !ran.err.contains("glue"), "{}", ran.err);
    // What stands here makes the library another one, so that its glue is new.
    let mine = folder("joined, picked", "", &main_of("terminal.print(try joined([\"a\"]))\nterminal.print((try picked(all: [\"a\"], keep: fn(_) { true })).join(\"\"))"));
    mine.write("list/more.go", format!("package list\n\nconst Print = {:?}\n", mine.0.display().to_string()));
    let ran = mine.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(ran.err.lines().any(|said| said == format!("{line}: picked")), "{}", ran.err);
    assert!(!mine.lidra(&["check", "try.lid"]).err.contains("glue"));
}

// @spec GLUE-021
#[test]
fn the_guide_lists_what_would_need_glue() {
    let folder = folder("joined", "", &main_of("terminal.print(try joined([\"a\"]))"));
    let said = folder.lidra(&["guide", "go", "example.com/list"]).out;
    has(&said, "fn picked(all: List<Text>, keep: fn(Text) -> Bool) -> List<Text>");
}

// @spec TEST-052, GLUE-001
#[test]
fn a_mock_runs_the_function_that_the_library_would() {
    let folder = folder("picked", NETWORK, "fn long(words: List<Text>) -> List<Text> fails GoError {\n  try picked(all: words, keep: fn(word) { word.characters.count > 1 })\n}\n\nfn run(terminal: system.Terminal) fails GoError { terminal.print((try long([\"ab\"])).join(\"\")) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    folder.write("try.tests.lid", "tests for Try\n\nmock Lists for go \"example.com/list\" {\n  action picked(all: List<Text>, keep: fn(Text) -> Bool) -> List<Text> { all.filter(fn(word) { keep(word) }).add(\"mock\") }\n}\n\ntest {\n  swap go \"example.com/list\" with Lists()\n  long([\"a\", \"bc\"]) == [\"bc\", \"mock\"]\n}\n");
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

/// A stop or a bug inside a function goes on only after the library's own call is over.
/// The limit leaves the library time to reach the function on a busy machine: a stop that
/// comes before that replaces the helper, and what it held is gone.
// @spec GLUE-008, GLUE-025
#[test]
fn a_bug_or_a_stop_inside_a_function_leaves_the_library_well() {
    let code = "fn wait(clock: system.Clock, all: List<Text>) -> List<Text> fails GoError {\n  try picked(all, keep: fn(_) {\n    clock.wait(60.seconds)\n    true\n  })\n}\n\nfn run(terminal: system.Terminal, clock: system.Clock) fails GoError {\n  const word = try new_word(\"still\")\n  match clock.within(limit: 4.seconds, do: fn() { try wait(clock, all: [\"a\"]) }) {\n    it => terminal.print(it.join(\"\"))\n    TooSlow => terminal.print(\"too slow\")\n    GoError as it => terminal.print(it.message)\n  }\n  terminal.print(try joined([word.text(), \"here\"]))\n  const _ = try picked(all: [\"a\"], keep: fn(_) { bug \"On purpose.\" })\n}\n\nfn main(terminal: system.Terminal, clock: system.Clock) exits 1 {\n  match run(terminal, clock) {\n    GoError as problem => system.exit(1, saying: problem.message)\n  }\n}\n".replace("picked(all, keep", "picked(all: all, keep");
    for says in PLACES {
        let folder = folder("picked, joined, new_word", says, &code);
        let checked = folder.lidra(&["check", "try.lid"]);
        assert_eq!(checked.code, 0, "{says}{}", checked.err);
        let ran = folder.lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.out.as_str()), (101, "too slow\nstill-here\n"), "{says}{}", ran.err);
        same_as_wasm(&folder, &ran);
        assert!(ran.err.contains("On purpose."), "{}", ran.err);
    }
}

/// Go lets go of a function only when it tidies up, so thousands may wait for that.
// @spec GLUE-004
#[test]
fn many_functions_do_not_slow_each_other_down() {
    let code = "fn run(terminal: system.Terminal) fails GoError {\n  var all = 0\n  for _ in 1 to 100_000 { all = all + (try picked(all: [\"a\", \"b\"], keep: fn(it) { it != \"a\" })).count }\n  terminal.print(\"{all}\")\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    GoError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    let folder = folder("picked", "", code);
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    let start = std::time::Instant::now();
    assert_eq!(ran(std::process::Command::new(folder.0.join("try")).current_dir(&folder.0)).out, "100000\n");
    assert!(start.elapsed().as_secs() < 40, "{:?}", start.elapsed());
}
