//! Libraries of other languages inside programs that are WebAssembly: docs/intent/wasm.

mod common;
use common::*;
use std::fs;
use std::process::Command;

const HOST: &str = "import { WASI } from 'node:wasi';
import fs from 'node:fs';
const wasi = new WASI({ version: 'preview1', args: process.argv.slice(2), preopens: { '.': '.' }, returnOnExit: true });
const { instance } = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]), wasi.getImportObject());
process.exitCode = wasi.start(instance);
";

/// Builds a program both ways, runs both and its tests, and says that they do the same.
fn same(folder: &Folder) -> String {
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    let native = folder.lidra(&["run", "try.lid"]);
    assert_eq!((native.code, native.err.as_str()), (0, ""), "{}", native.out);
    let built = folder.lidra(&["build", "try.lid", "--wasm"]);
    assert_eq!((built.code, built.out.as_str()), (0, "Built try.wasm\n"), "{}", built.err);
    folder.write("host.mjs", HOST);
    let here = ran(Command::new("node").current_dir(&folder.0).args(["--no-warnings", "host.mjs", "try.wasm"]));
    assert_eq!((here.code, here.out.as_str(), here.err.as_str()), (0, native.out.as_str(), ""));
    let tested = folder.lidra(&["test", "try.lid", "--wasm"]);
    assert_eq!(tested.code, 0, "{}{}", tested.out, tested.err);
    has(&tested.out, "wasm: 1 test gave the same.");
    here.out
}

const BOX: &str = "
#include <stdio.h>
#include <stdlib.h>
static int made;
int add(int a, int b) { return a + b; }
int counted(void) { return ++made; }
char *text_of(int it) { char *text = malloc(20); snprintf(text, 20, \"it is %d\", it); return text; }
long file_size(const char *name) { FILE *file = fopen(name, \"rb\"); if (!file) return -1; fseek(file, 0, SEEK_END); long size = ftell(file); fclose(file); return size; }
void crash(void) { *(volatile int *)-64 = 1; }
int deep(int it) { return it % 3 ? deep(it + 1) * 3 + it : deep(it + 2) ^ it; }
void end(void) { exit(3); }
";

/// A `main` that ends the program with the error of `run`.
const ENDING: &str = "fn main(t: system.Terminal) exits 1 {
  match run(t) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
";

fn c(names: &str, says: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("box.h", "int add(int a, int b);\nint counted(void);\nchar *text_of(int it);\nlong file_size(const char *name);\nvoid crash(void);\nint deep(int it);\nvoid end(void);\n");
    folder.write("box.c", BOX);
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/box.h.c.types.lid", "typings for c \"box.h\"\n\nfn add(a: Int32, b: Int32) -> Int32\nfn counted() -> Int32\nfn text_of(it: Int32) -> Text freed by free\nfn file_size(name: Text) -> Int\nfn crash()\nfn deep(it: Int32) -> Int32\nfn end()\n");
    folder.write("try.lid", format!("{TOP}\nimport add, counted, text_of, file_size{names} from c \"box.h\"\n{says}\n{code}\n{ENDING}\nfn five() -> Int32 fails CError {{ try add(a: 2, b: 3) }}\n\ntest five() == 5\n"));
    folder
}

const CALLS: &str = "fn run(t: system.Terminal) fails CError {
  const sum = try add(a: 2, b: 40)
  const text = try text_of(sum)
  const _ = try counted()
  const count = try counted()
  const size = try file_size(\"box.h\")
  t.print(\"{text}, {count}, {size}\")
";

// @spec WASM-040
#[test]
fn a_c_library_is_sealed_inside_and_its_crash_is_an_error() {
    let ends = "  match crash() {
    CError as why => t.print(why.message)
  }
  match deep(1) {
    CError as why => t.print(why.message)
    _ => {}
  }
  match end() {
    CError as why => t.print(why.message)
  }
  const again = try counted()
  t.print(\"{again}\")
}
";
    let printed = same(&c(", crash, deep, end", "  access Files\n", &format!("{CALLS}{ends}")));
    assert_eq!(printed, "it is 42, 2, 151\nbox.h reached outside its memory while it ran crash\nbox.h called itself without end while it ran deep\nbox.h ended itself with exit code 3 while it ran end\n1\n");
}

// @spec WASM-040
#[test]
fn a_c_library_that_is_unsafe_is_a_part_of_the_program() {
    assert_eq!(same(&c("", "  unsafe \"It is tried.\"\n", &format!("{CALLS}}}\n"))), "it is 42, 2, 151\n");
}

const RUST: &str = "pub fn half(of: i64) -> i64 { if of % 2 == 1 { panic!(\"{of} is odd\") } of / 2 }
pub fn picked(all: Vec<String>, keep: impl Fn(&str) -> bool) -> Vec<String> { all.into_iter().filter(|one| keep(one)).collect() }
";

fn rust(says: &str) -> Folder {
    let folder = Folder::new();
    fs::create_dir_all(folder.0.join("thing/src")).unwrap();
    folder.write("thing/Cargo.toml", "[package]\nname = \"thing\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    folder.write("thing/src/lib.rs", RUST);
    folder.write("project.lid", "project Try\n  rust \"thing\" 0.1.0 from \"thing\"\n");
    let code = "fn long(all: List<Text>, but: Text) -> List<Text> fails RustError {
  try picked(all: all, keep: fn(one) { one != but })
}

fn run(t: system.Terminal) fails RustError {
  t.print(try long(all: [\"a\", \"abc\", \"ab\"], but: \"a\").join(\" \"))
  match half(3) {
    RustError as why => t.print(why.message)
    _ => {}
  }
  t.print(\"{try half(84)}\")
}

fn main(t: system.Terminal) exits 1 {
  match run(t) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}

fn four() -> Int fails RustError { try half(8) }

test four() == 4
";
    folder.write("try.lid", format!("{TOP}\nimport half, picked from rust \"thing\"\n{says}\n{code}"));
    folder
}

// @spec WASM-040
#[test]
fn a_rust_library_is_sealed_inside_and_runs_functions_of_the_program() {
    assert_eq!(same(&rust("")), "abc ab\n3 is odd\n42\n");
}

// @spec WASM-041
#[test]
fn a_rust_library_that_is_unsafe_is_sealed_all_the_same() {
    let folder = rust("  unsafe \"It is tried.\"\n");
    has(&folder.lidra(&["check", "try.lid"]).out, "thing runs directly in the program. As WebAssembly it is sealed all the same");
    let built = folder.lidra(&["build", "try.lid", "--wasm"]);
    assert_eq!((built.code, built.out.as_str()), (0, "Built try.wasm\n"), "{}", built.err);
    folder.write("host.mjs", HOST);
    let here = ran(Command::new("node").current_dir(&folder.0).args(["--no-warnings", "host.mjs", "try.wasm"]));
    assert_eq!((here.code, here.out.as_str()), (0, "abc ab\n3 is odd\n42\n"), "{}", here.err);
}

// @spec WASM-040
#[test]
fn a_go_library_is_sealed_inside_and_runs_functions_of_the_program() {
    let folder = Folder::new();
    fs::create_dir_all(folder.0.join("thing")).unwrap();
    folder.write("thing/go.mod", "module example.com/thing\n\ngo 1.24\n");
    folder.write("thing/thing.go", "// Package thing is small.
package thing

import (
	\"errors\"
	\"strings\"
)

// Half is half of a number.
func Half(of int) (int, error) {
	if of%2 == 1 {
		return 0, errors.New(\"it is odd\")
	}
	return of / 2, nil
}

// Picked has those that are to be kept.
func Picked(all []string, keep func(string) bool) string {
	made := []string{}
	for _, one := range all {
		if keep(one) {
			made = append(made, one)
		}
	}
	return strings.Join(made, \"-\")
}
");
    folder.write("project.lid", "project Try\n  go \"example.com/thing\" 0.0.0 from \"thing\"\n");
    folder.write("try.lid", format!("{TOP}\nimport half, picked from go \"example.com/thing\"\n\n{}", "fn run(t: system.Terminal) fails GoError {
  t.print(try picked(all: [\"a\", \"abc\", \"ab\"], keep: fn(one) { one != \"a\" }))
  match half(3) {
    GoError as why => t.print(why.message)
    _ => {}
  }
  t.print(\"{try half(84)}\")
}

fn main(t: system.Terminal) exits 1 {
  match run(t) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}

fn four() -> Int fails GoError { try half(8) }

test four() == 4
"));
    assert_eq!(same(&folder), "abc-ab\nit is odd\n42\n");
}

// @spec WASM-004, WASM-005, WASM-040
#[test]
fn a_library_that_cannot_be_sealed_keeps_a_program_native() {
    let folder = rust("  access Network\n  test real \"It never asks for it.\"\n");
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}", checked.err);
    has(&checked.out, "native: yes. page: no, it has no Screen and 1 more. wasm: no, thing cannot be sealed (try.lid:3).");
    let refused = folder.lidra(&["build", "try.lid", "--wasm"]);
    assert_eq!(refused.code, 1, "{}", refused.out);
    has(&refused.err, "try.lid:3:1: thing cannot be a part of a .wasm file for the command line, since its import says access Network, and a sealed library has no way to the network");
    assert_eq!(folder.lidra(&["run", "try.lid"]).code, 0);
}

/// A program with a library of Python, which one of its tests uses.
fn python() -> Folder {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/string.python.types.lid", "typings for python \"string\"\n\nfn capwords(s: Text) -> Text\n");
    folder.write("try.lid", format!("{TOP}\nimport capwords from python \"string\"\n\nfn run(t: system.Terminal) fails PythonError {{ t.print(try capwords(\"a b\")) }}

fn main(t: system.Terminal) exits 1 {{
  match run(t) {{
    PythonError as problem => system.exit(1, saying: problem.message)
  }}
}}\n\ntest capwords(\"a b\") == \"A B\"\n\ntest \"a\".uppercase() == \"A\"\n"));
    folder
}

// @spec WASM-004, WASM-005
#[test]
fn a_library_that_needs_an_engine_keeps_a_program_native() {
    let folder = python();
    has(&folder.lidra(&["check", "try.lid"]).out, "native: yes. page: no, it has no Screen and 1 more. wasm: no, string needs Python (try.lid:3).");
    let refused = folder.lidra(&["build", "try.lid", "--wasm"]);
    assert_eq!(refused.code, 1, "{}", refused.out);
    has(&refused.err, "try.lid:3:1: string needs Python, which a .wasm file for the command line does not have");
}

// @spec WASM-012
#[test]
fn tests_that_need_an_engine_are_counted_apart() {
    let tested = python().lidra(&["test", "try.lid", "--wasm"]);
    assert_eq!(tested.code, 0, "{}{}", tested.out, tested.err);
    has(&tested.out, "wasm: 1 test gave the same. 1 test used a library that runs beside a native program.");
}

// @spec WASM-012
#[test]
fn a_const_before_the_tests_does_not_take_the_place_of_one() {
    let folder = python();
    let code = fs::read_to_string(folder.0.join("try.lid")).unwrap();
    let (code, tests) = code.split_once("\ntest ").unwrap();
    let (first, second) = tests.split_once("\ntest ").unwrap();
    folder.write("try.lid", format!("{code}\nconst small = \"a\"\n\ntest {}\ntest {first}", second.replace("\"a\"", "small")));
    let tested = folder.lidra(&["test", "try.lid", "--wasm"]);
    assert_eq!(tested.code, 0, "{}{}", tested.out, tested.err);
    has(&tested.out, "wasm: 1 test gave the same. 1 test used a library that runs beside a native program.");
}

// @spec WASM-012
#[test]
fn a_test_that_only_passes_natively_is_told() {
    let folder = Folder::new();
    folder.write("wide.h", "int wide(void);\n");
    folder.write("wide.c", "int wide(void) { return sizeof(void *); }\n");
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/wide.h.c.types.lid", "typings for c \"wide.h\"\n\nfn wide() -> Int32\n");
    folder.write("try.lid", format!("{TOP}\nimport wide from c \"wide.h\"\n  unsafe \"It is tried.\"\n\nfn width() -> Int32 fails CError {{ try wide() }}\n\nfn run(t: system.Terminal) fails CError {{ t.print(\"{{try width()}}\") }}

fn main(t: system.Terminal) exits 1 {{
  match run(t) {{
    CError as problem => system.exit(1, saying: problem.message)
  }}
}}\n\ntest width() == 8\n"));
    let tested = folder.lidra(&["test", "try.lid", "--wasm"]);
    assert_eq!(tested.code, 1, "{}{}", tested.out, tested.err);
    assert_eq!(tested.err, "try.lid:17:1: test failed\n  test width() == 8\n  ^\n  width() gave 4\n  expected 8\n  this is only so as WebAssembly: it passes in a native program\n  module Try: Try something.\n");
}
