//! Go libraries, called as they are.

mod common;
use common::*;
use std::fs;

const THING: &str = r##"// Package thing has something of everything.
package thing

import (
	"context"
	"errors"
	"fmt"
	"io"
	"iter"
	"os"
	"strconv"
	"strings"
	"time"
)

var ErrEmpty = errors.New("there is nothing")

// BadPart is an error with a type of its own.
type BadPart struct{ Part string }

func (b *BadPart) Error() string { return b.Part + " is no number" }

// Version is a version of something.
type Version struct {
	Major uint64
	minor uint64
}

func NewVersion(text string) (*Version, error) {
	if text == "" {
		return nil, fmt.Errorf("reading: %w", ErrEmpty)
	}
	major, minor, _ := strings.Cut(text, ".")
	made := &Version{}
	for part, to := range map[string]*uint64{major: &made.Major, minor: &made.minor} {
		number, err := strconv.ParseUint(part, 10, 64)
		if err != nil && part != "" {
			return nil, &BadPart{part}
		}
		*to = number
	}
	return made, nil
}
func (v *Version) Minor() uint64               { return v.minor }
func (v *Version) GreaterThan(o *Version) bool { return v.Major > o.Major || v.Major == o.Major && v.minor > o.minor }
func (v *Version) Grow(by uint64)              { v.Major += by }
func (v Version) String() string               { return fmt.Sprintf("%d.%d", v.Major, v.minor) }
func (v *Version) Each(do func(int))           { do(1) }

type Loud interface{ Shout(times int) string }

func (v *Version) Shout(times int) string { return strings.Repeat("V"+v.String(), times) }
func Louder(of Loud) string               { return of.Shout(2) + "!" }

func Chained(parts []string, change ...func(string) string) string {
	return strings.Join(parts, "-") + strconv.Itoa(len(change))
}

func FindVersion(among []*Version, major uint64) *Version {
	for _, one := range among {
		if one.Major == major {
			return one
		}
	}
	return nil
}

func Slugify(text string) string               { return strings.ReplaceAll(strings.ToLower(text), " ", "-") }
func ParseURL(text string) (host, path string) { host, path, _ = strings.Cut(text, "/"); return }
func Sizes(a uint8, b int16, c uint32, d int64, e float32, f float64, g int) float64 {
	return float64(a) + float64(b) + float64(c) + float64(d) + float64(e) + f + float64(g)
}
func Lookup(name string) (string, bool)       { return name + "!", name != "" }
func Reversed(of []byte) []byte               { made := []byte{}; for i := range of { made = append(made, of[len(of)-1-i]) }; return made }
func Counted(words []string) map[string]int32 { made := map[string]int32{}; for _, word := range words { made[word]++ }; return made }
func Odd(of map[int32]struct{}) map[int32]struct{} { for it := range of { if it%2 == 0 { delete(of, it) } }; return of }
func OrEmpty(text *string) string             { if text == nil { return "empty" }; return *text }
func Joined(with string, words ...string) string { return strings.Join(words, with) }
func Shown(format string, them ...any) string { return fmt.Sprintf(format, them...) }
func Anything(of string) any {
	switch of {
	case "map":
		return map[string]any{"a": 1, "b": []string{"x"}}
	case "none":
		return nil
	}
	return of
}
func Twice(of time.Duration) time.Duration { return of * 2 }
func DayAfter(of time.Time) time.Time      { return of.AddDate(0, 0, 1) }
func Digest(of string) [4]byte             { return [4]byte{1, 2, byte(len(of)), 4} }
func Words(text string) iter.Seq[string]   { return strings.SplitSeq(text, " ") }

type Spot struct {
	X, Y  float64
	Label *string
}

func Turned(at Spot) *Spot { return &Spot{at.Y, at.X, at.Label} }
func (s Spot) Sum() float64 { return s.X + s.Y }

type Level int32

const (
	Low Level = iota + 1
	High
)

func (l Level) Name() string { return []string{"", "low", "high"}[l] }

const MostTries = 7

var DefaultClient = &Client{Timeout: time.Second, Name: "usual"}

// Client can be made by naming its fields.
type Client struct {
	Timeout time.Duration
	Name    string
	Loud    Loud
	calls   int
}

func (c *Client) Get(ctx context.Context, name string) (string, error) {
	c.calls++
	if name == "slow" {
		<-ctx.Done()
	}
	return fmt.Sprintf("%s got %s in %s (%d)", c.Name, name, c.Timeout, c.calls), ctx.Err()
}

func GiveUp(why string) int            { panic("it is " + why) }
func GiveUpWithError(why string) error { panic(errors.New(why)) }
func OutOfRange(at int) int            { return []int{1, 2}[at] }
func GiveUpAside()                     { done := make(chan int); go func() { panic("aside") }(); <-done }
func CountLines(path string) (int, error) {
	whole, err := os.ReadFile(path)
	return strings.Count(string(whole), "\n"), err
}
func WriteTo(text string, into io.Writer) error      { _, err := io.WriteString(into, text); return err }
func ReadFrom(from io.Reader) (string, error)        { whole, err := io.ReadAll(from); return string(whole), err }
func Open(text string) io.ReadCloser                 { return io.NopCloser(strings.NewReader(text)) }
func Named[T fmt.Stringer](of T) string              { return of.String() }
func Channel() chan int                              { return nil }

// Text has a name that Lidra has too.
type Text struct{ of string }

func NewText(of string) *Text  { return &Text{of} }
func (t *Text) Whole() string  { return t.of }
"##;

const NETWORK: &str = "  access Network\n";

fn folder(names: &str, says: &str, code: &str) -> Folder {
    let folder = Folder::new();
    fs::create_dir_all(folder.0.join("thing")).unwrap();
    folder.write("thing/go.mod", "module example.com/thing\n\ngo 1.24\n");
    folder.write("thing/thing.go", THING);
    folder.write("project.lid", "project Try\n  go \"example.com/thing\" 0.0.0 from \"thing\"\n");
    folder.write("try.lid", format!("{TOP}\nimport {names} from go \"example.com/thing\"\n{says}\n{code}"));
    folder
}

const FILE: &str = "typings/example.com-thing.go.types.lid";

fn main_of(lines: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("  {line}\n")).collect();
    format!("fn run(terminal: system.Terminal) fails GoError {{\n{lines}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    GoError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

/// Checks and runs a program, and gives what it prints and its typings.
fn runs(names: &str, says: &str, code: &str) -> (String, String) {
    let folder = folder(names, says, code);
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.err, fs::read_to_string(folder.0.join(FILE)).unwrap_or_default());
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    same_as_wasm(&folder, &ran);
    (ran.out, fs::read_to_string(folder.0.join(FILE)).unwrap())
}

fn problems(names: &str, says: &str, code: &str) -> String {
    let ran = folder(names, says, code).lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    ran.err
}

#[track_caller]
fn all_in(typings: &str, lines: &[&str]) {
    for line in lines {
        assert!(typings.contains(line), "no {line} in {typings}");
    }
}

// @spec GO-001, GO-002, GO-006
#[test]
fn numbers_texts_and_what_may_be_missing_cross() {
    let (out, typings) = runs("slugify, sizes, lookup, reversed, or_empty, parse_url, twice, day_after, digest, most_tries, joined", NETWORK, &main_of("\
terminal.print(try slugify(\"Hello Wörld\"))
terminal.print(\"{try sizes(a: 200, b: -5, c: 70000, d: -1, e: 0.5, f: 0.25, g: 3)}\")
const there = try lookup(\"a\") else \"none\"
const missing = try lookup(\"\") else \"none\"
terminal.print(\"{there} {missing}\")
const bytes = try reversed(\"abc\".bytes)
terminal.print(\"{bytes.count} {bytes[0] else 0}\")
const full = try or_empty(text: \"full\")
terminal.print(\"{try or_empty()} {full}\")
const url = try parse_url(\"lidra.dev/docs\")
terminal.print(\"{url.host} {url.path}\")
terminal.print(\"{(try twice(90.seconds)).in_minutes()}\")
const day = match Time.read(\"2026-02-28T10:00:00Z\") {
  it => try day_after(it)
  NotATime => Time(0)
}
terminal.print(day.to_text())
const print = try digest(\"abc\")
terminal.print(\"{print.count} {print[2] else 0}\")
terminal.print(\"{try most_tries()}\")
terminal.print(try joined(with_: \"+\", words: [\"a\", \"b\"]))"));
    assert_eq!(out, "hello-wörld\n70197.75\na! none\n3 99\nempty full\nlidra.dev docs\n3\n2026-03-01T10:00:00Z\n4 3\n7\na+b\n");
    all_in(&typings, &["typings for go \"example.com/thing\"", "fn slugify(text: Text) -> Text", "fn lookup(name: Text) -> Option<Text>", "fn reversed(of: Bytes) -> Bytes", "fn digest(of: Text) -> Bytes", "fn most_tries() -> Int", "fn joined(with_: Text, each words: Text) -> Text", "fn day_after(of: Time) -> Time"]);
}

// @spec GO-002, GO-016
#[test]
fn collections_records_and_anything_cross() {
    let (out, typings) = runs("chained, counted, odd, words, turned, Spot, shown, anything, high, level_name", NETWORK, &main_of("\
const counts = try counted([\"b\", \"a\", \"b\"])
const a = counts[\"a\"] else 0
const b = counts[\"b\"] else 0
terminal.print(\"{a} {b}\")
const odds = try odd(Set([1, 2]))
terminal.print(if odds.count == 1 and odds.contains(1) { \"odd\" } else { \"no\" })
terminal.print(try chained([\"a\", \"b\"]))
terminal.print((try words(\"one two\")).join(\"/\"))
const point = try turned(Spot(x: 1, y: 2, label: Some(\"here\")))
const label = point.label else \"-\"
terminal.print(\"{point.x} {point.y} {label} {try point.sum()}\")
terminal.print(try shown(format: \"%v and %v\", them: [1, 2]))
const thing = try anything(\"text\")
const text: Text = match Any.read(thing) {
  it => it
  WrongKind => \"?\"
}
terminal.print(text)
terminal.print(\"{try high()} {try level_name(2)}\")"));
    assert_eq!(out, "1 2\nodd\na-b0\none/two\n2 1 here 3\n1 and 2\ntext\n2 high\n");
    all_in(&typings, &["type Spot {\n  x: Float\n  y: Float\n  label: Option<Text>\n}", "fn counted(words: List<Text>) -> Map<Text, Int32>", "fn odd(of: Set<Int32>) -> Set<Int32>", "fn words(text: Text) -> List<Text>", "fn shown(format: Text, each them: Any) -> Text", "fn anything(of: Text) -> Any", "fn high() -> Int32"]);
}

// @spec GO-001, GO-002, GO-005
#[test]
fn a_type_stays_in_the_library_with_its_functions() {
    let (out, typings) = runs("new_version, louder, Client, default_client, new_text", NETWORK, &main_of("\
const old = try new_version(\"1.2\")
const new = try new_version(\"1.10\")
terminal.print(if try new.greater_than(old) { \"newer\" } else { \"older\" })
try old.grow(by: 3)
terminal.print(\"{try old.major()} {try old.minor()} {try old.to_text()}\")
try old.set_major(9)
terminal.print(try louder(old.as_loud()))
const client = try Client(timeout: 2.seconds, name: \"mine\")
terminal.print(try client.get(\"a\"))
terminal.print(try client.get(\"b\"))
terminal.print(try default_client().name())
terminal.print(try new_text(\"kept\").whole())"));
    assert_eq!(out, "newer\n4 2 4.2\nV9.2V9.2!\nmine got a in 2s (1)\nmine got b in 2s (2)\nusual\nkept\n");
    all_in(&typings, &["type Version\n", "fn new_version(text: Text) -> Version", "fn Version.greater_than(o: Version) -> Bool", "fn Version.major() -> UInt64", "fn Client.get(name: Text) -> Text", "fn Client..new(timeout: Option<Duration>, name: Option<Text>", "fn new_text(of: Text) -> ThingText"]);
}

// @spec GO-003, GO-007
#[test]
fn errors_come_back_by_name() {
    let says = "  access Network\n  error ErrEmpty as Nothing\n";
    let code = "error Nothing(why: Text) \"There is nothing: {why}\"\n\nfn shown(text: Text) -> Text {\n  const version = match new_version(text) {\n    good => good\n    Nothing as it => return it.message\n    GoError as it => return \"{it.library} {it.name}: {it.message}\"\n  }\n  match version.to_text() {\n    said => said\n    GoError | Nothing => \"?\"\n  }\n}\n\nfn main(terminal: system.Terminal) {\n  terminal.print(shown(\"\"))\n  terminal.print(shown(\"1.x\"))\n  terminal.print(shown(\"3.0\"))\n}\n";
    assert_eq!(runs("new_version", says, code).0, "There is nothing: reading: there is nothing\nexample.com/thing BadPart: x is no number\n3.0\n");
}

// @spec GO-004
#[test]
fn a_nil_is_an_error_unless_the_shape_says_it_may_come() {
    let code = "fn major(of: UInt64) -> Text {\n  const one = match new_version(\"1.2\") {\n    it => it\n    GoError as it => return it.message\n  }\n  match find_version(among: [one], major: of) {\n    _ => \"found\"\n    GoError as it => \"{it.name}: {it.message}\"\n  }\n}\n\nfn main(terminal: system.Terminal) {\n  terminal.print(major(1))\n  terminal.print(major(5))\n}\n";
    let folder = folder("new_version, find_version", NETWORK, code);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.lines().filter(|line| !line.starts_with("Wrote")).collect::<Vec<_>>().join("\n").as_str()), (0, "found\nNil: find_version gave nil. If it may, write -> Option<Version> in its typings, with own"), "{}", ran.err);
    same_as_wasm(&folder, &ran);
    let typings = fs::read_to_string(folder.0.join(FILE)).unwrap();
    folder.write(FILE, typings.replace("major: UInt64) -> Version", "major: UInt64) -> Option<Version>\n  own \"There may be none.\""));
    folder.write("try.lid", format!("{TOP}\nimport new_version, find_version from go \"example.com/thing\"\n{NETWORK}\n{}", main_of("const one = try new_version(\"1.2\")\nterminal.print(if try find_version(among: [one], major: 5) is Some(_) { \"found\" } else { \"none\" })\nif try find_version(among: [one], major: 1) is Some(it) { terminal.print(try it.to_text()) }")));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "Wrote typings/example.com-thing.go.types.lid\nnone\n1.2\n", ""));
    same_as_wasm(&folder, &ran);
}

// @spec GO-009, GO-010, GO-011, GO-012, LIB-024
#[test]
fn a_panic_ends_the_call_and_not_the_program() {
    let code = "fn said(it: GoError) -> Text { \"{it.name}: {it.message}\" }\n\nfn main(terminal: system.Terminal) {\n  match give_up(\"broken\") {\n    made => terminal.print(\"{made}\")\n    GoError as it => terminal.print(said(it))\n  }\n  match give_up_with_error(\"odd\") {\n    GoError as it => terminal.print(said(it))\n  }\n  match out_of_range(5) {\n    made => terminal.print(\"{made}\")\n    GoError as it => terminal.print(said(it))\n  }\n  match out_of_range(1) {\n    made => terminal.print(\"{made}\")\n    GoError as it => terminal.print(said(it))\n  }\n}\n";
    for says in ["", "  unsafe \"It is tried.\"\n", NETWORK] {
        let folder = folder("give_up, give_up_with_error, out_of_range", says, code);
        let checked = folder.lidra(&["check", "try.lid"]);
        assert_eq!(checked.code, 0, "{}", checked.err);
        let place = match says {
            "" => "example.com/thing is sealed into the program",
            says if says.contains("unsafe") => "example.com/thing runs directly in the program",
            _ => "example.com/thing runs in a helper, since its import says access Network, and a sealed library has no way to the network. Nothing holds it to its access lines",
        };
        assert!(checked.out.contains(place), "{}", checked.out);
        assert_eq!(folder.lidra(&["run", "try.lid"]).out, "Panic: it is broken\nPanic: odd\nPanic: runtime error: index out of range [5] with length 2\n2\n", "{says}");
    }
}

// @spec GO-011
#[test]
fn a_panic_aside_ends_the_helper_and_not_the_program() {
    let code = "fn main(terminal: system.Terminal) {\n  match give_up_aside() {\n    GoError as it => terminal.print(it.message)\n  }\n  match slugify(\"A B\") {\n    it => terminal.print(it)\n    GoError as it => terminal.print(it.message)\n  }\n}\n";
    let folder = folder("give_up_aside, slugify", NETWORK, code);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert!(ran.out.ends_with("while it ran give_up_aside\na-b\n"), "{}{}", ran.out, ran.err);
}

// @spec GO-002
#[test]
fn what_cannot_be_called_is_said() {
    let said = problems("named", NETWORK, "fn run(terminal: system.Terminal) fails GoError { terminal.print(try named(\"a\")) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    has(&said, "try.lid:3:8: example.com/thing's named cannot be called directly: it takes a type with functions of its own");
    has(&said, "  try: a small Go file beside the program with a function that calls it");
    let said = problems("channel", NETWORK, "fn run(terminal: system.Terminal) fails GoError { terminal.print(try channel()) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    has(&said, "try.lid:3:8: example.com/thing's channel cannot be called directly: it gives a channel");
    let said = problems("slugfy", NETWORK, "fn run(terminal: system.Terminal) fails GoError { terminal.print(try slugfy(\"a\")) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}\n");
    has(&said, "try.lid:3:8: example.com/thing has nothing called slugfy. Did you mean slugify?");
}

// @spec IMP-045
#[test]
fn streams_are_bytes() {
    let (out, typings) = runs("write_to, read_from, open", NETWORK, &main_of("\
const made = try write_to(\"hello\")
const whole = try open(\"abcd\")
terminal.print(\"{made.count} {try read_from(made)} {whole.count}\")"));
    assert_eq!(out, "5 hello 4\n");
    all_in(&typings, &["fn write_to(text: Text, out into: Bytes)", "fn read_from(from: Bytes) -> Text", "fn open(text: Text) -> Bytes"]);
}

// @spec GO-008, GO-009, GO-010
#[test]
fn packages_share_one_bridge_and_go_brings_its_own_library() {
    let folder = Folder::new();
    folder.write("try.lid", format!("{TOP}\nimport parse from go \"net/url\"\n\nimport repeat from go \"strings\"\n  access Network\n\n{}", main_of("const url = try parse(\"https://lidra.dev/a?b=c\")\nconst twice = try repeat(s: \"ab\", count: 2)\nterminal.print(\"{try url.host()} {twice}\")")));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}", checked.err);
    has(&checked.out, "strings runs in a helper, since its import says access Network, and a sealed library has no way to the network. Nothing holds it to its access lines");
    has(&checked.out, "net/url runs in a helper, since the import of strings says access Network, and all Go packages run together");
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "lidra.dev abab\n");
    assert!(!folder.0.join("project.lid").exists());
}

// @spec IMP-046, IMP-047
#[test]
fn a_file_beside_the_program_can_use_a_package() {
    let folder = folder("new_version", "", "");
    folder.write("more.go", "package more\n\nimport \"example.com/thing\"\n\n// Newest of them.\nfunc Newest(of []string) (string, error) {\n\tvar best *thing.Version\n\tfor _, one := range of {\n\t\tversion, err := thing.NewVersion(one)\n\t\tif err != nil {\n\t\t\treturn \"\", err\n\t\t}\n\t\tif best == nil || version.GreaterThan(best) {\n\t\t\tbest = version\n\t\t}\n\t}\n\treturn best.String(), nil\n}\n");
    folder.write("try.lid", format!("{TOP}\nimport newest from go \"more.go\"\n  access Network\n\n{}", main_of("terminal.print(try newest([\"1.2\", \"3.1\", \"2.9\"]))")));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert!(checked.out.contains("Wrote typings/more.go.go.types.lid"), "{}{}", checked.out, checked.err);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("3.1\n", ""));
    same_as_wasm(&folder, &ran);
}

// @spec IMP-008, PKG-035
#[test]
fn a_module_is_added_and_read() {
    let folder = folder("slugify", NETWORK, &main_of("terminal.print(try slugify(\"A B\"))"));
    folder.write("project.lid", "project Try\n");
    let said = folder.lidra(&["check", "try.lid"]).err;
    has(&said, "try.lid:3:1: example.com/thing is not in project.lid");
    let added = folder.lidra(&["add", "go", "example.com/thing", "from", "thing"]);
    assert_eq!((added.code, added.out.as_str()), (0, "Added example.com/thing 0.0.0.\n"), "{}", added.err);
    assert_eq!(fs::read_to_string(folder.0.join("project.lid")).unwrap(), "project Try\n  go \"example.com/thing\" 0.0.0 from \"thing\"\n");
    assert_eq!(folder.lidra(&["run", "try.lid"]).out.lines().last(), Some("a-b"));
    has(&folder.lidra(&["guide", "go", "example.com/thing"]).out, "fn slugify(text: Text) -> Text");
}

// @spec TEST-050, TEST-052
#[test]
fn a_mock_stands_in_for_a_package() {
    let code = "fn told(text: Text) -> Text fails GoError {\n  const version = try new_version(text)\n  const at = try turned(Spot(x: 1, y: 2, label: None))\n  \"{try version.minor()} {at.x}\"\n}\n\n";
    let folder = folder("new_version, Spot, turned", NETWORK, &format!("{code}{}", main_of("terminal.print(try told(\"1.2\"))")));
    folder.write("try.tests.lid", "tests for Try\n\nmock Thing for go \"example.com/thing\" {\n  action Version.minor() -> UInt64 { 7 }\n\n  action turned(at: Spot) -> Spot { Spot(x: 9, y: at.x, label: None) }\n}\n\ntest {\n  swap go \"example.com/thing\" with Thing()\n  told(\"none at all\") == \"7 9\"\n}\n");
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

// @spec GO-013
#[test]
fn a_missing_go_is_said() {
    let folder = folder("slugify", "", &main_of("terminal.print(try slugify(\"A B\"))"));
    let path = without_go(&folder);
    let said = ran(folder.command().args(["check", "try.lid"]).env("PATH", path).env("LIDRA_CACHE", folder.0.join("cache")));
    assert_eq!(said.code, 2);
    has(&said.err, "Lidra needs Go for Go packages, and it is not installed.");
    has(&said.err, "  try: install it from go.dev/dl");
}

/// The PATH with no Go on it. A folder that holds Go may hold Clang as well, so all else in it stays.
fn without_go(folder: &Folder) -> std::ffi::OsString {
    let go = format!("go{}", std::env::consts::EXE_SUFFIX);
    let paths = std::env::var_os("PATH").unwrap();
    let paths = std::env::split_paths(&paths).enumerate().filter_map(|(at, path)| {
        if !path.join(&go).exists() {
            return Some(path);
        }
        #[cfg(unix)]
        {
            let others = folder.0.join(format!("path{at}"));
            fs::create_dir(&others).unwrap();
            for entry in fs::read_dir(&path).unwrap().map(|entry| entry.unwrap()).filter(|entry| entry.file_name() != go.as_str()) {
                std::os::unix::fs::symlink(entry.path(), others.join(entry.file_name())).unwrap();
            }
            Some(others)
        }
        #[cfg(windows)]
        {
            let _ = (at, folder);
            None
        }
    });
    std::env::join_paths(paths).unwrap()
}

// @spec LIB-025
#[test]
fn a_big_library_is_made_fast_only_for_lidra_build() {
    let folder = folder("slugify", "", &main_of("terminal.print(try slugify(\"A B\"))"));
    let cache = folder.0.join("cache");
    let lidra = |word: &str| {
        let done = ran(folder.command().args([word, "try.lid"]).env("LIDRA_CACHE", &cache));
        assert_eq!(done.code, 0, "{}", done.err);
        let mut all: Vec<String> = fs::read_dir(cache.join("c")).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).filter(|name| name.starts_with("sealed-")).collect();
        all.sort();
        all
    };
    let soon = lidra("run");
    assert!(soon.len() == 1 && cache.join("c").join(&soon[0]).join("big").exists(), "{soon:?}");
    // One that is there already is used, so what is made here stands for the slow one.
    let fast = cache.join("c").join(format!("{}-fast", soon[0]));
    fs::create_dir(&fast).unwrap();
    for entry in fs::read_dir(cache.join("c").join(&soon[0])).unwrap().map(|entry| entry.unwrap().path()) {
        if entry.extension().is_some_and(|end| end == "o") {
            fs::copy(&entry, fast.join(entry.file_name().unwrap())).unwrap();
        }
    }
    fs::write(cache.join("c").join(&soon[0]).join("0.o"), "no longer of use").unwrap();
    assert_eq!(lidra("build").len(), 2);
    assert_eq!(lidra("run").len(), 2);
}

// @spec GO-015
#[test]
fn packages_give_each_other_their_values() {
    let folder = Folder::with("project.lid", "project Try\n");
    folder.write("try.lid", format!("{TOP}
import rect, new_rgba from go \"image\"
{NETWORK}
import encode, decode from go \"image/png\"
{NETWORK}
{}", main_of("\
const place = try rect(x0: 0, y0: 0, x1: 3, y1: 2)
const picture = try new_rgba(place)
const bytes = try encode(picture.as_image())
const again = try decode(bytes)
const size = try again.bounds()
terminal.print(\"{size.max.x} {size.max.y}\")")));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert!(ran.code == 0 && ran.out.ends_with("3 2\n"), "{}{}", ran.out, ran.err);
    let typings = fs::read_to_string(folder.0.join("typings/image-png.go.types.lid")).unwrap();
    has(&typings, "type Image from \"image\"");
}

// @spec LIB-014
#[test]
fn a_sealed_package_finds_files_beside_the_program() {
    let folder = folder("count_lines", "  access Files\n", &main_of("terminal.print(\"{try count_lines(\"some.txt\")}\")").replace("{try count_lines(\"some.txt\")}", "{count}").replace("  terminal", "  const count = try count_lines(\"some.txt\")\n  terminal"));
    folder.write("some.txt", "a\nb\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert!(ran.code == 0 && ran.out.ends_with("2\n"), "{}{}", ran.out, ran.err);
}
