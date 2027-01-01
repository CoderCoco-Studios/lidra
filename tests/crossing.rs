//! What crosses between Lidra and another language: exactly, or not at all.

mod common;

use common::*;
use std::fs;

const START: &str = "module Try \"Try something.\"\n";

/// Runs a program that shows what each call gives, or why it failed. `file` is the
/// library, beside the program.
fn shown(language: &str, file: &str, code: &str, typings: &str, imports: &str, calls: &[&str]) -> String {
    let folder = Folder::new();
    let (needs, from) = match language {
        "js" => ("  needs node 22.0\n  js \"tried\" 1.0.0 from \"tried\"\n", "tried"),
        "python" => ("  needs python 3.10\n", file),
        "java" => ("  needs java 17\n", file),
        _ => ("", file),
    };
    folder.write("project.lid", format!("project Try\n{needs}"));
    if language == "js" {
        fs::create_dir(folder.0.join("tried")).unwrap();
        folder.write("tried/package.json", r#"{"name":"tried","version":"1.0.0","type":"module","exports":"./index.js"}"#);
        folder.write("tried/index.js", code);
    } else {
        folder.write(file, code);
    }
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write(&format!("typings/{from}.{language}.types.lid"), format!("typings for {language} \"{from}\"\n\n{typings}"));
    let error = match language {
        "js" => "JSError",
        "python" => "PythonError",
        "java" => "JavaError",
        _ => "GoError",
    };
    let lines: String = calls.iter().map(|call| {
        // What to show of the result may stand behind the call.
        let (call, shown) = call.split_once(" => ").unwrap_or((call, "{it}"));
        format!("  match {call} {{\n    {error} as why => terminal.print(\"failed: {{why.message}}\")\n    it => terminal.print(\"{shown}\")\n  }}\n")
    }).collect();
    folder.write("try.lid", format!("{START}\nimport {imports} from {language} \"{from}\"\n\nfn main(terminal: system.Terminal) {{\n{lines}}}\n"));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    ran.out
}

const JS: &str = r#"
export const show = (n) => String(n);
export const sign = (n) => (Object.is(n, -0) ? 'minus zero' : String(n));
export const zero = () => -0;
export const half = () => 1.5;
export const large = () => 2n ** 60n;
export const calls = (what) => String(what(1));
export const broken = () => 'a\ud800b';
export const nothing = (how) => (how ? null : undefined);
"#;

// @spec TYPE-040
#[test]
fn a_whole_number_that_javascript_would_round_fails_the_call() {
    let typings = "fn show(n: Int) -> Text\n\nfn calls(what: fn(Int) -> Int) -> Text\n";
    let calls = ["show(9007199254740991)", "show(9007199254740993)", "show(-9007199254740993)", "show(9007199254740992)", "calls(fn(n) { n + 9007199254740992 })", "show(7)"];
    let said = shown("js", "", JS, typings, "show, calls", &calls);
    let why = |n: &str| format!("failed: {n} does not fit a JavaScript number, which is exact up to 9007199254740991");
    assert_eq!(said, format!("9007199254740991\n{}\n{}\n9007199254740992\n{}\n7\n", why("9007199254740993"), why("-9007199254740993"), why("9007199254740993")));
}

// @spec TYPE-043
#[test]
fn numbers_that_json_lacks_reach_node_and_come_back() {
    let typings = "fn sign(n: Float) -> Text\n\nfn zero() -> Float\n";
    let calls = ["sign(0.0 * -1.0)", "sign(0.0)", "sign(1.0 / 0.0)", "sign(-1.0 / 0.0)", "sign(0.0 / 0.0)", "sign(1152921504606846976.0)", "zero() => {1.0 / it}"];
    let said = shown("js", "", JS, typings, "sign, zero", &calls);
    assert_eq!(said, "minus zero\n0\nInfinity\n-Infinity\nNaN\n1152921504606847000\n-Infinity\n");
}

// @spec TYPE-041, TYPE-048
#[test]
fn a_javascript_number_is_whole_only_where_the_shape_says_so() {
    let typings = "fn half() -> Float\n\nfn half_whole \"half\"() -> Int\n\nfn large() -> Int\n\nfn large_small \"large\"() -> Int32\n";
    let said = shown("js", "", JS, typings, "half, half_whole, large, large_small", &["half()", "half_whole()", "large()", "large_small()"]);
    assert_eq!(said, "1.5\nfailed: half: 1.5 is not a whole number\n1152921504606846976\nfailed: large: 1152921504606846976 is too big or too small\n");
}

// @spec TYPE-044, TYPE-047
#[test]
fn broken_text_from_javascript_fails_the_call_and_null_is_none() {
    let typings = "fn broken() -> Text\n\nfn nothing(how: Bool) -> Option<Int>\n";
    let said = shown("js", "", JS, typings, "broken, nothing", &["broken()", "nothing(true) => {it else 7}", "nothing(false) => {it else 7}"]);
    assert_eq!(said, "failed: broken: \\ud800 is half a letter\n7\n7\n");
}

const PYTHON: &str = r#"
from typing import Callable


def kind(n: float) -> str:
    return f'{type(n).__name__} {n}'


def whole(n: int) -> str:
    return kind(n)


def kinds(all: list[float]) -> str:
    return ' '.join(type(n).__name__ for n in all)


def calls(what: Callable[[int], float]) -> str:
    return type(what(1)).__name__


def large() -> int:
    return 2 ** 64


def broken() -> str:
    return 'a\ud800b'
"#;

// @spec TYPE-040, TYPE-041, TYPE-044
#[test]
fn a_float_stays_one_in_python() {
    let typings = "fn kind(n: Float) -> Text\n\nfn kinds(all: List<Float>) -> Text\n\nfn calls(what: fn(Int) -> Float) -> Text\n\nfn whole(n: Int) -> Text\n\nfn large() -> Int\n\nfn broken() -> Text\n";
    let calls = ["kind(2.0)", "kind(0.0 * -1.0)", "kind(100000000000000000000000.0)", "kinds([1.0, 2.5])", "calls(fn(n) { Float(n) })", "whole(9007199254740993)", "large()", "broken()"];
    let said = shown("python", "tried.py", PYTHON, typings, "kind, kinds, calls, whole, large, broken", &calls);
    assert_eq!(said, "float 2.0\nfloat -0.0\nfloat 1e+23\nfloat float\nfloat\nint 9007199254740993\nfailed: large: 18446744073709551616 is too big or too small\nfailed: broken: \\ud800 is half a letter\n");
}

const JAVA: &str = r#"
public class Tried {
    public static String sign(double n) { return String.valueOf(n); }
    public static String size(long n) { return String.valueOf(n); }
    public static String same(String text) { return text; }
    public static String broken() { return "a\ud800b"; }
    public static String half(String text) { return text.substring(0, 1); }
    public static double zero() { return -0.0; }
}
"#;

// @spec TYPE-040, TYPE-044, TYPE-046
#[test]
fn numbers_and_text_reach_java_unchanged() {
    let typings = "type Tried\n\nfn Tried..sign(n: Float) -> Text\n\nfn Tried..size(n: UInt64) -> Text\n  own \"Tries a number with a top half.\"\n\nfn Tried..same(text: Text) -> Text\n\nfn Tried..broken() -> Text\n\nfn Tried..half(text: Text) -> Text\n\nfn Tried..zero() -> Float\n";
    let calls = ["Tried.sign(0.0 * -1.0)", "Tried.sign(2.0)", "Tried.size(9223372036854775807)", "Tried.size(9223372036854775808)", "Tried.same(\"a\\u{0}é😀\") => {it.bytes.count} {it}", "Tried.broken()", "Tried.half(\"😀\")", "Tried.zero() => {1.0 / it}"];
    let said = shown("java", "Tried.java", JAVA, typings, "Tried", &calls);
    assert_eq!(said, "-0.0\n2.0\n9223372036854775807\nfailed: 9223372036854775808 does not fit in Long\n8 a\0é😀\nfailed: broken: \\ud800 is half a letter\nfailed: half: \\ud83d is half a letter\n-Infinity\n");
}

const GO: &str = r#"package tried

import "fmt"

func Broken() string            { return "a\xffb" }
func Parts() []string           { return []string{"a", "\xc3"} }
func Kind(of any) string        { return fmt.Sprintf("%T", of) }
func Told(what func(string)) { what("\xff") }
"#;

// @spec TYPE-044
#[test]
fn broken_text_from_go_fails_the_call() {
    let typings = "fn broken() -> Text\n\nfn parts() -> List<Text>\n\nfn kind(of: Any) -> Text\n\nfn told(what: fn(Text))\n";
    let calls = ["broken()", "parts() => {it.count}", "kind(Float(2))", "kind(2)"];
    let said = shown("go", "tried.go", GO, typings, "broken, parts, kind", &calls);
    assert_eq!(said, "failed: it gave bytes that are not a text\nfailed: it gave bytes that are not a text\nfloat64\nint\n");
}

// @spec TYPE-042
#[test]
fn a_number_that_would_lose_digits_is_converted_by_the_program() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    folder.write("tried.py", "def kind(n: float) -> str:\n    return str(n)\n");
    folder.write("try.lid", format!("{START}\nimport kind from python \"tried.py\"\n\nfn price() -> Decimal {{ 0.1 }}\n\nfn run(terminal: system.Terminal) fails PythonError {{\n  terminal.print(try kind(price()))\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    PythonError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 1);
    assert!(checked.err.contains("kind needs a Float for n, but got a Decimal\n") || checked.err.contains("kind needs a Float, but got a Decimal\n"), "{}", checked.err);
    let folder = Folder::new();
    folder.write("tried.h", "float same(float n);\nunsigned long count(const char *text);\n");
    folder.write("tried.c", "#include \"tried.h\"\n#include <string.h>\nfloat same(float n) { return n; }\nunsigned long count(const char *text) { return strlen(text); }\n");
    folder.write("try.lid", format!("{START}\nimport same from c \"tried.h\"\n\nfn third() -> Float {{ 1.0 / 3.0 }}\n\nfn run(terminal: system.Terminal) fails CError {{\n  terminal.print(\"{{try same(third())}}\")\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    CError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 1);
    assert!(checked.err.contains("same needs a Float32"), "{}", checked.err);
}

// @spec TYPE-044
#[test]
fn an_error_with_broken_words_still_says_what_it_can() {
    let js = "export const refuse = () => { throw new Error('no a\\ud800b'); };\n";
    let calls = ["refuse()"];
    assert_eq!(shown("js", "", js, "fn refuse() -> Text\n", "refuse", &calls), "failed: no a\u{fffd}b\n");
    let python = "def refuse() -> str:\n    raise ValueError('no a\\ud800b')\n";
    assert_eq!(shown("python", "tried.py", python, "fn refuse() -> Text\n", "refuse", &calls), "failed: no a\u{fffd}b\n");
    let java = "public class Tried {\n    public static String refuse() { throw new IllegalStateException(\"no a\\ud800b\"); }\n}\n";
    assert_eq!(shown("java", "Tried.java", java, "type Tried\n\nfn Tried..refuse() -> Text\n", "Tried", &["Tried.refuse()"]), "failed: no a\u{fffd}b\n");
}

// @spec TYPE-045
#[test]
fn text_with_a_zero_inside_is_not_cut_short_for_c() {
    let folder = Folder::new();
    folder.write("tried.h", "unsigned long count(const char *text);\n");
    folder.write("tried.c", "#include \"tried.h\"\n#include <string.h>\nunsigned long count(const char *text) { return strlen(text); }\n");
    let code = "fn run(terminal: system.Terminal) fails CError {\n  const two = try count(\"ab\")\n  terminal.print(\"{two}\")\n  const three = try count(\"a\\u{0}b\")\n  terminal.print(\"{three}\")\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    CError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    folder.write("try.lid", format!("{START}\nimport count from c \"tried.h\"\n\n{code}"));
    folder.lidra(&["check", "try.lid"]);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str()), (1, "2\n"), "{}", ran.err);
    assert!(ran.err.contains("has a zero inside, where a C text ends"), "{}", ran.err);
}
