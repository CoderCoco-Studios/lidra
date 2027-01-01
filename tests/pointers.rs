//! Lending a place to a function, and pools of things that point at each other:
//! docs/intent/pointers.

mod common;
use common::*;

/// Functions that are lent something.
const LENT: &str = "\
error Full \"No more room.\"
type Point {
  x: Int
  y: Int
}
type Box {
  name: Text
  spots: List<Point>
}
fn bump(shared n: Int) { n += 1 }
fn grow(shared list: List<Int>, by: Int) { list = list.add(by) }
fn fill(shared list: List<Int>, by: Int) fails Full {
  list = list.add(by)
  if list.count > 2 { fail Full }
}
fn swap(shared one: Int, shared two: Int) {
  const was = one
  one = two
  two = was
}
fn take(shared list: List<Int>) -> Int {
  const last = list[list.count - 1] else 0
  list = list.take(list.count - 1)
  last
}
";

fn lends(code: &str, conditions: &[&str]) {
    holds(&format!("{LENT}{code}"), conditions);
}

/// The problem in the body of a function that lends something, on its first line.
fn wrong(lines: &str) -> String {
    let start = 3 + LENT.lines().count();
    problems(&format!("{LENT}fn a() {{\n{lines}\n}}")).replace(&format!("{}: ", start + 1), "")
}

// Lending a place

// @spec PTR-001, PTR-002, PTR-003
#[test]
fn a_function_changes_the_var_it_is_lent() {
    lends(
        "fn a() -> Int {\n  var n = 1\n  bump(shared n)\n  bump(n: shared n)\n  n\n}\nfn b() -> List<Int> {\n  var mine: List<Int> = []\n  grow(list: shared mine, by: 4)\n  grow(list: shared mine, by: 0)\n  mine\n}\nfn c() -> List<Int> {\n  var one = 1\n  var two = 2\n  swap(shared one, shared two)\n  [one, two]\n}\nfn d() -> Text {\n  var list = [1, 2, 3]\n  const last = take(shared list)\n  \"{last} {list.count}\"\n}",
        &["a() == 3", "b() == [4, 0]", "c() == [2, 1]", "d() == \"3 2\""],
    );
}

// @spec PTR-002
#[test]
fn a_place_holds_what_the_function_left_however_it_ends() {
    lends(
        "fn early(shared n: Int, stop: Bool) -> Int {\n  n = 5\n  if stop { return 1 }\n  n = 6\n  2\n}\nfn text(shared all: Text) -> Text {\n  all = \"{all}!\"\n  all\n}\nfn a(stop: Bool) -> List<Int> {\n  var n = 0\n  const gave = early(shared n, stop)\n  [gave, n]\n}\nfn b() -> Text {\n  var all = \"a\"\n  const one = text(shared all)\n  const two = text(shared all)\n  \"{one} {two} {all}\"\n}\nfn c() -> List<Int> {\n  var n = 1\n  const before = [n, take_one(shared n), n]\n  before\n}\nfn take_one(shared n: Int) -> Int {\n  n -= 1\n  7\n}",
        &["a(true) == [1, 5]", "a(false) == [2, 6]", "b() == \"a! a!! a!!\"", "c() == [1, 7, 0]"],
    );
}

// @spec PTR-003
#[test]
fn a_part_can_be_lent_and_lent_on() {
    lends(
        "fn twice(shared n: Int) {\n  bump(shared n)\n  bump(shared n)\n}\nfn right(shared point: Point) { twice(n: shared point.x) }\nfn a() -> Box {\n  var it = Box(name: \"a\", spots: [Point(x: 1, y: 2), Point(x: 3, y: 4)])\n  const before = it\n  right(shared it.spots[1])\n  bump(shared it.spots[0].y)\n  if before.spots[1] == Some(Point(x: 3, y: 4)) { it } else { before }\n}\nfn b() -> Map<Text, List<Int>> {\n  var all = [\"a\": [1], \"b\": []]\n  grow(list: shared all[\"b\"], by: 2)\n  all\n}\nfn c() -> List<Int> {\n  var list = [1, 2, 3]\n  swap(one: shared list[0], two: shared list[2])\n  for at in 0 until list.count { bump(shared list[at]) }\n  list\n}",
        &["a().spots == [Point(x: 1, y: 3), Point(x: 5, y: 4)]", "b() == [\"a\": [1], \"b\": [2]]", "c() == [4, 3, 2]"],
    );
}

// @spec PTR-003
#[test]
fn an_action_lends_a_state_and_a_part_of_one() {
    app_passes("fn add(shared sum: Decimal, by: Decimal) { sum += by }\nfn mark(shared note: Text) { note = \"{note}!\" }\naction more(by: Decimal) {\n  add(sum: shared total, by)\n  mark(shared note)\n}\ntest Try().after(more(2)) == Try(total: 2, note: \"none!\")");
}

// @spec PTR-001
#[test]
fn only_a_function_can_be_lent_something() {
    has(&app_problems("action more(shared by: Decimal) { by += total }"), "6: only a function can be lent something, and more is an action");
    has(&problems("fn main(shared t: system.Terminal) { t.print(\"a\") }"), "3: only a function can be lent something, and main is where the program starts");
    has(&problems("fn a(shared n: Int = 3) { n += 1 }"), "3: n is lent by the call, so it has no value to use when none is given");
}

// @spec PTR-004
#[test]
fn the_call_says_shared_where_the_function_does() {
    for (line, what, note) in [
        ("  var n = 1\n  bump(n)", "bump may change n, so the call says shared too", "try: shared n"),
        ("  var m = 1\n  bump(m)\n", "bump may change n, so the call says shared too", "try: n: shared m"),
        ("  var list = [1]\n  grow(list, by: 2)", "grow may change list, so the call says shared too", "try: shared list"),
        ("  var by = 1\n  var list = [1]\n  grow(shared list, shared by)", "grow only reads by, so it cannot be lent", "try: by"),
        ("  var n = 1\n  var list = [1]\n  grow(shared list, by: shared n)", "grow only reads by, so it cannot be lent", "try: by: n"),
    ] {
        let found = wrong(line);
        assert!(found.contains(what), "{found}");
        assert!(found.lines().any(|line| line.trim() == note), "{found}");
    }
    assert!(wrong("  bump(3)").contains("bump may change n, so the call lends it a var"));
}

// @spec PTR-003
#[test]
fn only_what_can_change_is_lent() {
    for (line, what) in [
        ("  const n = 1\n  bump(shared n)", "n is a const, so it never changes"),
        ("  bump(shared m)", "there is no var called m"),
        ("  bump(shared take(shared list))", "only a var, a state or a part of one can be lent"),
        ("  var n: Int8 = 1\n  bump(shared n)", "bump needs an Int to change for n, but n holds an Int8"),
        ("  var all: List<Text> = []\n  grow(list: shared all, by: 1)", "grow needs a List<Int> to change for list, but all holds a List<Text>"),
    ] {
        let found = wrong(line);
        assert!(found.contains(what), "{found}");
    }
    has(&problems("fn b(shared n: Int) { n += 1 }\nfn a(n: Int) { b(shared n) }"), "4: n is a parameter, so it never changes");
}

// @spec PTR-005, PTR-006
#[test]
fn a_place_is_lent_to_one_at_a_time() {
    for (line, what) in [
        ("  var n = 1\n  swap(one: shared n, two: shared n)", "swap is lent n twice"),
        ("  var list = [1]\n  grow(shared list, by: list.count)", "grow is lent list, so nothing else in the call can use it"),
        ("  var list = [1]\n  grow(shared list, by: list.count)", "try: give list.count to a const first"),
    ] {
        assert!(wrong(line).contains(what), "{}", wrong(line));
    }
    for (code, what) in [
        ("both(point: shared it.spots[0], x: shared it.spots[0].x)", "both is lent it.spots[0] and a part of it, it.spots[0].x"),
        ("both(point: shared it.spots[0], x: shared it.spots[n].x)", "both is lent it.spots[0] and it.spots[n].x, which may be the same place"),
        ("two(point: shared it.spots[n], other: shared it.spots[n + 1])", "two is lent it.spots[n] and it.spots[n + 1], which may be the same place"),
        ("reads(point: shared it.spots[0], all: it)", "reads is lent it.spots[0], so nothing else in the call can use it"),
        ("reads(point: shared it.spots[0], all: grown(shared it))", "reads is lent it.spots[0], so nothing else in the call can use it"),
    ] {
        let found = wrong(&format!("  var it = Box(name: \"a\", spots: [])\n  const n = 1\n  {code}\n}}\nfn both(shared point: Point, shared x: Int) {{\n  x += 1\n  point.x = x\n}}\nfn two(shared point: Point, shared other: Point) {{ point = other }}\nfn grown(shared it: Box) -> Box {{ it }}\nfn reads(shared point: Point, all: Box) {{ point.x = all.spots.count"));
        assert!(found.contains(what), "{found}");
    }
    lends(
        "fn a() -> Point {\n  var it = Point(x: 1, y: 2)\n  swap(one: shared it.x, two: shared it.y)\n  it\n}\nfn b() -> Int {\n  var it = Box(name: \"abc\", spots: [Point(x: 1, y: 2)])\n  add(n: shared it.spots[0].x, by: it.name.characters.count + (it.spots[1] else Point(x: 7, y: 0)).x)\n  (it.spots[0] else Point(x: 0, y: 0)).x\n}\nfn add(shared n: Int, by: Int) { n += by }",
        &["a() == Point(x: 2, y: 1)"],
    );
}

// @spec PTR-007
#[test]
fn a_loan_never_outlives_its_call() {
    has(&problems("fn a(shared n: Int) -> fn() -> Int {\n  n += 1\n  fn() { n }\n}"), "5: n is lent to this function, so a function value cannot use it. Give its value to a const first");
    has(&problems("fn b(shared n: Int) { n += 1 }\nfn a() -> Int {\n  var n = 1\n  together {\n    b(shared n)\n    b(shared n)\n  }\n  n\n}"), "7: n is outside this together, and its lines cannot change it");
    has(&problems("fn b(shared n: Int) { n += 1 }\nfn a(shared n: Int) {\n  together {\n    b(shared n)\n    b(shared n)\n  }\n}"), "6: n is outside this together, and its lines cannot change it");
}

// @spec PTR-008
#[test]
fn a_failure_leaves_the_place_as_it_was() {
    lends(
        "fn both(shared list: List<Int>, shared n: Int) fails Full {\n  bump(shared n)\n  try fill(shared list, by: 1)\n  list[0] = 9\n  try fill(shared list, by: 2)\n}\nfn a() -> Text {\n  var list = [1]\n  var n = 1\n  var said = \"ok\"\n  match both(shared list, shared n) {\n    Full => { said = \"full\" }\n  }\n  \"{said} {list.count} {list[0] else 0} {n}\"\n}\nfn b() -> List<Int> {\n  var list = [1]\n  match fill(shared list, by: 2) { Full => bug \"no\" }\n  match fill(shared list, by: 3) { Full => grow(shared list, by: 4) }\n  list\n}\nfn first(shared list: List<Int>) -> Int fails Full {\n  const last = list[list.count - 1] else 0\n  if last > 2 { fail Full }\n  list = list.add(last + 1)\n  last\n}\nfn c() -> List<Int> {\n  var list = [1]\n  for _ in 1 to 5 {\n    match first(shared list) {\n      _ => bump_all(shared list)\n      Full => { list = list.add(0) }\n    }\n  }\n  list\n}\nfn bump_all(shared list: List<Int>) { for at in 0 until list.count { bump(shared list[at]) } }",
        &["a() == \"full 1 1 1\"", "b() == [1, 2, 4]", "c() == [4, 5, 2, 3, 4, 0]"],
    );
}

// @spec PTR-009
#[test]
fn a_part_that_is_not_there_is_a_bug() {
    for (lines, what) in [
        ("  var list = [1]\n  bump(shared list[3])\n  t.print(\"{list.count}\")", "list[3]"),
        ("  var all = [\"a\": 1]\n  bump(shared all[\"b\"])\n  t.print(\"{all.count}\")", "all[\"b\"]"),
    ] {
        let ran = Folder::with("try.lid", format!("{TOP}fn bump(shared n: Int) {{ n += 1 }}\nfn main(t: system.Terminal) {{\n{lines}\n}}\n")).lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.out.as_str()), (101, ""), "{}", ran.err);
        assert!(ran.err.contains(what), "{}", ran.err);
    }
}

// @spec PTR-010
#[test]
fn a_part_of_a_record_with_rules_is_not_lent() {
    let found = problems("type Span {\n  from: Int\n  end: Int\n  rule ordered \"It never ends before it starts.\" { from <= end }\n}\nfn bump(shared n: Int) { n += 1 }\nfn a() {\n  var span = Span(from: 1, end: 2)\n  bump(shared span.from)\n}");
    has(&found, "11: a Span has rules, so a part of it cannot be changed alone");
    has(&found, "  try: lend a var of its own, and then span = try span.copy(from: ...)");
}

// @spec PTR-012
#[test]
fn a_function_value_can_be_lent_something() {
    lends(
        "fn run(shared n: Int, by: fn(shared n: Int)) { by(shared n) }\nfn on(shared list: List<Int>, by: fn(shared list: List<Int>, by: Int)) { by(shared list, by: 3) }\nfn a() -> Int {\n  var n = 1\n  run(shared n, by: bump)\n  run(shared n, by: fn(shared it) { it = it * 10 })\n  n\n}\nfn b() -> List<Int> {\n  var mine = [1]\n  on(list: shared mine, by: grow)\n  mine\n}",
        &["a() == 20", "b() == [1, 3]"],
    );
    let found = problems("fn plain(n: Int) {}\nfn run(shared n: Int, by: fn(shared n: Int)) { by(shared n) }\nfn a() {\n  var n = 1\n  run(shared n, by: plain)\n}".replace("{}\n", "{ const _ = n }\n").as_str());
    has(&found, "7: run needs fn(shared n: Int) for by, but got fn(n: Int)");
}

// @spec PTR-013
#[test]
fn shared_is_still_a_name_for_anything_else() {
    holds("fn a(shared: Int) -> Int { shared + 1 }\nfn b(shared shared: Int) { shared += a(shared) }\nfn c() -> Int {\n  var shared = 1\n  b(shared shared)\n  if shared == 3 and a(shared) > 1 { a(shared: shared) } else { 0 }\n}\nfn d(shared: Bool, other: Bool) -> Bool { e(shared and other) }\nfn e(it: Bool) -> Bool { it }", &["c() == 4", "d(shared: true, other: true)"]);
}

// @spec PTR-001
#[test]
fn a_lent_input_that_nothing_uses_is_reported() {
    has(&problems("fn a(shared n: Int) { const _ = 1 }"), "3: n is never used");
    passes("fn a(shared n: Int) { n = 1 }");
}

// @spec PTR-002, PTR-008
#[test]
fn a_recursive_function_can_be_lent_something() {
    lends(
        "recursive fn count(shared list: List<Int>, down: Int) fails Full\n  ends \"down reaches 0.\"\n{\n  if down == 0 { return }\n  grow(shared list, by: down)\n  if list.count > 5 { fail Full }\n  try count(shared list, down: down - 1)\n}\nfn a(down: Int) -> List<Int> {\n  var list = [0]\n  match count(shared list, down) { Full => grow(shared list, by: -1) }\n  list\n}",
        &["a(3) == [0, 3, 2, 1]", "a(9) == [0, -1]"],
    );
}

// @spec PTR-001, PTR-003
#[test]
fn the_layout_keeps_shared_beside_its_name() {
    let folder = Folder::with("try.lid", format!("{TOP}\nfn bump( shared  n:Int ) {{ n+=1 }}\nfn run(by: fn( shared n:Int )) -> Int {{ var n=1\nby( n:shared   n )\nn }}\ntest run(bump)==2\n"));
    assert_eq!(folder.lidra(&["check", "try.lid"]).err, "");
    let code = std::fs::read_to_string(folder.0.join("try.lid")).unwrap();
    assert!(code.contains("fn bump(shared n: Int) { n += 1 }") && code.contains("by: fn(shared n: Int)") && code.contains("  by(shared n)\n"), "{code}");
}

// @spec PTR-014
#[test]
fn shared_data_is_locked() {
    let found = problems("fn a(n: Shared<Int>) -> Int { n.value }\nfn b() -> Int {\n  const n = Shared(start: 1, why: \"All.\")\n  n.value\n}\nfn c(n: Mutex) { n.lock() }");
    for line in ["3: there is no type called Shared\n  try: Locked", "5: there is no function, type or case called Shared\n  try: Locked", "8: there is no type called Mutex\n  try: Locked"] {
        assert!(found.contains(line), "{line} in {found}");
    }
}

// Pools

/// Stations that point at each other.
const LINE: &str = "\
type Station {
  name: Text
  next: List<Ref<Station>>
}
fn put(name: Text, shared stations: Pool<Station>) -> Ref<Station> {
  Pool.place(item: Station(name, next: []), into: shared stations)
}
fn names(stations: Pool<Station>) -> Text {
  var all: List<Text> = []
  for _, station in stations { all = all.add(station.name) }
  all.join(\" \")
}
fn called(stations: Pool<Station>, ref: Ref<Station>) -> Text {
  match stations[ref] {
    Some(station) => station.name
    None => \"gone\"
  }
}
";

fn pools(code: &str, conditions: &[&str]) {
    holds(&format!("{LINE}{code}"), conditions);
}

// @spec PTR-020, PTR-021, PTR-023, PTR-024
#[test]
fn a_pool_holds_things_and_a_ref_finds_one() {
    pools(
        "fn a() -> Text {\n  var stations: Pool<Station> = Pool()\n  const north = put(name: \"North\", shared stations)\n  const south = put(name: \"South\", shared stations)\n  \"{called(stations, ref: south)} {called(stations, ref: north)} {stations.count}\"\n}\nfn b() -> Text {\n  var stations: Pool<Station> = Pool()\n  const north = put(name: \"North\", shared stations)\n  const south = put(name: \"South\", shared stations)\n  const both = stations\n  stations = stations.remove(north)\n  const same = stations.remove(north)\n  const west = put(name: \"West\", shared stations)\n  const far = if west == north { 1 } else { 2 }\n  \"{called(stations, ref: north)} {called(stations, ref: west)} {called(stations, ref: south)} {called(stations: both, ref: north)} {both.count} {same.count} {stations.count} {far}\"\n}",
        &["a() == \"South North 2\"", "b() == \"gone West South North 2 1 2 2\""],
    );
}

// @spec PTR-024
#[test]
fn a_loop_goes_through_a_pool_in_the_order_things_were_placed() {
    pools(
        "fn filled() -> Pool<Station> {\n  var stations: Pool<Station> = Pool()\n  for name in [\"a\", \"b\", \"c\", \"d\"] { const _ = put(name, shared stations) }\n  stations\n}\nfn without(gone: List<Text>) -> Pool<Station> {\n  const all = filled()\n  var left = all\n  for ref, station in all {\n    if gone.contains(station.name) { left = left.remove(ref) }\n  }\n  left\n}\nfn again(gone: List<Text>) -> Text {\n  var left = without(gone)\n  const _ = put(name: \"e\", stations: shared left)\n  const _ = put(name: \"f\", stations: shared left)\n  names(left)\n}\nfn marked() -> Text {\n  var stations = without([\"b\"])\n  for ref, station in stations { stations[ref].name = \"{station.name}!\" }\n  names(stations)\n}",
        &[
            "names(filled()) == \"a b c d\"",
            "names(without([\"a\"])) == \"b c d\"",
            "names(without([\"d\"])) == \"a b c\"",
            "names(without([\"a\", \"b\", \"c\", \"d\"])) == \"\"",
            "again([\"b\", \"c\"]) == \"a d e f\"",
            "again([\"a\", \"d\"]) == \"b c e f\"",
            "again([\"a\", \"b\", \"c\", \"d\"]) == \"e f\"",
            "again([]) == \"a b c d e f\"",
            "marked() == \"a! c! d!\"",
        ],
    );
}

// @spec PTR-022
#[test]
fn one_thing_in_a_pool_changes_alone() {
    pools(
        "fn a() -> Text {\n  var stations: Pool<Station> = Pool()\n  const north = put(name: \"North\", shared stations)\n  const south = put(name: \"South\", shared stations)\n  const was = stations\n  stations[north] = Station(name: \"Top\", next: [south])\n  stations[south].next = [north, south]\n  rename(station: shared stations[south])\n  const on = stations[south] else bug \"It is there.\"\n  \"{names(stations)} {on.next.count} {names(was)}\"\n}\nfn rename(shared station: Station) { station.name = \"{station.name}ern\" }",
        &["a() == \"Top Southern 2 North South\""],
    );
    for line in ["stations[north] = Station(name: \"x\", next: [])", "rename(station: shared stations[north])"] {
        let folder = Folder::with("try.lid", format!("{TOP}{LINE}fn rename(shared station: Station) {{ station.name = \"x\" }}\nfn main(t: system.Terminal) {{\n  var stations: Pool<Station> = Pool()\n  const north = put(name: \"North\", shared stations)\n  stations = stations.remove(north)\n  const _ = put(name: \"New\", shared stations)\n  {line}\n  t.print(names(stations))\n}}\ntest true\n"));
        let ran = folder.lidra(&["run", "try.lid"]);
        assert_eq!(ran.code, 101, "{}", ran.err);
        assert!(ran.err.contains("stations[north] has nothing to change, because what this Ref points at was removed"), "{}", ran.err);
    }
}

// @spec PTR-025
#[test]
fn a_ref_can_be_a_key_and_is_equal_to_itself() {
    pools(
        "fn a() -> List<Int> {\n  var stations: Pool<Station> = Pool()\n  const north = put(name: \"North\", shared stations)\n  const south = put(name: \"South\", shared stations)\n  const far = [north: 1, south: 2]\n  [far[south] else 0, far[north] else 0]\n}\nfn b() -> Bool {\n  var stations: Pool<Station> = Pool()\n  const north = put(name: \"North\", shared stations)\n  const south = put(name: \"South\", shared stations)\n  north == north and north != south\n}\ntype Work { do: fn() -> Int }\ntype Kept { ref: Ref<Work> }\nfn c(kept: Kept) -> Text { Json.write(kept) }",
        &["a() == [2, 1]", "b()"],
    );
}

// @spec PTR-026
#[test]
fn a_pool_reads_back_from_its_json() {
    pools(
        "fn made() -> Pool<Station> {\n  var stations: Pool<Station> = Pool()\n  const north = put(name: \"North\", shared stations)\n  const middle = put(name: \"Middle\", shared stations)\n  const south = put(name: \"South\", shared stations)\n  stations[south] = Station(name: \"South\", next: [north, middle])\n  stations.remove(middle)\n}\nfn again() -> Pool<Station> fails BadJson {\n  try Json.read(Json.write(made()))\n}\nfn paths(stations: Pool<Station>) -> Text {\n  var all: List<Text> = []\n  for _, station in stations {\n    for ref in station.next { all = all.add(called(stations, ref)) }\n  }\n  all.join(\" \")\n}\nfn a() -> Text fails BadJson {\n  var stations = try again()\n  const _ = put(name: \"New\", shared stations)\n  \"{names(stations)}: {paths(stations)}\"\n}\nfn b() -> Bool fails BadJson {\n  const same = try again()\n  same == made()\n}",
        &["a() == \"North South New: North gone\"", "b()"],
    );
    // What somebody wrote by hand may be wrong, and then nothing is found there.
    for json in ["{\\\"count\\\":3,\\\"items\\\":[1,2],\\\"links\\\":[{\\\"turn\\\":1,\\\"before\\\":7,\\\"after\\\":0}],\\\"first\\\":0,\\\"last\\\":0,\\\"free\\\":-1}", "{\\\"count\\\":-3,\\\"items\\\":[],\\\"links\\\":[],\\\"first\\\":5,\\\"last\\\":9,\\\"free\\\":4}"] {
        let folder = Folder::with("try.lid", format!("{TOP}fn run(t: system.Terminal) fails BadJson {{\n  const pool: Pool<Int> = try Json.read(\"{json}\")\n  var seen = 0\n  for _, item in pool {{ seen += item }}\n  t.print(\"{{seen}}\")\n}}\n\nfn main(t: system.Terminal) exits 1 {{\n  match run(t) {{\n    BadJson as problem => system.exit(1, saying: problem.message)\n  }}\n}}\ntest true\n"));
        let ran = folder.lidra(&["run", "try.lid"]);
        assert!(ran.code < 2, "{} {}", ran.code, ran.err);
    }
}

// @spec PTR-028
#[test]
fn a_ref_belongs_to_one_type() {
    let found = problems(&format!("{LINE}fn a(stations: Pool<Station>, ref: Ref<Int>) -> Bool {{ stations[ref] is None }}\nfn b(numbers: Pool<Int>, ref: Ref<Station>) -> Pool<Int> {{ numbers.remove(ref) }}\nfn c(stations: Pool<Station>) -> Bool {{ stations[0] is None }}"));
    let line = 3 + LINE.lines().count();
    for wrong in ["a Pool<Station> is looked up by a Ref<Station>, but this gives a Ref<Int>", "remove needs a Ref<Int>, but got a Ref<Station>", "a Pool<Station> is looked up by a Ref<Station>, but this gives an Int"].iter().enumerate() {
        has(&found, &format!("{}: {}", line + wrong.0, wrong.1));
    }
}

// @spec PTR-020, PTR-025
#[test]
fn what_is_inside_a_pool_and_a_ref_stays_there() {
    let found = problems("fn a(pool: Pool<Int>) -> Int { pool.first }\nfn b(ref: Ref<Int>) -> Int { ref.place }\nfn c() -> Ref<Int> { Ref(place: 1, turn: 1) }\nfn d(pool: Pool<Int>) -> Pool<Int> { pool.copy(count: 3) }\nfn e() -> Pool<Int> {\n  var pool: Pool<Int> = Pool()\n  pool.count = 4\n  pool\n}");
    for line in ["3: a Pool<Int> has no first", "4: a Ref<Int> has no place", "5: only Pool.place makes a Ref", "6: a Pool<Int> cannot copy", "9: a Pool<Int> has no part called count to change"] {
        has(&found, line);
    }
}

// @spec PTR-020
#[test]
fn a_test_shows_a_pool_and_makes_one_up() {
    let folder = Folder::with("try.lid", format!("{TOP}fn made() -> Pool<Int> {{\n  var pool: Pool<Int> = Pool()\n  const one = Pool.place(item: 5, into: shared pool)\n  const _ = Pool.place(item: 6, into: shared pool)\n  pool = pool.remove(one)\n  const _ = Pool.place(item: 7, into: shared pool)\n  pool\n}}\ntest made() == Pool()\ntest for any pool: Pool<Int> {{ sum(pool) < 1 or pool.count > 0 }}\ntest for any pool: Pool<Int> {{ pool.count < 2 }}\nfn sum(pool: Pool<Int>) -> Int {{\n  var all = 0\n  for _, item in pool {{ all += item.remainder(2) }}\n  all\n}}\n"));
    let ran = folder.lidra(&["test", "try.lid"]);
    assert!(ran.out.contains("Pool(6, 7)") || ran.err.contains("Pool(6, 7)"), "{}{}", ran.out, ran.err);
    assert_eq!((ran.out.clone() + &ran.err).matches("failed").count() > 0, true, "{}{}", ran.out, ran.err);
}
