//! C libraries, called as they are.

mod common;
use common::*;
use std::fs;

const THING_H: &str = r#"
#include <stddef.h>
typedef struct box box;
struct point { double x, y; };
typedef struct { struct point from, to; const char *name; } line;
enum side { LEFT, RIGHT = 7 };
#define THING_BUSY 5
int add(int a, int b);
long wide(long a);
unsigned char tiny(unsigned char a);
float half(float a);
_Bool is_long(const char *text);
const char *maybe(int there);
char *shout(const char *text);
struct point turned(struct point it);
double length(const line *of);
enum side other(enum side it);
int halves(int n, int *half);
int middle(line of, struct point *at);
int fill(char *into, size_t room, const char *with);
int press(unsigned char *into, unsigned long *size, const void *from, unsigned long count);
int open_box(const char *label, box **made);
void close_box(box *it);
box *box_in(box *outer, const char *label);
const char *label_of(const box *it);
const char *box_error(box *it);
int box_put(box *it, int item);
int freed(void);
int pack(const char *src, char *dst, int src_size, int dst_room);
int print_all(const char *how, ...);
void each(void (*run)(int), int n);
void crash(void);
const char *bad_text(void);
unsigned long long huge(void);
long count_file(const char *name);
"#;

const THING_C: &str = r#"
#include "thing.h"
#include <ctype.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct box { char label[40]; int items; box *outer; };
static int gone;
int add(int a, int b) { return a + b; }
long wide(long a) { return a; }
unsigned char tiny(unsigned char a) { return a; }
float half(float a) { return a / 2; }
_Bool is_long(const char *text) { return text && strlen(text) > 5; }
const char *maybe(int there) { return there ? "there" : 0; }
char *shout(const char *text) { char *made = strdup(text); for (char *at = made; *at; at++) *at = toupper(*at); return made; }
struct point turned(struct point it) { return (struct point){it.y, it.x}; }
double length(const line *of) { return sqrt(pow(of->to.x - of->from.x, 2) + pow(of->to.y - of->from.y, 2)) + (of->name ? strlen(of->name) : 0); }
enum side other(enum side it) { return it == LEFT ? RIGHT : LEFT; }
int halves(int n, int *half) { if (n % 2) return -1; *half = n / 2; return 0; }
int middle(line of, struct point *at) { *at = (struct point){(of.from.x + of.to.x) / 2, (of.from.y + of.to.y) / 2}; return 0; }
int fill(char *into, size_t room, const char *with) { return snprintf(into, room, "%s", with); }
int press(unsigned char *into, unsigned long *size, const void *from, unsigned long count) { if (count > *size) return THING_BUSY; memcpy(into, from, count); *size = count; return 0; }
int open_box(const char *label, box **made) { *made = calloc(1, sizeof **made); snprintf((*made)->label, 40, "%s", label); return strcmp(label, "bad") ? 0 : THING_BUSY; }
void close_box(box *it) { gone += it->outer ? 10 : 1; free(it); }
box *box_in(box *outer, const char *label) { box *made = calloc(1, sizeof *made); snprintf(made->label, 40, "%s in %s", label, outer->label); made->outer = outer; return made; }
const char *label_of(const box *it) { return it->label; }
const char *box_error(box *it) { return it->label[0] == 'b' ? "that is a bad box" : 0; }
int box_put(box *it, int item) { return item < 0 ? THING_BUSY : ++it->items; }
int freed(void) { return gone; }
int print_all(const char *how, ...) { return 0; }
void each(void (*run)(int), int n) { for (int i = 0; i < n; i++) run(i); }
void crash(void) { *(volatile int *)-64 = 1; }
const char *bad_text(void) { return "\xff"; }
unsigned long long huge(void) { return ~0ull; }
long count_file(const char *name) { FILE *file = fopen(name, "rb"); if (!file) return -1; fseek(file, 0, SEEK_END); long size = ftell(file); fclose(file); return size; }
"#;

/// A program beside `thing.h` and `thing.c`, whose typings hold these lines.
fn program(names: &str, says: &str, typings: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("thing.h", THING_H);
    folder.write("thing.c", THING_C);
    fs::create_dir(folder.0.join("typings")).unwrap();
    if !typings.is_empty() {
        folder.write(FILE, format!("typings for c \"thing.h\"\n\n{typings}"));
    }
    folder.write("try.lid", format!("{TOP}\nimport {names} from c \"thing.h\"\n{says}\n{code}"));
    folder
}

const FILE: &str = "typings/thing.h.c.types.lid";
const UNSAFE: &str = "  unsafe \"It is tried.\"\n";

fn main_of(lines: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("  {line}\n")).collect();
    format!("fn run(terminal: system.Terminal) fails CError {{\n{lines}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    CError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

/// Runs a program both ways, and gives what it prints.
fn prints(names: &str, typings: &str, code: &str) -> String {
    let [safe, direct] = ["", UNSAFE].map(|says| {
        let folder = program(names, says, typings, code);
        let checked = folder.lidra(&["check", "try.lid"]);
        assert_eq!(checked.code, 0, "{}", checked.err);
        let ran = folder.lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
        same_as_wasm(&folder, &ran);
        ran.out
    });
    assert_eq!(safe, direct);
    safe
}

fn problems(names: &str, says: &str, typings: &str, code: &str) -> String {
    let ran = program(names, says, typings, code).lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    ran.err
}

// @spec CLIB-001, CLIB-021, LIB-001, LIB-005
#[test]
fn numbers_and_texts_cross() {
    let typings = "\
fn add(a: Int32, b: Int32) -> Int32
fn wide(a: Int) -> Int
fn tiny(a: UInt8) -> UInt8
fn half(a: Float32) -> Float32
fn is_long(text: Option<Text>) -> Bool
fn maybe(there: Int32) -> Option<Text>
fn shout(text: Text) -> Text freed by free
fn other(it: Int32) -> Int32
";
    let code = main_of("\
const sum: Int32 = try add(a: 2, b: -5)
terminal.print(\"{sum} {try wide(-2147483648)} {try tiny(200)} {try half(5)}\")
terminal.print(if try is_long(text: \"héllo\") { \"long\" } else { \"short\" })
terminal.print(if try is_long(text: None) { \"long\" } else { \"short\" })
terminal.print(\"{try maybe(1) else none} {try maybe(0) else none}\")
terminal.print(\"{try shout(\"loud 👋\")} {try other(0)}\")").replace("else none", "else \"none\"");
    let code = code.replace("{try maybe(1) else \"none\"} {try maybe(0) else \"none\"}", "{first} {second}").replace("terminal.print(\"{first}", "const first = try maybe(1) else \"none\"\n  const second = try maybe(0) else \"none\"\n  terminal.print(\"{first}");
    let code = code.replace("{try shout(\"loud 👋\")}", "{loud}").replace("terminal.print(\"{loud}", "const loud = try shout(\"loud 👋\")\n  terminal.print(\"{loud}");
    assert_eq!(prints("add, wide, tiny, half, is_long, maybe, shout, other", typings, &code), "-3 -2147483648 200 2.5\nlong\nshort\nthere none\nLOUD 👋 7\n");
}

// @spec ERR-047, CLIB-003, CLIB-005, CLIB-007, CLIB-008
#[test]
fn what_a_call_fills_in_is_its_result() {
    let typings = "\
type Point { x: Float, y: Float }
type Line { from: Point, c_to: Point, name: Option<Text> }

fn halves(n: Int32, out half: Int32) fails if -1
fn middle(of: Line, out at: Point) fails unless 0
fn turned(it: Point) -> Point
fn length(of: Line) -> Float
fn fill(out into: Text, room = room, text: Text) fails if -1
fn press(out into: Bytes, size = room, from: Bytes, count = from.count) fails unless 0
";
    let code = main_of("\
terminal.print(\"{try halves(8)}\")
match halves(7) {
  CError(library, code) as it => terminal.print(\"{library} {code}: {it.message}\")
  half => terminal.print(\"{half}\")
}
const at = try middle(Line(from: Point(x: 0, y: 2), c_to: Point(x: 4, y: 8), name: None))
terminal.print(\"{at.x} {at.y} {(try turned(at)).x}\")
terminal.print(\"{try length(Line(from: Point(x: 0, y: 0), c_to: Point(x: 3, y: 4), name: Some(\"abc\")))}\")
const text = try fill(room: 4, text: \"abcdef\")
terminal.print(text)
const bytes = try press(room: 10, from: \"hello\".bytes)
terminal.print(\"{bytes.count}\")
terminal.print(match press(room: 2, from: \"hello\".bytes) {
  CError(code) => code
  _ => \"it fits\"
})").replace("terminal.print(\"{try length(Line(from: Point(x: 0, y: 0), c_to: Point(x: 3, y: 4), name: Some(\"abc\")))}\")", "const size = try length(Line(from: Point(x: 0, y: 0), c_to: Point(x: 3, y: 4), name: Some(\"abc\")))\n  terminal.print(\"{size}\")");
    assert_eq!(prints("Point, Line, halves, middle, turned, length, fill, press", typings, &code), "4\nthing.h -1: halves gave -1\n2 5 5\n8\nabc\n5\n5\n");
}

const BOXES: &str = "\
type Box freed by close_box

fn open_box(label: Text, out made: Box) fails unless 0, says box_error(made)
fn box_in(outer: Box, label: Text) -> Box
fn label_of(it: Box) -> Option<Text>
fn box_put(it: Box, item: Int32) -> Int32 fails if THING_BUSY
fn freed() -> Int32
";

// @spec IMP-023, IMP-025, MEM-040, CLIB-009, CLIB-011, CLIB-012
#[test]
fn a_handle_is_freed_once_and_before_what_it_came_from() {
    let code = "\
fn inner() -> Box fails CError {
  const outer = try open_box(\"outer\")
  try box_in(outer, label: \"inner\")
}

fn use() -> Int32 fails CError {
  const it = try inner()
  const _ = try box_put(it, item: 3)
  try box_put(it, item: 4)
}

fn run(terminal: system.Terminal) fails CError {
  terminal.print(\"{try use()} {try freed()}\")
  match open_box(\"bad\") {
    CError(code) as it => terminal.print(\"{code}: {it.message}\")
    _ => {}
  }
  terminal.print(\"{try freed()}\")
  const name = try label_of(try_inner())
  terminal.print(name else \"\")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
".replace("try label_of(try_inner())", "try label_of(inner())");
    assert_eq!(prints("Box, open_box, box_in, label_of, box_put, freed", BOXES, &code), "2 11\n5: that is a bad box\n12\ninner in outer\n");
}

// @spec ERR-042
#[test]
fn an_import_gives_a_code_of_the_header_a_name() {
    let folder = program("open_box, box_put", "  error THING_BUSY as Busy\n", BOXES, "error Busy \"Try again later.\"\n\nfn run() fails CError, Busy {\n  const it = try open_box(\"a\")\n  const _ = try box_put(it, item: -1)\n}\n\nfn main() exits 1 {\n  match run() {\n    CError | Busy as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (1, "Try again later.\n"));
    same_as_wasm(&folder, &ran);
}

// @spec LIB-002, LIB-003, LIB-004
#[test]
fn a_crash_ends_the_call_and_not_the_program() {
    let typings = format!("{BOXES}fn crash()\nfn bad_text() -> Text\nfn maybe(there: Int32) -> Text\n");
    let code = main_of("\
const it = try open_box(\"a\")
match crash() {
  CError as why => terminal.print(\"stopped\")
}
match label_of(it) {
  CError(name) as why => terminal.print(\"{name}: {why.message}\")
  _ => {}
}
match bad_text() {
  CError as why => terminal.print(why.message)
  _ => {}
}
match maybe(0) {
  CError as why => terminal.print(why.message)
  _ => {}
}
const name = try label_of(open_box(\"new\"))
terminal.print(name else \"\")").replace("CError as why => terminal.print(\"stopped\")", "CError => terminal.print(\"stopped\")");
    let folder = program("open_box, label_of, crash, bad_text, maybe", "", &typings, &code);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    same_as_wasm(&folder, &ran);
    assert_eq!(ran.out, "stopped\nLibraryRestarted: the library has restarted since this was made, so it is gone\nbad_text gave bytes that are not a text\nmaybe gave nothing, not a Text\nnew\n");
}

// @spec LIB-019
#[test]
fn a_number_that_does_not_fit_fails_the_call() {
    let code = main_of("match tiny(300) {\n  CError as it => terminal.print(it.message)\n  _ => {}\n}\nmatch huge() {\n  CError as it => terminal.print(it.message)\n  _ => {}\n}")
        .replace("fn run(terminal: system.Terminal) fails CError", "fn main(terminal: system.Terminal)");
    let code = code.split_once("\n\n").unwrap().0.to_string() + "\n";
    assert_eq!(prints("tiny, huge", "fn tiny(a: Int) -> Int\nfn huge() -> Int\n", &code), "tiny's a: 300 does not fit an unsigned char\nhuge gave a number too big for an Int\n");
}

// @spec CLIB-001, IMP-001
#[test]
fn a_header_that_leaves_nothing_open_writes_the_typings() {
    let code = main_of("const at = try turned(Point(x: 1, y: 2))\nterminal.print(\"{at.x} {try wide(3)} {try half(1)}\")\nterminal.print(try maybe(1) else \"\")\ntry crash()");
    let folder = program("Point, turned, wide, half, maybe, crash", "", "", &code);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    let typings = fs::read_to_string(folder.0.join(FILE)).unwrap();
    assert_eq!(typings, "typings for c \"thing.h\"\n\ntype Point {\n  x: Float\n  y: Float\n}\n\nfn turned(it: Point) -> Point\n\nfn wide(a: Int) -> Int\n\nfn half(a: Float32) -> Float32\n\nfn maybe(there: Int32) -> Option<Text>\n\nfn crash()\n");
}

// @spec IMP-004, CLIB-002, CLIB-004, CLIB-006
#[test]
fn what_a_header_leaves_open_is_asked_once() {
    let said = |name: &str, call: &str| problems(name, "", "", &main_of(&format!("const _ = try {name}({call})")));
    assert_eq!(said("add", "a: 1, b: 2"), format!("try.lid:3:8: thing.h leaves open what add's results mean
  import add from c \"thing.h\"
         ^
  in C: int add(int a, int b)
  try in {FILE}, if every result is good: fn add(a: Int32, b: Int32) -> Int32
  or, if others than 0 are errors: fn add(a: Int32, b: Int32) fails unless 0
  module Try: Try something.
"));
    let two = said("open_box", "\"a\"");
    assert!(two.contains("leaves open what open_box's results mean, and whether made is filled in\n"), "{two}");
    assert!(two.contains("  in C: int open_box(const char *label, box **made)\n"), "{two}");
    assert!(two.contains(": fn open_box(label: Text, out made: Box) fails unless 0\n"), "{two}");
    let text = said("shout", "\"a\"");
    assert!(text.contains("leaves open who frees shout's result\n") && text.contains(": fn shout(text: Text) -> Text freed by free\n") && text.contains(": fn shout(text: Text) -> Text freed by nobody\n"), "{text}");
    let room = said("press", "\"a\"");
    assert!(room.contains("whether into is filled in"), "{room}");
    let packs = said("pack", "\"a\".bytes, room: 9");
    assert!(packs.contains(": fn pack(src: Bytes, out dst: Bytes, src_size = src.count, dst_room = room) fails unless 0\n"), "{packs}");
    let made = said("box_in", "\"a\"");
    assert!(made.contains("what frees a Box\n") && made.contains("type Box freed by "), "{made}");
}

// @spec CLIB-010
#[test]
fn what_cannot_be_called_says_so() {
    let said = problems("print_all", "", "", &main_of("try print_all(\"a\")"));
    assert!(said.contains("print_all takes any number of inputs, so it cannot be called directly\n") && said.contains("  try: a small C file beside the program with a function that calls it\n"), "{said}");
    let said = problems("adds", "", "", &main_of("try adds()"));
    assert!(said.contains("thing.h has no adds. Did you mean add?"), "{said}");
}

// @spec CLIB-022, TYPING-023
#[test]
fn a_shape_is_held_to_the_header() {
    let said = |shape: &str| problems("add", "", &format!("{shape}\n"), &main_of("const _ = try add(1)"));
    assert!(said("fn add(a: Int32) -> Int32").starts_with(&format!("{FILE}:3:1: add takes 2 inputs in C, and this line has 1\n  fn add(a: Int32) -> Int32\n  ^\n  in C: int add(int a, int b)\n")), "{}", said("fn add(a: Int32) -> Int32"));
    let wrong = said("fn add(a: Text, b = 1) -> Int32");
    assert!(wrong.contains("a is an int in C, not a Text\n"), "{wrong}");
    let wrong = said("fn add(a: Int32, b = 1)");
    assert!(wrong.contains("leaves open what add's results mean"), "{wrong}");
    let wrong = said("fn add(a: Any, b = 1) -> Int32");
    assert!(wrong.contains("a wrong answer about C can damage memory, so there is no Any here"), "{wrong}");
    let wrong = said("fn add(a: Int32, b = 1) -> Int32\n  guess");
    assert!(wrong.contains("a wrong answer about C can damage memory, so nothing here is a guess"), "{wrong}");
    let wrong = said("fn add(a: Int32, b = NO_SUCH) -> Int32");
    assert!(wrong.contains(&format!("{FILE}:3:1: ")) && wrong.contains("NO_SUCH"), "{wrong}");
}

// @spec LIB-006, LIB-009, LIB-011, LIB-012, CLIB-025
#[test]
fn the_tool_says_where_a_library_runs() {
    let folder = program("maybe", "  access Files\n  unsafe \"Speed.\"\n", "fn maybe(there: Int32) -> Option<Text>\n", "fn it() -> Option<Text> fails CError { try maybe(1) }\n\ntest it() == Some(\"there\")\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.contains("\nthing.h runs directly in the program, and nothing holds it to its access lines"), "{}", ran.out);
    let said = folder.lidra(&["intent", "try.lid"]).out;
    assert!(said.contains("  c thing.h for Try\n    unsafe: Speed.\n"), "{said}");
    let said = problems("maybe", "  unsafe \"\"\n", "", "");
    assert!(said.contains("unsafe does not say why"), "{said}");
}

const NOTES: &str = "\
type Sqlite3 freed by sqlite3_close
type Sqlite3Stmt freed by sqlite3_finalize

fn sqlite3_open(filename: Text, out pp_db: Sqlite3) fails unless 0, says sqlite3_errmsg(pp_db)
fn sqlite3_prepare_v2(db: Sqlite3, z_sql: Text, n_byte = -1, out pp_stmt: Sqlite3Stmt, pz_tail = None) fails unless 0, says sqlite3_errmsg(db)
fn sqlite3_bind_text(stmt: Sqlite3Stmt, at: Int32, value: Text, n = -1, how = SQLITE_TRANSIENT) fails unless 0
fn sqlite3_step(stmt: Sqlite3Stmt) -> Int32 fails unless SQLITE_ROW, SQLITE_DONE
fn sqlite3_column_text(stmt: Sqlite3Stmt, i_col: Int32) -> Option<Text>
";

// @spec CLIB-020, LIB-011
#[cfg(unix)]
#[test]
fn a_library_of_the_system_runs_in_a_helper() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  c \"sqlite3\" from system\n");
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/sqlite3.c.types.lid", format!("typings for c \"sqlite3\"\n\n{NOTES}"));
    let code = "\
fn run(db: Sqlite3, sql: Text, value: Text = \"\") -> Option<Text> fails CError {
  const it = try sqlite3_prepare_v2(db, z_sql: sql)
  if value != \"\" { try sqlite3_bind_text(stmt: it, at: 1, value: value) }
  if try sqlite3_step(it) == 100 { try sqlite3_column_text(stmt: it, i_col: 0) } else { None }
}

fn work(terminal: system.Terminal) fails CError {
  const db = try sqlite3_open(\":memory:\")
  const _ = try run(db, sql: \"create table notes (title text)\")
  const _ = try run(db, sql: \"insert into notes values (?)\", value: \"héllo 👋\")
  terminal.print(try run(db, sql: \"select title from notes\") else \"\")
  const _ = try run(db, sql: \"selec\")
}

fn main(terminal: system.Terminal) exits 1 {
  match work(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
";
    folder.write("try.lid", format!("{TOP}\nimport Sqlite3, sqlite3_open, sqlite3_prepare_v2, sqlite3_bind_text, sqlite3_step, sqlite3_column_text from c \"sqlite3\"\n  access Files\n\n{code}"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.contains("\nsqlite3 runs in a helper, since it is the system's own and there is no source to seal. Nothing holds it to its access lines"), "{}", ran.out);
    assert!(!ran.out.contains("Needs"), "{}", ran.out);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "héllo 👋\n", "near \"selec\": syntax error\n"));
    same_as_wasm(&folder, &ran);
}

// @spec SYS-030, SYS-031
#[cfg(unix)]
#[test]
fn check_names_a_system_that_a_library_is_not_there_on() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  c \"zlib\" from system\n");
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/zlib.c.types.lid", "typings for c \"zlib\"\n\nfn zlibVersion() -> Text\n");
    folder.write("try.lid", format!("{TOP}\nimport zlibVersion from c \"zlib\"\n\nfn run(terminal: system.Terminal) fails CError {{\n  terminal.print(try zlibVersion())\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    CError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    let line = 1 + fs::read_to_string(folder.0.join("try.lid")).unwrap().lines().position(|line| line.starts_with("import zlib")).unwrap();
    assert!(ran.out.contains(&format!("\nnative: linux, mac. not windows: c \"zlib\" is not there (try.lid:{line}). page: no")), "{}", ran.out);
    folder.write("project.lid", "project Try\n  builds linux, windows\n  c \"zlib\" from system\n");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("c \"zlib\" is not there on windows, and project.lid says that the program must run there"), "{}", ran.err);
}

// @spec CLIB-024
#[cfg(unix)]
#[test]
fn a_built_program_has_its_helper_beside_it() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  c \"zlib\" from system\n");
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/zlib.c.types.lid", "typings for c \"zlib\"\n\nfn compress(out dest: Bytes, dest_len = room, source: Bytes, source_len = source.count) fails unless Z_OK\nfn uncompress(out dest: Bytes, dest_len = room, source: Bytes, source_len = source.count) fails unless Z_OK\n");
    let code = "fn run(terminal: system.Terminal) fails CError, NotText {\n  const small = try compress(room: 100, source: \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\".bytes)\n  const again = try uncompress(room: 100, source: small)\n  terminal.print(\"{small.count} {again.count}\")\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    CError | NotText as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    folder.write("try.lid", format!("{TOP}\nimport compress, uncompress from c \"zlib\"\n\n{}", code.replace(", NotText", "").replace(" | NotText", "")));
    let ran = folder.lidra(&["build", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.contains("Another machine needs zlib, and the file try.zlib beside the program."), "{}", ran.out);
    let moved = Folder::new();
    for name in ["try", "try.zlib"] {
        fs::rename(folder.0.join(name), moved.0.join(name)).unwrap();
    }
    let ran = ran_alone(&moved);
    assert_eq!(ran, "12 40\n");
}

fn ran_alone(folder: &Folder) -> String {
    let done = std::process::Command::new(folder.0.join(PROGRAM)).env("LIDRA_CACHE", "/nowhere").output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8(done.stdout).unwrap()
}

// @spec CLIB-021
#[test]
fn a_c_file_beside_the_program_is_a_library() {
    let folder = Folder::new();
    folder.write("small.c", "#include <math.h>\nstatic double hidden(double a) { return a; }\ndouble rooted(double a) { return hidden(sqrt(a)); }\n");
    folder.write("try.lid", format!("{TOP}\nimport rooted from c \"small.c\"\n\n{}", main_of("terminal.print(\"{try rooted(9)}\")")));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "3\n");
    assert!(folder.0.join("typings/small.c.c.types.lid").exists());
}

// @spec CLIB-023
#[test]
fn calls_take_turns_unless_the_import_says_together() {
    let folder = slow();
    let code = "fn run(terminal: system.Terminal) fails CError {\n  together {\n    const a = try overlap()\n    const b = try overlap()\n  }\n  terminal.print(\"{a} {b} {try overlap()}\")\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    CError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    for (says, most) in [("", '1'), ("  together\n", '2'), ("  together\n  unsafe \"Tried.\"\n", '2')] {
        folder.write("try.lid", format!("{TOP}\nimport overlap from c \"slow.c\"\n{says}\n{code}"));
        let ran = folder.lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""));
        assert_eq!(ran.out.trim_end().chars().last(), Some(most), "{}", ran.out);
    }
}

// @spec LIB-016, LIB-022, TOG-022
#[test]
fn a_call_that_is_stopped_starts_the_library_afresh() {
    for says in ["", "  together\n"] {
        stopped(says, "wait_long");
    }
    stopped("", "never_ends");
}

// @spec TOG-023
#[test]
fn a_task_inside_an_unsafe_library_is_waited_for() {
    let folder = slow();
    let code = "fn main(terminal: system.Terminal, clock: system.Clock) {\n  const work = fn() { try overlap() }\n  const start = clock.now()\n  match clock.within(limit: 10.milliseconds, do: work) {\n    TooSlow => terminal.print(\"too slow\")\n    CError as it => terminal.print(it.message)\n    _ => terminal.print(\"in time\")\n  }\n  const waited = (clock.now() - start).in_seconds() >= 0.1\n  terminal.print(if waited { \"waited\" } else { \"left\" })\n}\n";
    folder.write("try.lid", format!("{TOP}\nimport overlap from c \"slow.c\"\n  unsafe \"Tried.\"\n\n{code}"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    same_as_wasm(&folder, &ran);
    assert!(ran.out.ends_with("waited\n"), "{}", ran.out);
}

fn stopped(says: &str, name: &str) {
    let folder = slow();
    let code = "fn run(terminal: system.Terminal, clock: system.Clock) fails CError {\n  const work = fn() { try NAME() }\n  match clock.within(limit: 100.milliseconds, do: work) {\n    TooSlow => terminal.print(\"too slow\")\n    CError as it => terminal.print(it.message)\n  }\n  terminal.print(\"{try overlap()}\")\n}\n\nfn main(terminal: system.Terminal, clock: system.Clock) exits 1 {\n  match run(terminal, clock) {\n    CError as problem => system.exit(1, saying: problem.message)\n  }\n}\n".replace("NAME", name);
    folder.write("try.lid", format!("{TOP}\nimport {name}, overlap from c \"slow.c\"\n{says}\n{code}"));
    // How long the library takes to build says nothing.
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}", built.err);
    let from = std::time::Instant::now();
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "too slow\n1\n", ""));
    same_as_wasm(&folder, &ran);
    assert!(from.elapsed().as_secs() < 15);
}

fn slow() -> Folder {
    let folder = Folder::new();
    folder.write("slow.c", "#include <unistd.h>\nstatic int at_once, most;\nvoid wait_long(void) { sleep(20); }\nvoid never_ends(void) { for (volatile int on = 1; on;) {} }\nint overlap(void) { int now = __sync_add_and_fetch(&at_once, 1); if (now > most) most = now; usleep(100000); __sync_sub_and_fetch(&at_once, 1); return most; }\n");
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/slow.c.c.types.lid", "typings for c \"slow.c\"\n\nfn wait_long()\nfn never_ends()\nfn overlap() -> Int32\n");
    folder
}

/// A program that imports from a file of C beside it, and the lines of its typings.
fn with(c: &str, names: &str, says: &str, typings: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("own.c", c);
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/own.c.c.types.lid", format!("typings for c \"own.c\"\n\n{typings}"));
    folder.write("try.lid", format!("{TOP}\nimport {names} from c \"own.c\"\n{says}\n{code}"));
    folder
}

// @spec LINUX-022
#[cfg(target_os = "linux")]
#[test]
fn a_program_with_a_c_library_says_whose_c_library_it_needs() {
    let main = "fn run(terminal: system.Terminal, net: system.Network) fails NetworkError, CError {\n  terminal.print(\"{try add(a: 2, b: 3)}\")\n  terminal.print(try net.get(\"http://127.0.0.1:1/\"))\n}\n\nfn main(terminal: system.Terminal, net: system.Network) exits 1 {\n  match run(terminal, net) {\n    NetworkError | CError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    let folder = with("int add(int a, int b) { return a + b; }\n", "add", UNSAFE, "fn add(a: Int32, b: Int32) -> Int32\n", main);
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}", built.err);
    let says = |library: &str| format!("It uses Network and a library of C, Rust or Go, so it runs on Linux with the {library} of this machine or a newer one.\n");
    assert!(["glibc", "musl"].iter().any(|library| built.out.ends_with(&says(library))), "{}", built.out);
}

// @spec LIB-010, LIB-012, LIB-017
#[test]
fn a_library_with_source_is_sealed_into_the_program() {
    let folder = program("add", "", "fn add(a: Int32, b: Int32) -> Int32\n", &main_of("terminal.print(\"{try add(a: 2, b: 3)}\")"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.contains("\nthing.h is sealed into the program"), "{}", ran.out);
    let ran = folder.lidra(&["build", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(!ran.out.contains("Another machine"), "{}", ran.out);
    let moved = Folder::new();
    fs::rename(folder.0.join(PROGRAM), moved.0.join(PROGRAM)).unwrap();
    assert_eq!(ran_alone(&moved), "5\n");
}

const FILES_C: &str = r#"
#include <dirent.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
static char said[200];
const char *tried(void) {
  FILE *file = fopen("made.txt", "w");
  if (!file) return "cannot write";
  fputs("one two", file);
  fclose(file);
  file = fopen("made.txt", "r+");
  fseek(file, 4, SEEK_SET);
  char word[10] = {0};
  fread(word, 1, 9, file);
  fclose(file);
  struct stat about;
  stat("made.txt", &about);
#ifdef _WIN32
  mkdir("inner");
#else
  mkdir("inner", 0700);
#endif
  rename("made.txt", "inner/moved.txt");
  int count = 0;
  DIR *folder = opendir("inner");
  for (struct dirent *entry; (entry = readdir(folder));) count += entry->d_name[0] != '.';
  closedir(folder);
  int gone = unlink("inner/moved.txt") + rmdir("inner");
  snprintf(said, sizeof said, "%s %d %d %d %d", word, (int)about.st_size, count, gone, fopen("nowhere.txt", "r") == 0);
  return said;
}
int moments(void) { srand(time(0)); return time(0) > 1700000000; }
"#;

// @spec LIB-014, SYS-019
#[test]
fn a_sealed_library_reaches_only_what_its_access_lists() {
    let typings = "fn tried() -> Text\nfn moments() -> Bool\n".replace("-> Bool", "-> Int32");
    let code = main_of("terminal.print(\"{try moments()}\")\nterminal.print(try tried())");
    let ran = with(FILES_C, "tried, moments", "", &typings, &code).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (1, "1\n", "own.c may not reach files here. Its import needs: access Files\n"));
    let folder = with(FILES_C, "tried, moments", "  access Files\n", &typings, &code);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert!(ran.out.contains("\nown.c is sealed into the program") && !ran.out.contains("holds it"), "{}", ran.out);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "1\ntwo 7 1 0 1\n", ""));
    same_as_wasm(&folder, &ran);
}

// @spec LIB-002, LIB-003, LIB-010
#[test]
fn a_sealed_library_that_goes_wrong_says_how() {
    let c = "#include <stdlib.h>\nvoid outside(void) { *(volatile int *)-64 = 1; }\nvoid gives_up(void) { abort(); }\nvoid quits(void) { exit(3); }\nstatic volatile int seen;\nint deep(int n) { seen = n; return n < 0 ? 0 : deep(n + 1) + seen; }\nint parts(int of) { return 10 / of; }\nlong wide(long a) { return a; }\n";
    let code = main_of("SAYS outside()\nSAYS gives_up()\nSAYS quits()\nSAYS deep(0)\nSAYS parts(0)\nSAYS wide(5000000000)\nterminal.print(\"{try parts(5)}\")");
    let code: String = code.lines().map(|line| match line.trim().strip_prefix("SAYS ") {
        Some(call) => format!("  match {call} {{\n    CError as it => terminal.print(it.message)\n{}  }}\n", if call.ends_with("()") { "" } else { "    _ => {}\n" }),
        None => format!("{line}\n"),
    }).collect();
    let folder = with(c, "outside, gives_up, quits, deep, parts, wide", "", "fn outside()\nfn gives_up()\nfn quits()\nfn deep(n: Int32) -> Int32\nfn parts(of: Int32) -> Int32\nfn wide(a: Int) -> Int\n", &code);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    same_as_wasm(&folder, &ran);
    assert_eq!(ran.out, "own.c reached outside its memory while it ran outside\nown.c gave up while it ran gives_up\nown.c ended itself with exit code 3 while it ran quits\nown.c called itself without end while it ran deep\nown.c divided by zero while it ran parts\nwide's a: 5000000000 does not fit a long\n2\n");
}

// @spec LIB-011
#[cfg(unix)]
#[test]
fn what_cannot_be_sealed_runs_in_a_helper_and_says_why() {
    let c = "#include <sys/wait.h>\n#include <unistd.h>\nint child(void) { int how; pid_t id = fork(); if (!id) _exit(7); waitpid(id, &how, 0); return WEXITSTATUS(how); }\n";
    let folder = with(c, "child", "  access Programs\n", "fn child() -> Int32\n", &main_of("terminal.print(\"{try child()}\")"));
    for _ in 0..2 {
        let ran = folder.lidra(&["check", "try.lid"]);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""));
        assert!(ran.out.contains("\nown.c runs in a helper, since it does not compile to WebAssembly: ") && ran.out.contains(". Nothing holds it to its access lines"), "{}", ran.out);
    }
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "7\n");
}

// @spec LIB-017, LIB-023
#[cfg(unix)]
#[test]
fn without_the_tools_a_library_runs_in_a_helper_until_they_are_there() {
    let folder = program("add", "", "fn add(a: Int32, b: Int32) -> Int32\n", &main_of("terminal.print(\"{try add(a: 2, b: 3)}\")"));
    let tools = Folder::new();
    for name in ["clang", "ld"] {
        let real = std::env::split_paths(&std::env::var_os("PATH").unwrap()).map(|path| path.join(name)).find(|path| path.exists()).unwrap();
        link(real, tools.0.join(name));
    }
    let cache = Folder::new();
    let ran = |path: Option<&std::path::Path>| {
        let mut command = folder.command();
        command.args(["check", "try.lid"]).env("LIDRA_CACHE", &cache.0);
        if let Some(path) = path {
            command.env("PATH", path);
        }
        let done = command.output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    };
    let said = ran(Some(&tools.0));
    assert!(said.contains("\nthing.h runs in a helper, since the tools that seal a library are not all here\n  try: "), "{said}");
    let said = ran(None);
    assert!(said.contains("\nthing.h is sealed into the program"), "{said}");
    let made = || {
        let all = fs::read_dir(cache.0.join("c")).unwrap().map(|entry| entry.unwrap());
        all.filter(|entry| entry.file_name().to_string_lossy().starts_with("sealed-")).map(|entry| entry.metadata().unwrap().modified().unwrap()).collect::<Vec<_>>()
    };
    let before = made();
    ran(None);
    assert_eq!((before.len(), made()), (1, before));
}

// @spec TEST-050, TEST-051, TEST-052, TEST-034
#[test]
fn a_mock_stands_in_for_a_c_library() {
    let typings = format!("type Point {{\n  x: Float\n  y: Float\n}}\n\n{BOXES}fn turned(it: Point) -> Point\nfn maybe(there: Int32) -> Option<Text>\nfn is_long(text: Option<Text>) -> Bool\n");
    let code = "\
fn named(it: Box) -> Text fails CError { (try label_of(it)) else \"\" }

fn told() -> Text fails CError {
  const it = try open_box(\"outer\")
  const inner = try box_in(outer: it, label: \"inner\")
  const size = try box_put(it: inner, item: 4)
  const at = try turned(Point(x: 1, y: 2))
  const there = (try maybe(1)) else \"nothing\"
  const long = if try is_long(text: None) { \"long\" } else { \"short\" }
  \"{size} {at.x} {there} {long} {try named(inner)}\"
}
";
    let folder = program("Box, Point, open_box, box_in, box_put, label_of, turned, maybe, is_long", "", &typings, &(code.to_string() + "\n" + &main_of("terminal.print(try told())")));
    let mock = "tests for Try

mock Thing for c \"thing.h\" {
  state put: Int = 0

  action box_put(_: Box, item: Int32) -> Int32 {
    put = put + 1
    item
  }

  action label_of(_: Box) -> Option<Text> { Some(\"a box\") }

  action turned(it: Point) -> Point { Point(x: 9, y: it.x) }

  action maybe(_: Int32) -> Option<Text> { None }

  action is_long(text: Option<Text>) -> Bool { text is None }
}

test {
  swap c \"thing.h\" with Thing()
  told() == \"4 9 nothing long a box\"
}

test {
  const thing = Thing()
  swap c \"thing.h\" with thing
  thing.becomes(Down)
  match told() {
    CError(said) => said == \"it was stopped while thing.h ran open_box\"
    _ => false
  }
}
";
    folder.write("try.tests.lid", mock);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
}

// ---- Functions given to a C library ----

const BELLS_C: &str = r#"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct point { double x, y; };
struct bell { char name[20]; int rung; void (*on)(struct bell *, const char *, int); int (*end)(int); };
typedef struct bell bell;
typedef int (*asks)(void *data, int n);
static int gone, steps;
static void (*logs)(const char *);
static int (*late)(int);
int count_to(int n, void (*run)(int at)) { for (int i = 1; i <= n; i++) run(i); return n; }
int total(asks ask, void *data, int n) { int made = 0; for (int i = 0; i < n; i++) { int one = ask(data, i); if (one < 0) return -1; made += one; } return made; }
int pieces(const char *text, unsigned char (*is_end)(const char *at, size_t size)) { int made = 0; for (size_t i = 0; text[i]; i++) made += !!is_end(text + i, strlen(text + i)); return made; }
double over(struct point a, double (*by)(const struct point *, struct point)) { return by(&a, (struct point){a.y, a.x}); }
bell *new_bell(const char *name) { bell *made = calloc(1, sizeof *made); snprintf(made->name, 20, "%s", name); return made; }
void free_bell(bell *it) { if (it->end) it->end(it->rung); gone++; free(it); }
const char *name_of(const bell *it) { return it->name; }
void on_ring(bell *it, void (*run)(bell *it, const char *word, int times)) { it->on = run; }
void on_end(bell *it, int (*run)(int)) { it->end = run; }
int ring(bell *it, const char *word) { it->rung++; if (it->on) it->on(it, word, it->rung); return it->rung; }
void log_with(void (*run)(const char *)) { logs = run; }
void log_it(const char *text) { logs(text); }
int keep_late(int (*run)(int), int n) { late = run; return run(n); }
int use_late(int n) { return late(n); }
int freed(void) { return gone; }
int stepped(void) { return ++steps; }
int step_with(int (*run)(int), int n) { steps += 10; return run(n); }
bell *made_with(const char *name, int (*run)(int)) { bell *made = new_bell(name); run(1); return made; }
void sorted(int *all, int (*by)(const void *, const void *)) { by(all, all); }
void odd(void (*run)(int **all)) { }
void drops(void (*run)(void *)) { }
"#;

const BELLS: &str = "\
type Bell freed by free_bell

type Point {
  x: Float
  y: Float
}

fn count_to(n: Int32, run: fn(Int32)) -> Int32
fn total(ask: fn(data = None, n: Int32) -> Int32 fails if -1, data = None, n: Int32) -> Int32
fn pieces(text: Text, is_end: fn(at: Bytes, size = at.count) -> Bool) -> Int32
fn over(a: Point, by: fn(a: Point, b: Point) -> Float) -> Float
fn new_bell(name: Text) -> Bell
fn name_of(it: Bell) -> Option<Text>
fn on_ring(it: Bell, run: fn(it: Bell, word: Option<Text>, times: Int32) kept by it)
fn on_end(it: Bell, run: fn(Int32) -> Int32 fails if 0 kept by it)
fn ring(it: Bell, word: Text) -> Int32
fn log_with(run: fn(Text) kept by library)
fn log_it(text: Text)
fn keep_late(run: fn(Int32) -> Int32, n: Int32) -> Int32
fn use_late(n: Int32) -> Int32
fn freed() -> Int32
fn stepped() -> Int32
fn step_with(run: fn(Int32) -> Int32, n: Int32) -> Int32
fn made_with(name: Text, run: fn(Int32) -> Int32 fails if 0) -> Bell
";

/// The name of a bell, for a function that cannot fail.
const NAMED: &str = "fn named(it: Bell) -> Text {\n  match name_of(it) {\n    name => name else \"\"\n    CError as why => why.message\n  }\n}\n\n";

/// Sealed, in a helper, and called directly.
const PLACES: [&str; 3] = ["", "  together\n", UNSAFE];
const LATE: &str = "error TooLate(name: Text) \"{name} is too late.\"\n\n";

fn rings(names: &str, says: &str, code: &str) -> String {
    let folder = with(BELLS_C, names, says, BELLS, code);
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{says}{}{}", checked.out, checked.err);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{says}{}", ran.out);
    same_as_wasm(&folder, &ran);
    ran.out
}

// @spec CLIB-030, CLIB-031, CLIB-032
#[test]
fn a_c_library_runs_a_function_of_the_program() {
    let code = NAMED.to_string() + &main_of("\
const least = 2
const _ = try count_to(n: 3, run: fn(at) { terminal.print(\"{at}\") })
const whole = try total(ask: fn(n) { if n > least { 6 } else { n } }, n: 4)
const found = try pieces(text: \"a b c\", is_end: fn(at) { at.count > least })
const far = try over(a: Point(x: 1, y: 2), by: fn(a, b) { a.x * 10 + b.x })
terminal.print(\"{whole} {found} {far}\")
const bell = try new_bell(\"tin\")
try on_ring(it: bell, run: fn(it, word, times) {
  const said = word else \"\"
  terminal.print(\"{named(it)} {said} {times}\")
})
const _ = try ring(it: bell, word: \"ding\")
const _ = try ring(it: bell, word: \"dong\")");
    for says in PLACES {
        assert_eq!(rings("Bell, Point, count_to, total, pieces, over, new_bell, name_of, on_ring, ring", says, &code), "1\n2\n3\n9 3 12\ntin ding 1\ntin dong 2\n", "{says}");
    }
}

// @spec CLIB-030, CLIB-033
#[test]
fn whether_a_library_keeps_a_function_is_asked_once() {
    let said = |name: &str| {
        let folder = with(BELLS_C, name, "", "type Bell freed by free_bell\n", &main_of(&format!("try {name}()")));
        folder.lidra(&["check", "try.lid"]).err
    };
    let ring = said("on_ring");
    assert!(ring.contains("own.c leaves open whether it keeps run\n"), "{ring}");
    assert!(ring.contains(": fn on_ring(it: Bell, run: fn(bell: Bell, text: Option<Text>, n: Int32))\n"), "{ring}");
    assert!(ring.contains("or, if it keeps run after the call: add kept by it after run's type, until it is freed, or kept by library\n"), "{ring}");
    let logs = said("log_with");
    assert!(logs.contains("or, if it keeps run after the call: add kept by library after run's type\n"), "{logs}");
    let total = said("total");
    assert!(total.contains("fn total(ask: fn(data = None, Int32) -> Int32, data = None, n: Int32) -> Int32\n"), "{total}");
    let pieces = said("pieces");
    assert!(pieces.contains("is_end: fn(text: Option<Text>, n: Int) -> UInt8)"), "{pieces}");
    let odd = said("odd");
    assert!(odd.contains("odd has to be given a function that takes a pointer that the header says too little about, so it cannot be called directly\n"), "{odd}");
    let drops = said("drops");
    assert!(drops.contains("drops has to be given a function that only gets pointers of the library's, so it cannot be called directly\n") && drops.contains("with = None for that input"), "{drops}");
}

// @spec CLIB-034
#[test]
fn a_function_is_kept_as_long_as_the_shape_says() {
    // Each function holds a bell of its own, so how many were freed tells who let go.
    let code = "\
fn hears(bell: Bell, terminal: system.Terminal) fails CError {
  const inner = try new_bell(\"inner\")
  try on_ring(it: bell, run: fn(_, _, _) { terminal.print(named(inner)) })
  const _ = try ring(it: bell, word: \"a\")
}

fn once(terminal: system.Terminal) fails CError {
  const bell = try new_bell(\"outer\")
  try hears(bell, terminal)
  terminal.print(\"{try freed()}\")
  const _ = try name_of(bell)
}

fn uses() fails CError {
  const inner = try new_bell(\"short\")
  const _ = try count_to(n: 1, run: fn(_) { const _ = named(inner) })
}

fn run(terminal: system.Terminal) fails CError {
  try once(terminal)
  terminal.print(\"{try freed()}\")
  try uses()
  terminal.print(\"{try freed()}\")
  for at in 1 to 200 {
    const bell = try new_bell(\"{at}\")
    try on_ring(it: bell, run: fn(_, _, _) { })
  }
  try log_with(fn(text) { terminal.print(\"log {text}\") })
  try log_it(\"one\")
  try log_it(\"two\")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
";
    for says in PLACES {
        assert_eq!(rings("Bell, new_bell, name_of, on_ring, ring, freed, count_to, log_with, log_it", says, &(NAMED.to_string() + code)), "inner\n0\n2\n3\nlog one\nlog two\n", "{says}");
    }
}

// @spec CLIB-034
#[test]
fn a_function_runs_while_what_keeps_it_is_freed() {
    let code = "\
fn once(terminal: system.Terminal) fails CError {
  const bell = try new_bell(\"outer\")
  try on_end(it: bell, run: fn(rung) {
    terminal.print(\"rung {rung}\")
    1
  })
  const _ = try ring(it: bell, word: \"a\")
}

fn run(terminal: system.Terminal) fails CError {
  try once(terminal)
  terminal.print(\"{try freed()}\")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
";
    for says in PLACES {
        assert_eq!(rings("new_bell, on_end, ring, freed", says, code), "rung 1\n1\n", "{says}");
    }
}

// @spec CLIB-035
#[test]
fn a_function_that_fails_gives_the_library_the_value_of_its_shape() {
    let code = format!("{LATE}fn run(terminal: system.Terminal) fails CError {{
  const _ = try stepped()
  match total(ask: fn(n) {{
    terminal.print(\"{{n}}\")
    if n == 1 {{ fail TooLate(\"one\") }}
    n
  }}, n: 5) {{
    it => terminal.print(\"made {{it}}\")
    TooLate as it => terminal.print(\"own: {{it.message}}\")
    CError as it => terminal.print(\"c: {{it.message}}\")
  }}
  match made_with(name: \"a\", run: fn(_) {{ fail TooLate(\"bell\") }}) {{
    _ => terminal.print(\"made\")
    TooLate as it => terminal.print(\"own: {{it.message}}\")
    CError as it => terminal.print(\"c: {{it.message}}\")
  }}
  terminal.print(\"{{try stepped()}} {{try freed()}}\")
}}

fn main(terminal: system.Terminal) exits 1 {{
  match run(terminal) {{
    CError as problem => system.exit(1, saying: problem.message)
  }}
}}
");
    for says in PLACES {
        assert_eq!(rings("total, stepped, freed, made_with", says, &code), "0\n1\nown: one is too late.\nown: bell is too late.\n2 1\n", "{says}");
    }
}

// @spec CLIB-036
#[test]
fn a_function_that_fails_without_such_a_value_stops_the_library() {
    let code = format!("{LATE}fn run(terminal: system.Terminal) fails CError {{
  const bell = try new_bell(\"old\")
  const _ = try stepped()
  match step_with(run: fn(n) {{
    if n == 7 {{ fail TooLate(\"seven\") }}
    n
  }}, n: 7) {{
    it => terminal.print(\"made {{it}}\")
    TooLate as it => terminal.print(\"own: {{it.message}}\")
    CError as it => terminal.print(\"c: {{it.message}}\")
  }}
  terminal.print(\"{{try stepped()}}\")
  match name_of(bell) {{
    _ => terminal.print(\"still there\")
    CError as it => terminal.print(it.name)
  }}
}}

fn main(terminal: system.Terminal) exits 1 {{
  match run(terminal) {{
    CError as problem => system.exit(1, saying: problem.message)
  }}
}}
");
    for says in &PLACES[..2] {
        assert_eq!(rings("new_bell, name_of, step_with, stepped", says, &code), "own: seven is too late.\n1\nLibraryRestarted\n", "{says}");
    }
}

/// A stop or a bug inside a function goes on only after the library's own call is over.
// @spec CLIB-036
#[test]
fn a_bug_or_a_stop_inside_a_function_waits_for_c() {
    let code = "\
fn wait(clock: system.Clock) -> Int32 fails CError {
  try total(ask: fn(n) {
    clock.wait(5.seconds)
    n
  }, n: 3)
}

fn run(terminal: system.Terminal, clock: system.Clock) fails CError {
  match clock.within(limit: 50.milliseconds, do: fn() { try wait(clock) }) {
    it => terminal.print(\"{it}\")
    TooSlow => terminal.print(\"too slow\")
    CError as it => terminal.print(it.message)
  }
  terminal.print(\"{try freed()}\")
  const _ = try total(ask: fn(_) { bug \"On purpose.\" }, n: 1)
}

fn main(terminal: system.Terminal, clock: system.Clock) exits 1 {
  match run(terminal, clock) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
";
    for says in PLACES {
        let ran = with(BELLS_C, "total, freed", says, BELLS, code).lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.out.as_str()), (101, "too slow\n0\n"), "{says}{}", ran.err);
        assert!(ran.err.contains("On purpose."), "{says}{}", ran.err);
    }
}

// @spec CLIB-037
#[test]
fn a_library_that_cannot_be_stopped_takes_no_function_that_can_fail() {
    let code = format!("{LATE}fn main() {{\n  const _ = step_with(run: fn(n) {{\n    if n == 7 {{ fail TooLate(\"seven\") }}\n    n\n  }}, n: 7)\n}}\n");
    let ran = with(BELLS_C, "step_with", UNSAFE, BELLS, &code).lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    assert!(ran.err.contains("step_with takes a function that cannot fail, but this one can fail with TooLate\n") && ran.err.contains("  its import says unsafe, so nothing can stop own.c when that fails. Handle the failure inside it, or say in typings/own.c.c.types.lid what C gets then: fails if, after what the function gives\n"), "{}", ran.err);
}

// @spec CLIB-038
#[test]
fn a_library_holds_64_functions_for_an_input() {
    let code = "fn run(terminal: system.Terminal) fails CError {\n  for at in 1 to 65 {\n    match log_with(fn(text) { terminal.print(\"{at} {text}\") }) {\n      CError as it => terminal.print(\"{at}: {it.message}\")\n    }\n  }\n  try log_it(\"last\")\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    CError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    for says in PLACES {
        assert_eq!(rings("log_with, log_it", says, code), "65: log_with's run: the library already holds 64 functions for it\n64 last\n", "{says}");
    }
}

// @spec CLIB-039
#[test]
fn what_is_over_says_that_it_ended() {
    let code = "\
fn run(terminal: system.Terminal) fails CError {
  const now = try keep_late(run: fn(n) { n }, n: 1)
  terminal.print(\"{now}\")
  match use_late(2) {
    it => terminal.print(\"made {it}\")
    CError as it => terminal.print(\"{it.name}: {it.message}\")
  }
  const bell = try new_bell(\"lent\")
  try on_ring(it: bell, run: fn(lent, _, _) {
    const looks = fn(_: Text) {
      match name_of(lent) {
        _ => terminal.print(\"still there\")
        CError as it => terminal.print(\"{it.name}: {it.message}\")
      }
    }
    match log_with(looks) { CError as it => terminal.print(it.message) }
    match log_it(\"now\") { CError as it => terminal.print(it.message) }
  })
  const _ = try ring(it: bell, word: \"a\")
  try log_it(\"later\")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
";
    for says in PLACES {
        let out = rings("keep_late, use_late, new_bell, name_of, on_ring, ring, log_with, log_it", says, code);
        assert_eq!(out, "1\nEnded: keep_late's run was called after the program had let go of it\nstill there\nEnded: this was only lent to a function, which is over\n", "{says}");
    }
}

// @spec CLIB-030, CLIB-034
#[test]
fn a_shape_with_a_function_is_held_to_the_header() {
    let said = |name: &str, shape: &str| {
        let folder = with(BELLS_C, name, "", &format!("type Bell freed by free_bell\n\n{shape}\n"), &main_of(&format!("try {name}()")));
        folder.lidra(&["check", "try.lid"]).err
    };
    for (name, shape, wrong) in [
        ("count_to", "fn count_to(n: Int32, run: fn(Int32, Int32)) -> Int32", "run takes 1 input in C, and this line gives it 2\n"),
        ("count_to", "fn count_to(n: Int32, run: fn(Text)) -> Int32", "run's input 1 is an int in C, not a Text\n"),
        ("count_to", "fn count_to(n: Int32, run: fn(Int32) -> Int32) -> Int32", "run gives nothing in C, not an Int32\n"),
        ("count_to", "fn count_to(n: Int32, run: fn(Int32) -> Text) -> Int32", "a function that C calls gives a number, a Bool or nothing\n"),
        ("count_to", "fn count_to(n: Int32, run: fn(Int32) fails if 0) -> Int32", "a function that gives nothing has no value for when it fails\n"),
        ("count_to", "fn count_to(n: Int32, run: fn(Int32) kept by bell) -> Int32", "bell is no input here that stays in the library. It can be kept by library\n"),
        ("count_to", "fn count_to(n: Int32, run: Int32) -> Int32", "run is a void (*)(int) in C, not an Int32\n"),
        ("count_to", "fn count_to(n: fn(Int32), run = None) -> Int32", "n is an int in C, not a fn(Int32)\n"),
        ("pieces", "fn pieces(text: Text, is_end: fn(at: Bytes, UInt64) -> Bool) -> Int32", "at is Bytes, so another input of this function has to say how many there are, with = at.count\n"),
    ] {
        assert!(said(name, shape).contains(wrong), "{shape}\n{}", said(name, shape));
    }
}

// @spec CLIB-032, TEST-052
#[test]
fn a_mock_runs_the_function_that_a_c_library_would() {
    for (says, name) in [("", "total"), (UNSAFE, "total"), (UNSAFE, "step_with")] {
        let input = if name == "total" { "ask" } else { "run" };
        let code = format!("fn whole() -> Int32 fails CError {{ try {name}({input}: fn(n) {{ if n == 1 {{ 6 }} else {{ 0 }} }}, n: 3) }}\n\nfn work(terminal: system.Terminal) fails CError {{ terminal.print(\"{{try whole()}}\") }}

fn main(terminal: system.Terminal) exits 1 {{
  match work(terminal) {{
    CError as problem => system.exit(1, saying: problem.message)
  }}
}}\n");
        let folder = with(BELLS_C, name, says, BELLS, &code);
        folder.write("try.tests.lid", format!("tests for Try\n\nmock Own for c \"own.c\" {{\n  action {name}({input}: fn(Int32) -> Int32, _: Int32) -> Int32 {{ {input}(1) }}\n}}\n\ntest {{\n  swap c \"own.c\" with Own()\n  whole() == 6\n}}\n"));
        let ran = folder.lidra(&["test", "try.lid"]);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{says}{}", ran.out);
    }
}

// @spec CLIB-032, CLIB-035
#[test]
fn sqlite_asks_the_program() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  c \"sqlite3\" from system\n");
    fs::create_dir(folder.0.join("typings")).unwrap();
    let more = "fn sqlite3_set_authorizer(db: Sqlite3, x_auth: fn(data = None, what: Int32, first: Option<Text>, second: Option<Text>, database: Option<Text>, by: Option<Text>) -> Int32 fails if SQLITE_DENY kept by db, data = None) fails unless 0\nfn sqlite3_exec(db: Sqlite3, sql: Text, each: fn(data = None, columns: Int32, values = None, names = None) -> Int32 fails if 1, data = None, errmsg = None) fails unless 0, says sqlite3_errmsg(db)\n";
    folder.write("typings/sqlite3.c.types.lid", format!("typings for c \"sqlite3\"\n\n{NOTES}{more}"));
    let code = "\
error Forbidden(table: Text) \"{table} is not to be made.\"

fn run(terminal: system.Terminal) fails CError {
  const db = try sqlite3_open(\":memory:\")
  try sqlite3_set_authorizer(db, x_auth: fn(what, first, _, _, _) { if what == 2 and first is Some(name) and name == \"bad\" { 1 } else { 0 } })
  try sqlite3_exec(db, sql: \"create table good (a, b)\", each: fn(_) { 0 })
  match sqlite3_exec(db, sql: \"create table bad (a)\", each: fn(_) { 0 }) {
    CError as it => terminal.print(it.message)
  }
  try sqlite3_exec(db, sql: \"insert into good values (1, 2), (3, 4)\", each: fn(_) { 0 })
  match sqlite3_exec(db, sql: \"select * from good\", each: fn(columns) {
    terminal.print(\"{columns}\")
    fail Forbidden(\"it\")
  }) {
    Forbidden as it => terminal.print(it.message)
    CError as it => terminal.print(it.message)
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
";
    folder.write("try.lid", format!("{TOP}\nimport sqlite3_open, sqlite3_set_authorizer, sqlite3_exec from c \"sqlite3\"\n  access Files\n\n{code}"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "not authorized\n2\nit is not to be made.\n", ""));
}
