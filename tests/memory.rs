//! How a program uses memory: docs/intent/memory. These run programs with an
//! allocator that counts.
#![cfg(target_os = "linux")]

mod common;
use common::*;
use std::process::Command;

/// Stands before the system's own allocator, and counts what the program itself asks for.
const COUNTING: &str = r#"
#define _GNU_SOURCE
#include <dlfcn.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/auxv.h>
extern void *__libc_malloc(size_t), *__libc_realloc(void *, size_t);
extern void __libc_free(void *);
static _Atomic long made, left, size, most;
static __thread int inside;
static int is_own(void *from) {
  static void *own;
  Dl_info about;
  if (inside) return 0;
  inside = 1;
  if (!own && dladdr((void *)getauxval(AT_PHDR), &about)) own = about.dli_fbase;
  int is = dladdr(from, &about) && about.dli_fbase == own;
  inside = 0;
  return is;
}
static void *counted(void *old, size_t wanted) {
  size -= old ? (long)malloc_usable_size(old) : 0;
  void *it = __libc_realloc(old, wanted);
  if (!old) made++, left++;
  size += (long)malloc_usable_size(it);
  if (size > most) most = size;
  return it;
}
void *malloc(size_t wanted) { return is_own(__builtin_return_address(0)) ? counted(0, wanted) : __libc_malloc(wanted); }
void *realloc(void *old, size_t wanted) { return is_own(__builtin_return_address(0)) ? counted(old, wanted) : __libc_realloc(old, wanted); }
void free(void *it) {
  if (it && is_own(__builtin_return_address(0))) left--, size -= (long)malloc_usable_size(it);
  __libc_free(it);
}
__attribute__((destructor)) static void say(void) { fprintf(stderr, "%ld %ld %ld", made, left, most); }
"#;

struct Used {
    out: String,
    /// How many pieces of memory the program asked for.
    made: i64,
    /// How many it still had at its end.
    left: i64,
    /// The most bytes it had at once.
    most: i64,
}

/// Builds the folder's program, and has it run with its allocations counted.
fn counted(folder: &Folder) -> Command {
    // Nothing can stand before the allocator of a static program.
    let built = ran(folder.command().args(["build", "try.lid"]).env("LIDRA_OF_SYSTEM", "1"));
    assert_eq!((built.code, built.err.as_str()), (0, ""));
    folder.write("count.c", COUNTING);
    let made = ran(Command::new("clang").current_dir(&folder.0).args(["-O1", "-shared", "-fPIC", "count.c", "-o", "count.so"]));
    assert_eq!((made.code, made.err.as_str()), (0, ""));
    let mut program = Command::new(folder.0.join("try"));
    program.current_dir(&folder.0).env("LD_PRELOAD", folder.0.join("count.so"));
    program
}

fn used(code: &str) -> Used {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let ran = ran(&mut counted(&folder));
    let counts: Vec<i64> = ran.err.split(' ').map(|count| count.parse().unwrap_or_else(|_| panic!("{}", ran.err))).collect();
    Used { out: ran.out, made: counts[0], left: counts[1], most: counts[2] }
}

/// The code of a `main` with these lines.
fn main(lines: &str) -> String {
    format!("fn main(t: system.Terminal) {{\n{lines}\n}}\n")
}

const BIG: &str = "fn big(letter: Text) -> Text {\n  var text = letter\n  for _ in 1 to 20 { text = \"{text}{text}\" }\n  text\n}\n";

// Freeing

// @spec MEM-001
#[test]
fn a_value_is_freed_when_the_last_name_is_done_with_it() {
    let one = used(&format!("{BIG}{}", main("  const a = big(\"a\")\n  t.print(\"{a.bytes.count}\")")));
    let three = used(&format!("{BIG}{}", main("  const a = big(\"a\")\n  t.print(\"{a.bytes.count}\")\n  const b = big(\"b\")\n  t.print(\"{b.bytes.count}\")\n  const c = big(\"c\")\n  t.print(\"{c.bytes.count}\")")));
    assert_eq!((one.out.as_str(), three.out.as_str()), ("1048576\n", "1048576\n1048576\n1048576\n"));
    assert!(three.most < one.most + 1000, "{} then {}", one.most, three.most);
}

// @spec MEM-002
#[test]
fn a_long_loop_uses_no_more_memory_than_a_short_one() {
    let of = |turns: u32| used(&main(&format!("  var last = \"\"\n  for n in 1 to {turns} {{\n    const words = [\"a{{n}}\", \"b\"]\n    const known = [\"x\": words]\n    last = match known[\"x\"] {{\n      Some([first, .._]) => first\n      _ => \"\"\n    }}\n  }}\n  t.print(last)").replace("known[\"x\"] else [] is [first, .._] else \"\"", "match known[\"x\"] {\n      Some([first, .._]) => first\n      _ => \"\"\n    }")));
    let (short, long) = (of(100), of(100_000));
    assert_eq!((short.out.as_str(), long.out.as_str()), ("a100\n", "a100000\n"));
    assert!(long.most < short.most + 200, "{} then {}", short.most, long.most);
}

const CHAIN: &str = "type Chain = End | Link(next: Chain, n: Int)\n";

// @spec MEM-003
#[test]
fn a_million_nested_values_are_freed_without_call_space() {
    let folder = Folder::with("try.lid", format!("{TOP}{CHAIN}{}", main("  var chain = End\n  for n in 1 to 1_000_000 { chain = Link(next: chain, n: n) }\n  t.print(if chain is Link(n) { \"{n}\" } else { \"none\" })\n  chain = End\n  t.print(if chain == End { \"gone\" } else { \"there\" })")));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "1000000\ngone\n", ""));
}

// @spec MEM-004
#[test]
fn nothing_is_left_when_a_program_ends() {
    let code = "\
type Shape = Round(name: Text, size: Decimal) | Many(shapes: List<Shape>) | Dot

type Person {
  name: Text
  tags: Set<Text>
  shape: Shape
}

error Odd(what: Person) \"{what.name} is odd.\"

fn check(person: Person, limit: Int) -> Text fails Odd {
  if person.name.characters.count > limit { fail Odd(person) }
  \"{person.name} fits\"
}

fn first(shape: Shape) -> Text {
  match shape {
    Round(name, size) if size > 1 => \"big {name}\"
    Round(name) => name
    Many([Round(name), .._]) => name
    Many([]) => \"none\"
    whole => if whole == Dot { \"dot\" } else { \"other\" }
  }
}

fn said(shape: Shape) -> Text {
  match shape {
    Round(name: \"a{rest}\") => rest
    Many(shapes) => shapes.map(first).join(\"+\")
    _ => \"-\"
  }
}
";
    let lines = "  \
  const ann = Person(name: \"ann{1 + 1}\", tags: Set([\"x\", \"y{1}\"]), shape: Many([Round(name: \"ab{3}\", size: 1), Dot]))
  var people = [ann, ann.copy(name: \"bo\")]
  people[1].name = \"bo!\"
  people[1].shape = Round(name: \"a{people.count}c\", size: 2.5)
  for person in people {
    const word = match check(person, limit: 3) {
      fits => fits
      Odd(what) as odd => \"{odd.message} {what.tags.count}\"
    }
    t.print(\"{word}, {first(person.shape)}, {said(person.shape)}\")
  }
  var known = [\"one\": people]
  known[\"two\"] = people.take(1)
  known[\"one\"] = []
  const longest = known.keys().sorted_by(fn(key) { key.characters.count }, largest_first: true)
  const add = fn(text: Text) { \"{text}{ann.name}\" }
  t.print(add(longest.join(\",\")))
  while people.count < 4 {
    people = people.add(ann)
    if people.count == 3 { continue }
    break
  }
  const last = people[9] else ann
  t.print(last.name)";
    let used = used(&format!("{code}{}", main(lines)));
    assert_eq!(used.out, "ann2 is odd. 2, ab3, ab3+dot\nbo! fits, big a2c, 2c\none,twoann2\nann2\n");
    assert!(used.made > 50);
    assert_eq!(used.left, 0);
}

// Changing in place

// @spec MEM-010
#[test]
fn a_value_that_one_name_holds_is_changed_where_it_is() {
    let of = |start: &str, change: &str| {
        let turns = |turns: u32| used(&format!("type Box {{\n  name: Text\n  items: List<Int>\n  more: Map<Text, List<Int>>\n  n: Int\n}}\n{}", main(&format!("  var it = {start}\n  for n in 0 until {turns} {{ {change} }}\n  t.print(if it == it {{ \"\" }} else {{ \"no\" }})")))).made;
        turns(4010) - turns(4000)
    };
    let list = "[1, 2, 3]";
    let boxed = "Box(name: \"a{1}\", items: [1, 2, 3], more: [\"k\": [1, 2, 3]], n: 0)";
    for (start, change) in [
        (list, "it[n.bit_and(1)] = n"),
        (list, "it[1] = (it[1] else 0) + n"),
        (list, "it = it.add(n)"),
        ("[[1, 2], [3, 4]]", "it[1][0] = n"),
        ("[[1, 2], [3, 4]]", "it[1] = (it[1] else []).add(n)"),
        ("\"a{1}\"", "it = \"{it}{n}\""),
        ("[\"a\": 1]", "it[\"a\"] = n"),
        ("Set([1])", "it = it.add(n)"),
        (boxed, "it.n = n"),
        (boxed, "it.n += n"),
        (boxed, "it.items[0] = n"),
        (boxed, "it.items = it.items.add(n)"),
        (boxed, "it = it.copy(n: n)"),
        (boxed, "it.name = \"{it.name}{n}\""),
    ] {
        assert_eq!(of(start, change), 0, "{change}");
    }
}

// @spec MEM-011
#[test]
fn a_value_that_two_names_hold_is_copied_once_for_a_change() {
    let of = |turns: u32| used(&main(&format!("  var one = [\"a{{1}}\", \"b\"]\n  const two = one\n  for n in 1 to {turns} {{ one[0] = if n > 0 {{ \"x\" }} else {{ \"y\" }} }}\n  const both = one.join(\",\")\n  t.print(\"{{both}} {{two[0] else both}}\")")));
    let (once, often) = (of(1), of(1000));
    assert_eq!((once.out.as_str(), often.out.as_str()), ("x,b a1\n", "x,b a1\n"));
    assert_eq!(once.made, often.made);
}

// @spec MEM-012, MEM-014
#[test]
fn giving_a_value_away_copies_nothing_and_a_number_takes_no_memory() {
    let of = |turns: u32| used(&format!("type Spot {{\n  x: Int\n  y: Float\n}}\nfn count(list: List<Int>, spot: Spot, more: Option<Int>) -> Int {{ list.count + spot.x + (more else 1) }}\n{}", main(&format!("  const list = [1, 2, 3]\n  var total = 0\n  for n in 1 to {turns} {{\n    const other = list\n    total += count(list: other, spot: Spot(x: 1, y: 0.5), more: Some(n))\n  }}\n  t.print(\"{{total}}\")")))).made;
    assert_eq!(of(1), of(1000));
}

// @spec PTR-011
#[test]
fn what_is_lent_is_changed_where_it_is() {
    let of = |lent: &str, call: &str, turns: u32| {
        used(&format!("error Full \"Full.\"\ntype Shelf {{\n  name: Text\n  rows: List<List<Int>>\n}}\n{lent}\n{}", main(&format!("  var list = [1, 2, 3]\n  var shelf = Shelf(name: \"a\", rows: [[1, 2], [3, 4]])\n  var all = [\"a\": [1]]\n  shelf.name = \"b\"\n  list[2] = 4\n  all[\"b\"] = []\n  for n in 1 to {turns} {{ {call} }}\n  const size = shelf.rows.count + all.count\n  t.print(\"{{list[0] else 0}} {{size}}\")"))))
    };
    for (lent, call) in [
        ("fn set(shared list: List<Int>, by: Int) { list[0] = by }", "set(shared list, by: n)"),
        ("fn set(shared list: List<Int>, by: Int) { list[0] = by }", "set(list: shared shelf.rows[1], by: n)"),
        ("fn set(shared list: List<Int>, by: Int) { list[0] = by }\nfn on(shared shelf: Shelf, by: Int) { set(list: shared shelf.rows[0], by) }", "on(shared shelf, by: n)"),
        ("fn set(shared list: List<Int>, by: Int) { list[0] = by }", "set(list: shared all[\"a\"], by: n)"),
        ("fn set(shared list: List<Int>, by: Int) fails Full {\n  if by < 0 { fail Full }\n  for at in 0 until list.count { list[at] = by }\n}", "match set(shared list, by: n) { Full => bug \"no\" }"),
    ] {
        let (once, often) = (of(lent, call, 1), of(lent, call, 1000));
        assert_eq!((once.made, once.left, often.left), (often.made, 0, 0), "{call}");
    }
    // One that can fail after its first change keeps what it was lent until it ends.
    let late = "fn set(shared list: List<Int>, by: Int) fails Full {\n  list[0] = by\n  if by == 7 { fail Full }\n  list[1] = by\n}";
    let call = "match set(shared list, by: n) { Full => { list[2] = n } }";
    let (once, often) = (of(late, call, 1), of(late, call, 1001));
    assert_eq!((often.made - once.made, often.left), (1000, 0));
}

// @spec PTR-025, PTR-027
#[test]
fn a_pool_frees_a_circle_and_changes_where_it_is() {
    let of = |turns: u32| {
        used(&format!("type Station {{\n  name: Text\n  next: List<Ref<Station>>\n}}\n{}", main(&format!("  var pool: Pool<Station> = Pool()\n  const north = Pool.place(item: Station(name: \"n\", next: []), into: shared pool)\n  const south = Pool.place(item: Station(name: \"s\", next: [north, north]), into: shared pool)\n  pool[north] = Station(name: \"n\", next: [south, south])\n  for _ in 1 to {turns} {{\n    pool[south].next[1] = south\n    const more = Pool.place(item: Station(name: \"m\", next: [north]), into: shared pool)\n    pool[north].next[0] = more\n    pool = pool.remove(more)\n  }}\n  t.print(\"{{pool.count}}\")"))))
    };
    let (once, more) = (of(1), of(101));
    assert_eq!((once.out.as_str(), once.left, more.left), ("2\n", 0, 0));
    // A turn makes the station that it places, with its name and its list.
    assert_eq!(more.made - once.made, 200);
}

// @spec MEM-013
#[test]
fn an_action_copies_only_what_it_changes() {
    let of = |lines: usize| {
        let code = "app Try \"Try something.\"\n  state big: List<Text> = []\n  state count: Int = 0\n\naction grow() { for n in 1 to 1000 { big = big.add(\"item {n}\") } }\naction step() { count += 1 }\nfn read(line: Text) -> Action { if line == \"grow\" { grow() } else { step() } }\nfn show(it: Try) -> Text { \"{it.count} {it.big.count}\" }\nfn main(t: system.Terminal) { t.run(read, show) }\n";
        let folder = Folder::with("try.lid", code);
        folder.write("typed.txt", format!("grow\n{}", "step\n".repeat(lines)));
        let input = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
        let ran = ran(counted(&folder).stdin(input));
        assert!(ran.out.ends_with(&format!("{lines} 1000\n")), "{}", ran.out);
        ran.err.split(' ').next().unwrap().parse::<i64>().unwrap()
    };
    // A line read, a state of its own and a text shown.
    assert_eq!(of(20) - of(10), 30);
}

// Going too deep, or running out

const COUNT_DOWN: &str = "type Chain = End | Link(next: Chain)\nrecursive fn long(chain: Chain) -> Int\n  ends \"At End.\"\n{\n  match chain {\n    End => 0\n    Link(next) => 1 + long(next)\n  }\n}\nfn made(count: Int) -> Chain {\n  var chain = End\n  for _ in 1 to count { chain = Link(chain) }\n  chain\n}\n";

// @spec MEM-030, ERR-023
#[test]
fn calls_nested_too_deep_are_a_bug() {
    let run = |count: u32| Folder::with("try.lid", format!("{TOP}{COUNT_DOWN}{}", main(&format!("  t.print(\"{{long(made({count}))}}\")")))).lidra(&["run", "try.lid"]);
    assert_eq!(run(9_999).out, "9999\n");
    let deep = run(10_000);
    assert_eq!((deep.code, deep.out.as_str()), (101, ""));
    assert_eq!(deep.err, format!("try.lid:4:14: long calls itself more than 10,000 calls deep. Use a loop\n{GOAL}"));
}

// @spec MEM-030, ERR-022
#[test]
fn an_action_that_calls_too_deep_changes_nothing() {
    let code = format!("app Try \"Try something.\"\n  state n: Int = 0\n\n{COUNT_DOWN}action set(count: Int) {{\n  n = 5\n  n = long(made(count))\n}}\nfn read(line: Text) -> Action fails NotANumber {{ set(try Int(line)) }}\nfn show(it: Try) -> Text {{ \"{{it.n}}\" }}\nfn main(t: system.Terminal) {{ t.run(read, show) }}\n");
    let ran = Folder::with("try.lid", code).typed("3\n20000\n9999\n");
    assert_eq!((ran.code, ran.out.as_str()), (0, "3\n9999\n"));
    has(&plain(&ran.err), "5: long calls itself more than 10,000 calls deep. Use a loop");
}

// @spec MEM-033
#[test]
fn running_out_of_memory_in_an_action_changes_nothing() {
    let code = "app Try \"Try something.\"\n  state text: Text = \"a\"\n\naction grow(count: Int) {\n  for _ in 1 to count { text = \"{text}{text}\" }\n}\nfn read(line: Text) -> Action fails NotANumber { grow(try Int(line)) }\nfn show(it: Try) -> Text { \"{it.text.bytes.count}\" }\nfn main(t: system.Terminal) { t.run(read, show) }\n";
    let folder = Folder::with("try.lid", code);
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    let ran = ran(Command::new("sh").current_dir(&folder.0).args(["-c", "printf '2\\n60\\n1\\n' | (ulimit -v 1500000; ./try)"]));
    assert_eq!((ran.code, ran.out.as_str()), (0, "4\n8\n"));
    assert!(ran.err.starts_with("this program ran out of memory\n"), "{}", ran.err);
}

// @spec MEM-001, FLOW-050
#[test]
fn files_let_go_of_their_memory() {
    let of = |turns: u32| {
        used(&format!("error Odd \"Odd.\"\nfn copy(files: system.Files, n: Int) -> Int fails NoSuchFile, FileError, Odd {{\n  try with from = files.open(\"try.lid\"), copied = files.create(\"copy.txt\") {{\n    for at, line in try from.lines() {{\n      try copied.write_line(\"{{at}} {{line}}\")\n      if n / 2 == 1 {{ return at }}\n      if at == 3 and n > 5 {{ fail Odd }}\n    }}\n  }}\n  0\n}}\nfn main(t: system.Terminal, files: system.Files) {{\n  var total = 0\n  for n in 1 to {turns} {{\n    total += match copy(files, n) {{\n      at => at\n      NoSuchFile | FileError => 0\n      Odd => 1\n    }}\n  }}\n  t.print(\"{{total}}\")\n}}\n").replace("NoSuchFile | FileError => 0", "NoSuchFile => 0\n      FileError => 0"))
    };
    let (few, many) = (of(10), of(100));
    assert_eq!((few.out.as_str(), many.out.as_str()), ("5\n", "95\n"));
    assert_eq!((few.left, few.most), (many.left, many.most));
}

// @spec MEM-021
#[test]
fn a_value_that_tasks_have_let_go_of_is_changed_where_it_is_again() {
    let of = |turns: usize| {
        used(&format!("fn numbers(count: Int) -> List<Int> {{\n  var list: List<Int> = []\n  for n in 1 to count {{ list = list.add(n) }}\n  list\n}}\nfn main(t: system.Terminal) {{\n  var list = numbers(1000)\n  together {{\n    const a = list.count\n    const b = list[0] else 0\n  }}\n  for n in 0 until {turns} {{ list[n] = a + b }}\n  t.print(\"{{list.count}}\")\n}}\n"))
    };
    let (few, many) = (of(1), of(900));
    // The two threads are kept for the next tasks.
    assert_eq!((few.out.as_str(), few.left, many.left), ("1000\n", 2, 2));
    assert!(many.made - few.made < 10, "{} {}", few.made, many.made);
}
