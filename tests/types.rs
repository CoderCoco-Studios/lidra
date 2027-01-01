//! Typings files that Lidra writes from a library's own types.

mod common;
use common::*;
use std::fs;

const CODE: &str = r#"
export const slug = (text, { lower = false, atMost = 99, separator = '-' } = {}) => (lower ? text.toLowerCase() : text).slice(0, atMost).replaceAll(' ', separator);
export const half = (n) => n / 2;
export const size = (data) => data.length;
export const greet = ({ firstName, age }) => `${firstName} ${age ?? '?'}`;
export const find = async (id) => (id ? { firstName: 'Zoë', tags: ['a'], more: () => {} } : undefined);
export const sorted = (words, order = 'asc') => [...words].sort((a, b) => (order === 'asc' ? 1 : -1) * a.localeCompare(b));
export class Store { constructor(name) { this.name = name; this.items = []; } put(item, at = 0) { return this.items.push(item) + at; } all() { return this.items; } twin() { return this; } }
export const join = (...parts) => parts.join('/');
export const pick = (items, by) => items.filter((item, at) => by(item, at));
export const each = (what, ...more) => what(...more);
export const loadAPI = () => {};
"#;

const TYPES: &str = r#"
export function slug(text: string, options?: { lower?: boolean; atMost?: number; separator?: string }): string;
export function half(n: number): number;
export function size(data: string | Uint8Array): number;
export interface Person { firstName: string; age?: number | null; tags?: string[] }
export function greet(person: Pick<Person, 'firstName' | 'age'>): string;
export function find(id: number): Promise<Person | undefined>;
export function sorted(words: string[], order?: "asc" | "desc"): string[];
export class Store { constructor(name: string); put(item: string, at?: number): number; all(): string[]; twin(): Store }
export function join(...parts: string[]): string;
export function pick<T>(items: readonly T[], by: (item: T, at: number) => unknown): T[];
export function each(what: (...given: any[]) => any, ...more: any[]): string;
export function loadAPI(): void;
"#;

fn program(names: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs node 22.0\n  js \"kit\" 1.0.0 from \"kit\"\n");
    fs::create_dir(folder.0.join("kit")).unwrap();
    folder.write("kit/package.json", r#"{"name":"kit","version":"1.0.0","type":"module","exports":{"types":"./index.d.ts","default":"./index.js"}}"#);
    folder.write("kit/index.js", CODE);
    folder.write("kit/index.d.ts", TYPES);
    folder.write("try.lid", format!("{TOP}\nimport {names} from js \"kit\"\n\n{code}"));
    folder
}

fn main_of(lines: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("  {line}\n")).collect();
    format!("fn run(terminal: system.Terminal) fails JSError {{\n{lines}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    JSError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

fn typings(folder: &Folder) -> String {
    let text = fs::read_to_string(folder.0.join("typings/kit.js.types.lid")).unwrap_or_default();
    text.strip_prefix("typings for js \"kit\"\n\n").unwrap_or(&text).to_string()
}

/// The typings that a check writes, and what the program then prints.
fn both(names: &str, lines: &str) -> (String, String) {
    let folder = program(names, &main_of(lines));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}\n{}", ran.out, ran.err, typings(&folder));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", typings(&folder));
    (typings(&folder), ran.out)
}

// @spec IMP-001, IMP-002, JS-001, JS-002
#[test]
fn a_check_writes_the_shapes_that_calls_need() {
    let (shapes, out) = both("slug, half", "terminal.print(try slug(\"A b\", lower: true))\nterminal.print(try slug(\"A b\", at_most: 1))\nterminal.print(\"{try half(2.5)}\")");
    assert_eq!(shapes, "fn slug(text: Text, options { lower: Bool, at_most: Int }) -> Text\n\nfn half(n: Float) -> Float\n");
    assert_eq!(out, "a-b\nA\n1.25\n");
}

// @spec TYPING-001, JS-002
#[test]
fn a_package_that_is_one_nameless_function_is_called_by_the_name_in_its_types() {
    let folder = program("party", &main_of("terminal.print(try party(\"hi\"))"));
    folder.write("kit/package.json", r#"{"name":"kit","version":"1.0.0","main":"./index.js","types":"./index.d.ts"}"#);
    folder.write("kit/index.js", "module.exports = function (text) { return text + '!'; };\nmodule.exports.reset = () => {};\n");
    folder.write("kit/index.d.ts", "declare function party(text: string): string;\ndeclare namespace party { function reset(): void; }\nexport = party;\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.lines().last()), (0, Some("hi!")), "{}{}", ran.out, ran.err);
    assert_eq!(typings(&folder), "fn party \"default\"(text: Text) -> Text\n");
}

// @spec IMP-019, IMP-030, JS-002
#[test]
fn a_type_that_each_call_says_anew_stays_open() {
    let (shapes, out) = both("pick", "const few = try pick(items: [1, 2, 3], by: fn(n) { n > 1 })\nconst words = try pick(items: [\"a\", \"b\"], by: fn(word) { word == \"b\" })\nterminal.print(\"{few.count} {words.count}\")");
    assert_eq!((shapes.as_str(), out.as_str()), ("fn pick<T>(items: List<T>, by: fn(T) -> Any) -> List<T>\n", "2 1\n"));
}

// @spec TYPING-024, IMP-030, JS-002
#[test]
fn an_input_of_any_kind_is_what_the_call_gives() {
    let (shapes, out) = both("each", "terminal.print(try each(what: fn(a: Text, b: Text) { \"{b}{a}\" }, more: [\"x\", \"y\"]))");
    assert_eq!((shapes.as_str(), out.as_str()), ("fn each(what: fn(given_1: Any, given_2: Any) -> Any, each more: List<Any>) -> Text\n", "yx\n"));
}

// @spec JS-003
#[test]
fn an_input_of_several_kinds_is_the_one_given() {
    let (shapes, out) = both("size", "const count = try size(\"abc\".bytes)\nterminal.print(\"{count}\")");
    assert_eq!((shapes.as_str(), out.as_str()), ("fn size(data: Bytes) -> Float\n", "3\n"));
}

// @spec JS-002
#[test]
fn an_object_with_only_values_is_a_record() {
    let (shapes, out) = both("find, Person", "const found: Option<Person> = try find(1)\nif found is Some(person) { terminal.print(person.first_name) }");
    assert_eq!(shapes, "type Person {\n  first_name: Text\n  age: Option<Float>\n  tags: Option<List<Text>>\n}\n\nfn find(id: Int) -> Option<Person>\n");
    assert_eq!(out, "Zoë\n");
}

// @spec JS-002, IMP-016
#[test]
fn a_class_stays_in_the_library() {
    let (shapes, out) = both("Store", "const store = try Store(\"a\")\nconst count = try store.put(\"x\")\nconst other = try store.twin()\nterminal.print(\"{count} {(try other.all()).count}\")");
    assert_eq!(shapes, "type Store\n\nfn Store(name: Text) -> Store\nfn Store.put(item: Text) -> Float\nfn Store.all() -> List<Text>\nfn Store.twin() -> Store\n");
    assert_eq!(out, "1 1\n");
}

// @spec JS-004
#[test]
fn an_input_of_a_few_texts_takes_no_other() {
    let (shapes, out) = both("sorted", "terminal.print((try sorted(words: [\"a\", \"b\"], order: \"desc\")).join(\" \"))");
    assert_eq!((shapes.as_str(), out.as_str()), ("fn sorted(words: List<Text>, order: \"asc\" or \"desc\") -> List<Text>\n", "b a\n"));
    let folder = program("sorted", &main_of("terminal.print((try sorted(words: [\"a\", \"b\"], order: \"up\")).join(\" \"))"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("order is \"asc\" or \"desc\", not \"up\""), "{}", ran.err);
}

// @spec JS-002
#[test]
fn an_input_that_repeats_is_a_list() {
    let (shapes, out) = both("join", "terminal.print(try join([\"a\", \"b\"]))");
    assert_eq!((shapes.as_str(), out.as_str()), ("fn join(each parts: List<Text>) -> Text\n", "a/b\n"));
}

// @spec IMP-010
#[test]
fn a_name_that_cannot_be_worked_back_is_kept_beside() {
    let (shapes, _) = both("load_api", "try load_api()\nterminal.print(\"done\")");
    assert_eq!(shapes, "fn load_api \"loadAPI\"()\n");
}

// @spec IMP-003, IMP-013
#[test]
fn a_later_call_adds_what_it_names() {
    let folder = program("slug", &main_of("terminal.print(try slug(\"A b\", lower: true))"));
    assert_eq!(folder.lidra(&["check", "try.lid"]).code, 0);
    let kept = "fn slug(text: Text, options { lower: Bool }) -> Text\n  ai \"It was read by hand.\"\n";
    fs::write(folder.0.join("typings/kit.js.types.lid"), format!("typings for js \"kit\"\n\n{kept}")).unwrap();
    let more = fs::read_to_string(folder.0.join("try.lid")).unwrap().replace("lower: true", "lower: true, separator: \"+\"").replace("import slug ", "import slug, half ") + "\nfn more() -> Float fails JSError { try half(1) }\n";
    folder.write("try.lid", more);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(typings(&folder), "fn slug(text: Text, options { lower: Bool, separator: Text }) -> Text\n  ai \"It was read by hand.\"\n\nfn half(n: Int) -> Float\n");
}

// @spec IMP-001
#[test]
fn a_name_the_library_lacks_is_a_problem() {
    let folder = program("slugs", &main_of("terminal.print(try slugs(\"a\"))"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("try.lid:3:8: kit has nothing called slugs. Did you mean slug?\n") && ran.err.contains("  try: lidra guide js kit\n"), "{}", ran.err);
}

// @spec IMP-007, IMP-014
#[test]
fn a_shape_is_held_to_the_librarys_types() {
    let folder = program("half", &main_of("terminal.print(try half(1))"));
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/kit.js.types.lid", "typings for js \"kit\"\n\nfn half(n: Int) -> Text\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("typings/kit.js.types.lid:3:1: kit's own types say otherwise\n") && ran.err.contains("  they say: fn half(n: Int) -> Float\n  try: own \"why this line is right\"\n"), "{}", ran.err);
    folder.write("typings/kit.js.types.lid", "typings for js \"kit\"\n\nfn half(n: Int) -> Text\n  own \"It gives a text.\"\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    folder.write("typings/kit.js.types.lid", "typings for js \"kit\"\n\nfn half(n: Int) -> Float\n  own \"It gives a number.\"\n");
    folder.write("try.lid", format!("{TOP}\nimport half from js \"kit\"\n\n{}", main_of("terminal.print(\"{try half(1)}\")")));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains(":3:1: this line is what kit's own types say, so it needs no own\n"), "{}", ran.err);
}

// @spec IMP-008
#[test]
fn the_guide_shows_what_a_library_offers() {
    let folder = program("half", &main_of("terminal.print(\"{try half(1)}\")"));
    let ran = folder.lidra(&["guide", "js", "kit"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    for line in ["fn half(n: Float) -> Float\n", "fn join(each parts: List<Text>) -> Text\n", "type Store\n", "fn Store.put(item: Text, at: Option<Float>) -> Float\n", "fn load_api \"loadAPI\"()\n"] {
        assert!(ran.out.contains(line), "{line}{}", ran.out);
    }
    let ran = folder.lidra(&["guide", "js", "kit", "slug"]);
    assert_eq!(ran.out, "fn slug(text: Text, options { lower: Bool, at_most: Float, separator: Text }) -> Text\n");
}
