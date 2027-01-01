//! Go's generic functions, for the types that a program calls them with.

mod common;
use common::*;
use std::fs;

const KIT: &str = r##"// Package kit has functions for any type.
package kit

import (
	"cmp"
	"fmt"
	"iter"
	"sort"
)

func Uniq[T comparable, S ~[]T](all S) S {
	made, seen := S{}, map[T]bool{}
	for _, one := range all {
		if !seen[one] {
			seen[one] = true
			made = append(made, one)
		}
	}
	return made
}
func GroupBy[T any, K comparable](all []T, by func(item T) K) map[K][]T {
	made := map[K][]T{}
	for _, one := range all {
		made[by(one)] = append(made[by(one)], one)
	}
	return made
}
func Mapped[T, R any](all []T, by func(item T, at int) R) []R {
	made := []R{}
	for at, one := range all {
		made = append(made, by(one, at))
	}
	return made
}
func Find[T any](all []T, wanted func(T) bool) (T, bool) {
	for _, one := range all {
		if wanted(one) {
			return one, true
		}
	}
	var none T
	return none, false
}
func Last[T any](all []T) T {
	var none T
	if len(all) > 0 {
		return all[len(all)-1]
	}
	return none
}
func Must[T any](of T, why string) (T, error) {
	if why != "" {
		return of, fmt.Errorf("because %s", why)
	}
	return of, nil
}
func Sum[T ~int | ~int32 | ~uint8 | ~float64](all ...T) T {
	var whole T
	for _, one := range all {
		whole += one
	}
	return whole
}
func Largest[T cmp.Ordered](a, b T) T            { return max(a, b) }
func Named[T fmt.Stringer](of T) string          { return of.String() }
func Counted[T any](all iter.Seq[T]) int         { count := 0; for range all { count++; if count == 3 { break } }; return count }
func Pairs[K cmp.Ordered, V any](of map[K]V) iter.Seq2[K, V] {
	keys := []K{}
	for key := range of {
		keys = append(keys, key)
	}
	sort.Slice(keys, func(i, j int) bool { return keys[i] > keys[j] })
	return func(yield func(K, V) bool) {
		for _, key := range keys {
			if !yield(key, of[key]) {
				return
			}
		}
	}
}
func Joined[K comparable, V any](of iter.Seq2[K, V]) map[K]V {
	made := map[K]V{}
	for key, value := range of {
		made[key] = value
	}
	return made
}
func Clear[K comparable, V any](of map[K]V) { clear(of) }
func Backwards(all []string)                { sort.Sort(sort.Reverse(sort.StringSlice(all))) }
func Plain(text string) string              { return text + "!" }

type Box[T any] struct{ It T }

func Boxed[T any](of T) Box[T] { return Box[T]{of} }

type Word struct{ text string }

func NewWord(text string) *Word { return &Word{text} }
func (w *Word) Text() string    { return w.text }
"##;

const NETWORK: &str = "  access Network\n";
const UNSAFE: &str = "  unsafe \"It is tried.\"\n";
/// Sealed into the program, in a helper, and with nothing between.
const PLACES: [&str; 3] = ["", NETWORK, UNSAFE];
const FILE: &str = "typings/example.com-kit.go.types.lid";
const GUEST: &str = "type Guest {\n  name: Text\n  tables: List<Int>\n}\n\n";

fn folder(names: &str, says: &str, code: &str) -> Folder {
    let folder = Folder::new();
    fs::create_dir_all(folder.0.join("kit")).unwrap();
    folder.write("kit/go.mod", "module example.com/kit\n\ngo 1.24\n");
    folder.write("kit/kit.go", KIT);
    folder.write("project.lid", "project Try\n  go \"example.com/kit\" 0.0.0 from \"kit\"\n");
    folder.write("try.lid", format!("{TOP}\nimport {names} from go \"example.com/kit\"\n{says}\n{code}"));
    folder
}

fn main_of(lines: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("  {line}\n")).collect();
    let terminal = if lines.contains("terminal") { "terminal" } else { "_" };
    format!("fn run({terminal}: system.Terminal) fails GoError {{\n{lines}}}\n\nfn main({terminal}: system.Terminal) exits 1 {{\n  match run({terminal}) {{\n    GoError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

fn typings(folder: &Folder) -> String {
    fs::read_to_string(folder.0.join(FILE)).unwrap_or_default()
}

/// Checks and runs a program in each of the places, and gives what it prints and its typings.
#[track_caller]
fn runs(places: &[&str], names: &str, code: &str) -> (String, String) {
    let mut first: Option<(String, String)> = None;
    for says in places {
        let folder = folder(names, says, code);
        let checked = folder.lidra(&["check", "try.lid"]);
        assert_eq!(checked.code, 0, "{says}{}{}", checked.err, typings(&folder));
        let ran = folder.lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{says}{}", ran.out);
        same_as_wasm(&folder, &ran);
        let known = first.get_or_insert_with(|| (ran.out.clone(), typings(&folder)));
        assert_eq!(known.0, ran.out, "{says}");
    }
    first.unwrap()
}

#[track_caller]
fn problems(names: &str, code: &str) -> String {
    let ran = folder(names, "", code).lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    ran.err
}

// @spec GO-017
#[test]
fn a_generic_function_takes_numbers_texts_and_bools() {
    let (out, typings) = runs(&PLACES, "uniq, largest, sum, mapped", &main_of("\
const names = try uniq([\"b\", \"a\", \"b\"])
terminal.print(names.join(\" \"))
terminal.print(\"{(try uniq([3, 1, 3])).count} {(try uniq([true, false, true])).count}\")
const small: List<UInt8> = [200, 50]
const parts_of: List<Float> = [1.5, 2]
terminal.print(\"{try sum(all: small)} {try sum(all: parts_of)} {(try uniq(small)).count}\")
const last = try largest(a: \"x\", b: \"y\")
terminal.print(\"{try largest(a: 3, b: 9)} {last}\")
const parts = try mapped(all: [1.5, 2.5], by: fn(item, at) { \"{at}:{item}\" })
terminal.print(parts.join(\" \"))"));
    assert_eq!(out, "b a\n2 2\n250 3.5 2\n9 y\n0:1.5 1:2.5\n");
    has(&typings, "fn uniq<T>(all: List<T>) -> List<T>");
    has(&typings, "fn largest<T>(a: T, b: T) -> T");
    has(&typings, "fn mapped<T, R>(all: List<T>, by: fn(item: T, at: Int) -> R) -> List<R>");
}

/// Records go through Go closed, and those that are equal are one there.
// @spec GO-018, GO-019
#[test]
fn what_go_does_not_know_goes_through_it_unchanged() {
    let (out, typings) = runs(&PLACES, "uniq, group_by, find, mapped, must", &format!("{GUEST}{}", main_of("\
const ann = Guest(name: \"Ann\", tables: [1, 2])
const all = [ann, Guest(name: \"Bo\", tables: []), Guest(name: \"Ann\", tables: [1, 2])]
const once = try uniq(all)
terminal.print(\"{once.count}\")
terminal.print(once.map(fn(it) { it.name }).join(\" \"))
const by_size = try group_by(all, by: fn(item) { item.tables.count })
terminal.print(\"{by_size.count} {(by_size[2] else []).count}\")
const by_guest = try group_by(all: [1, 2, 3], by: fn(item) { all[item - 1] else ann })
terminal.print(\"{(by_guest[ann] else []).count}\")
const bo = try find(all: all, wanted: fn(it) { it.name == \"Bo\" })
if bo is Some(it) { terminal.print(it.name) }
const nobody = try find(all: all, wanted: fn(_) { false })
terminal.print(if nobody is None { \"nobody\" } else { \"somebody\" })
const made = try mapped(all: [\"Cy\"], by: fn(item, at) { Guest(name: item, tables: [at]) })
terminal.print(made.map(fn(it) { it.name }).join(\"\"))
terminal.print((try must(of: ann, why: \"\")).name)
match must(of: ann, why: \"I say so\") {
  it => terminal.print(it.name)
  GoError as it => terminal.print(it.message)
}")).replace("all, by", "all: all, by"));
    assert_eq!(out, "2\nAnn Bo\n2 2\n2\nBo\nnobody\nCy\nAnn\nbecause I say so\n");
    has(&typings, "fn group_by<T, K>(all: List<T>, by: fn(T) -> K) -> Map<K, List<T>>");
    has(&typings, "fn find<T>(all: List<T>, wanted: fn(T) -> Bool) -> Option<T>");
}

/// A type with parts of a library, one from another function, and a function that is
/// generic itself.
// @spec GO-018, GO-019
#[test]
fn values_of_a_library_and_generic_functions_go_through_too() {
    let (out, _) = runs(&PLACES, "new_word, last", &format!("fn end<T: Data>(all: List<T>) -> T fails GoError {{ try last(all) }}\n\n{}", main_of("\
const words = [try new_word(\"a\"), try new_word(\"b\")]
terminal.print(try last(words).text())
const y = try end([\"x\", \"y\"])
terminal.print(\"{try end([1, 2])} {y} {(try end([[1], [2, 3]])).count}\")")));
    assert_eq!(out, "b\n2 y 2\n");
}

/// The bridge has a function only for the types that it is called with.
// @spec GO-018
#[test]
fn the_bridge_has_only_the_types_of_the_calls() {
    let folder = folder("uniq, plain", "", &main_of("const once = try uniq([\"a\"])\nterminal.print(\"{once.count}\")\nterminal.print(try plain(\"a\"))"));
    folder.write("kit/more.go", format!("package kit\n\nconst Print = \"{}\"\n", folder.0.display().to_string().replace('\\', "/")));
    let line = "Writing glue for example.com/kit";
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(ran.err.lines().any(|said| said == format!("{line}: uniq<Text>")), "{}", ran.err);
    assert!(!folder.lidra(&["check", "try.lid"]).err.contains("glue"));
    let code = fs::read_to_string(folder.0.join("try.lid")).unwrap();
    folder.write("try.lid", code.replace("uniq([\"a\"])", "uniq([1])"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert!(ran.err.lines().any(|said| said == format!("{line}: uniq<Int>")), "{}", ran.err);
}

// @spec GO-020
#[test]
fn gos_empty_value_for_a_closed_type_fails_the_call() {
    let (out, _) = runs(&PLACES, "last", &format!("{GUEST}{}", main_of("\
const nobody: List<Guest> = []
match last(nobody) {
  it => terminal.print(it.name)
  GoError as it => terminal.print(it.message)
}
const none: List<Int> = []
terminal.print(\"{try last(none)}\")")));
    assert_eq!(out, "last gave Go's empty value. If it may, write -> Option<T> in its typings, with own\n0\n");
}

// @spec GO-021
#[test]
fn sequences_are_lists_and_maps() {
    let (out, typings) = runs(&PLACES, "counted, pairs, joined", &format!("{GUEST}{}", main_of("\
const two = try counted([\"a\", \"b\"])
terminal.print(\"{two} {try counted([1, 2, 3, 4])}\")
const both = try pairs([\"a\": 1, \"c\": 3, \"b\": 2])
terminal.print(both.keys().join(\" \"))
const same = try joined([1: Guest(name: \"Ann\", tables: [])])
terminal.print(if same[1] is Some(it) { it.name } else { \"none\" })")));
    assert_eq!(out, "2 3\nc b a\nAnn\n");
    has(&typings, "fn counted<T>(all: List<T>) -> Int");
    has(&typings, "fn pairs<K, V>(of: Map<K, V>) -> Map<K, V>");
}

// @spec GO-022
#[test]
fn a_list_that_go_changes_in_place_comes_back() {
    let (out, typings) = runs(&PLACES, "backwards", &main_of("terminal.print((try backwards([\"a\", \"c\", \"b\"])).join(\" \"))"));
    assert_eq!(out, "c b a\n");
    has(&typings, "fn backwards(all: List<Text>) -> List<Text>");
}

// @spec GO-008, GO-017, GO-021, GO-022
#[test]
fn slices_and_maps_of_go_itself() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n");
    let _ = fs::remove_file(folder.0.join("project.lid"));
    folder.write("try.lid", format!("{TOP}\nimport sort, max_func, contains, chunk, collect, reverse from go \"slices\"\nimport keys from go \"maps\"\nimport ints from go \"sort\"\n\n{GUEST}{}", main_of("\
const names = try sort([\"b\", \"c\", \"a\"])
terminal.print(names.join(\" \"))
terminal.print((try ints([3, 1, 2])).map(fn(it) { \"{it}\" }).join(\" \"))
const ann = Guest(name: \"Ann\", tables: [1])
const bo = Guest(name: \"Bo\", tables: [1, 2])
const most = try max_func(x: [ann, bo], cmp: fn(a, b) { a.tables.count - b.tables.count })
terminal.print(most.name)
if try contains(s: [ann], v: ann) { terminal.print(\"there\") }
if try contains(s: [ann], v: bo) { terminal.print(\"wrong\") }
terminal.print(\"{(try chunk(s: [1, 2, 3], n: 2)).count}\")
terminal.print((try reverse([ann, bo])).map(fn(it) { it.name }).join(\" \"))
terminal.print((try sort(keys([\"y\": 1, \"x\": 2]))).join(\" \"))
terminal.print(\"{(try collect([1, 2])).count}\")")));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}", checked.err);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "a b c\n1 2 3\nBo\nthere\n2\nBo Ann\nx y\n2\n"), "{}", ran.err);
    same_as_wasm(&folder, &ran);
}

// @spec GO-017
#[test]
fn a_type_that_a_function_cannot_take_is_said() {
    let has = |said: &str, words: &str| assert!(said.contains(words), "no {words:?} in:\n{said}");
    let said = problems("largest", &format!("{GUEST}{}", main_of("const ann = Guest(name: \"Ann\", tables: [])\nconst _ = try largest(a: ann, b: ann)")));
    has(&said, "largest takes numbers and Text here, and T is Guest");
    let said = problems("sum", &main_of("const _ = try sum(all: [\"a\"])"));
    has(&said, "sum takes Int, Int32, UInt8 or Float here, and T is Text");
    has(&problems("sum", &main_of("const _ = try sum(all: [1.5])")), "and T is Decimal\n");
    let said = problems("uniq", "type Spot { x: Float }\n\nfn run(terminal: system.Terminal) fails GoError {\n  terminal.print(\"{(try uniq([Spot(x: 1)])).count}\")\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    GoError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    has(&said, "uniq compares what it is given, and");
    has(&problems("named", &main_of("terminal.print(try named(1))")), "it takes a type with functions of its own");
    has(&problems("clear", &main_of("try clear([1: 2])")), "it changes a map, and Lidra's maps do not change");
    has(&problems("boxed", &main_of("const _ = try boxed(1)")), "a generic type");
}

// @spec TEST-052, GO-017
#[test]
fn a_mock_stands_in_for_a_generic_function() {
    let folder = folder("uniq", NETWORK, &format!("fn once(all: List<Text>) -> List<Text> fails GoError {{ try uniq(all) }}\n\n{}", main_of("terminal.print((try once([\"a\"])).join(\"\"))")));
    folder.write("try.tests.lid", "tests for Try\n\nmock Kit for go \"example.com/kit\" {\n  action uniq(all: List<Text>) -> List<Text> { all.add(\"mock\") }\n}\n\ntest {\n  swap go \"example.com/kit\" with Kit()\n  once([\"a\", \"a\"]) == [\"a\", \"a\", \"mock\"]\n}\n");
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}
